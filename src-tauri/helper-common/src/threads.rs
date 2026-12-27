//! How many threads ggml decodes a window with: no more than the cores other programs leave free.
//!
//! ggml's threads meet after every operation, hundreds of times for each word, and spin while they
//! wait for one another. Nothing is quicker while each has a core to itself. Once another program
//! takes one of those cores, the thread that was on it stands still until its next turn, and all
//! the others spin until then. On four cores with two of them taken, Whisper Tiny needed 2 s for a
//! ten-second window with two threads, and more than 15 with four (`experiments/whisper-speed`).
//!
//! So the free cores are counted before each window, and again between its words: a window that
//! other programs have crowded is quicker begun again with fewer threads than finished. What
//! counts as free is the time the cores stood idle and the time this program itself had on them,
//! which every system keeps, so nothing is tried out and a computer that is no longer busy is
//! noticed as soon.

use std::time::{Duration, Instant};

/// The systems count processor time in steps of 10 to 16 ms, so over less than this the counts say
/// little.
const SHORTEST: Duration = Duration::from_millis(200);
/// A core this close to free counts as free: no computer is ever quite idle.
const NEARLY: f64 = 0.2;
/// A window goes on while its threads lack no more than this much of a core between them.
const SPARED: f64 = 0.35;

/// The number of threads to decode with, from one window to the next.
pub struct Threads {
    cores: i32,
    /// How many threads the last count found room for, and how many the window being decoded has.
    room: i32,
    now: i32,
    /// When the cores' free time was last read, and what it was.
    read: Option<(Instant, Duration)>,
    /// What reads it: [`free_time`], but in a test.
    free: fn() -> Option<Duration>,
}

impl Default for Threads {
    /// As many as each window asks for, until the free cores have been counted.
    fn default() -> Self {
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let cores = i32::try_from(cores).unwrap_or(i32::MAX);
        Self {
            cores,
            room: cores,
            now: 1,
            read: free_time().map(|free| (Instant::now(), free)),
            free: free_time,
        }
    }
}

impl Threads {
    /// Decode a window with at most `most` threads. `attempt` is given how many to take, and what
    /// to ask between two of the window's words, from whichever thread: once that says yes, other
    /// programs have crowded the window, and the attempt is best ended with an error. It is then
    /// made again, with fewer.
    pub fn fit<T, E>(
        &mut self,
        mut most: i32,
        mut attempt: impl FnMut(i32, &mut (dyn FnMut() -> bool + Send)) -> Result<T, E>,
    ) -> Result<T, E> {
        loop {
            let count = self.for_window(most);
            let mut crowded = false;
            let ran = attempt(count, &mut || {
                crowded = crowded || self.crowded();
                crowded
            });
            if ran.is_ok() || !crowded {
                return ran;
            }
            most = count - 1;
        }
    }

    /// How many there is room for now, as far as the last fifth of a second or more tells.
    pub fn room(&mut self) -> i32 {
        self.for_window(i32::MAX)
    }

    /// How many the next window is best decoded with, at most `most`.
    fn for_window(&mut self, most: i32) -> i32 {
        if let Some(left) = self.left() {
            self.room = fitting(left, self.cores);
        }
        self.now = self.room.min(most).max(1);
        self.now
    }

    /// Whether other programs have crowded the window being decoded, so that it is best begun again
    /// with fewer threads. Never yes for one that a single thread is decoding.
    fn crowded(&mut self) -> bool {
        let Some(left) = self.left() else {
            return false;
        };
        let fewer = after_crowding(left, self.now, self.cores);
        // Windows that follow one another at once have no other count between them than these.
        self.room = fewer.unwrap_or_else(|| fitting(left, self.cores));
        fewer.is_some()
    }

    /// How many cores other programs have left to this one since the last count, which this one
    /// replaces. `None` when that was a moment ago, or where the system does not say.
    fn left(&mut self) -> Option<f64> {
        let now = Instant::now();
        if self
            .read
            .is_some_and(|(at, _)| now.duration_since(at) < SHORTEST)
        {
            return None;
        }
        let free = (self.free)()?;
        let (at, before) = self.read.replace((now, free))?;
        let free = free.checked_sub(before)?;
        Some(free.as_secs_f64() / now.duration_since(at).as_secs_f64())
    }
}

/// The most threads, up to `most`, that `left` cores hold with one each.
fn fitting(left: f64, most: i32) -> i32 {
    (2..=most)
        .rev()
        .find(|&threads| f64::from(threads) <= left + NEARLY)
        .unwrap_or(1)
}

/// How many threads to begin a window again with that was being decoded with `threads` while other
/// programs left only `left` of the computer's `cores` to it; `None` when that was enough, or when
/// there are no fewer.
fn after_crowding(left: f64, threads: i32, cores: i32) -> Option<i32> {
    let (running, cores) = (f64::from(threads), f64::from(cores));
    if threads < 2 || left + SPARED >= running {
        return None;
    }
    // The others were held up as much as these threads were: every thread had the same share of a
    // core, so what they had is less than what they are after.
    let share = (left / running).max(0.05);
    let wanted = (cores - left) / share;
    Some(fitting(cores - wanted, threads - 1))
}

/// The time the computer's cores have stood idle and the time this program has had on them, all
/// added up, from a moment that never changes.
fn free_time() -> Option<Duration> {
    Some(system::idle()? + system::own()?)
}

#[cfg(windows)]
mod system {
    use std::ptr::null_mut;
    use std::time::Duration;

    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetProcessTimes, GetSystemTimes,
    };

    const NONE: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };

    /// A `FILETIME` that holds a length of time counts it in units of 100 nanoseconds.
    fn duration(time: FILETIME) -> Duration {
        let units = (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
        Duration::from_micros(units / 10)
    }

    pub fn idle() -> Option<Duration> {
        let mut idle = NONE;
        // SAFETY: `idle` lives through the call, and the other two may be null.
        let read = unsafe { GetSystemTimes(&raw mut idle, null_mut(), null_mut()) };
        (read != 0).then(|| duration(idle))
    }

    pub fn own() -> Option<Duration> {
        let (mut created, mut exited, mut kernel, mut user) = (NONE, NONE, NONE, NONE);
        // SAFETY: the four live through the call, and this process's handle needs no closing.
        let read = unsafe {
            GetProcessTimes(
                GetCurrentProcess(),
                &raw mut created,
                &raw mut exited,
                &raw mut kernel,
                &raw mut user,
            )
        };
        (read != 0).then(|| duration(kernel) + duration(user))
    }
}

#[cfg(unix)]
mod system {
    use std::time::Duration;

    /// `count` ticks of the clock that processor time is counted with.
    fn ticks(count: u64) -> Option<Duration> {
        // SAFETY: `sysconf` only reads.
        let each_second = u64::try_from(unsafe { libc::sysconf(libc::_SC_CLK_TCK) }).ok()?;
        let micros = count.checked_mul(1_000_000)?.checked_div(each_second)?;
        Some(Duration::from_micros(micros))
    }

    #[cfg(target_os = "linux")]
    pub fn idle() -> Option<Duration> {
        // "cpu  user nice system idle iowait …": all the cores together, since the computer started.
        let stat = std::fs::read_to_string("/proc/stat").ok()?;
        let all = stat.lines().next()?.strip_prefix("cpu ")?;
        let idle = all
            .split_whitespace()
            .skip(3)
            .take(2)
            .map(|count| count.parse::<u64>().ok())
            .sum::<Option<u64>>()?;
        ticks(idle)
    }

    #[cfg(target_os = "macos")]
    pub fn idle() -> Option<Duration> {
        ticks(states()?[libc::CPU_STATE_IDLE as usize])
    }

    /// How many ticks the cores have spent in each state, all of them together, since the computer
    /// started: working for programs, for the system, idle, and for programs that give way.
    ///
    /// Asked core by core. macOS also adds them up itself (`HOST_CPU_LOAD_INFO`), but counts them
    /// anew only a few times a second, whichever programs ask, and says the same again in between.
    #[cfg(target_os = "macos")]
    pub fn states() -> Option<[u64; libc::CPU_STATE_MAX as usize]> {
        use std::ptr::null_mut;
        use std::sync::LazyLock;

        // Asked for once: each call for the host adds a reference to its port. libc would rather
        // have both called through a crate that this program does not otherwise need.
        #[allow(deprecated)]
        // SAFETY: they take nothing and cannot fail.
        static PORTS: LazyLock<[libc::mach_port_t; 2]> =
            LazyLock::new(|| unsafe { [libc::mach_host_self(), libc::mach_task_self()] });
        let [host, this_program] = *PORTS;

        let (mut cores, mut loads, mut length) = (0, null_mut(), 0);
        // SAFETY: the three live through the call.
        let read = unsafe {
            libc::host_processor_info(
                host,
                libc::PROCESSOR_CPU_LOAD_INFO,
                &raw mut cores,
                &raw mut loads,
                &raw mut length,
            )
        };
        if read != libc::KERN_SUCCESS || loads.is_null() {
            return None;
        }
        let length = length as usize;
        let mut states = [0; libc::CPU_STATE_MAX as usize];
        // SAFETY: macOS has set aside `length` integers there for this call alone, so many for
        // each core as there are states.
        let counts = unsafe { std::slice::from_raw_parts(loads, length) };
        for core in counts.chunks_exact(states.len()) {
            for (all, &one) in states.iter_mut().zip(core) {
                *all += u64::from(one.cast_unsigned());
            }
        }
        // SAFETY: the same memory, which nothing reads after this. It could only be refused for an
        // address that was never set aside.
        unsafe {
            libc::vm_deallocate(
                this_program,
                loads as libc::vm_address_t,
                length * size_of::<libc::integer_t>(),
            )
        };
        Some(states)
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    pub fn idle() -> Option<Duration> {
        None
    }

    pub fn own() -> Option<Duration> {
        let mut time = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `time` lives through the call.
        let read = unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &raw mut time) };
        let (seconds, nanoseconds) = (time.tv_sec.try_into().ok()?, time.tv_nsec.try_into().ok()?);
        (read == 0).then(|| Duration::new(seconds, nanoseconds))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[test]
    fn a_window_gets_as_many_threads_as_there_are_cores_left_for_it() {
        // Twelve cores: idle but for the system itself, beside a video call, and all taken.
        assert_eq!(fitting(11.8, 8), 8);
        assert_eq!(fitting(6.4, 8), 6);
        assert_eq!(fitting(5.9, 8), 6);
        assert_eq!(fitting(0.3, 8), 1);
        // One core, and a computer that says less than it has.
        assert_eq!(fitting(0.9, 1), 1);
        assert_eq!(fitting(0.0, 4), 1);
    }

    /// What four cores measured with four, three and two threads beside programs that take all they
    /// are given, and twelve cores by the same arithmetic.
    #[test]
    fn a_crowded_window_is_begun_again_with_the_threads_that_fit_beside_the_others() {
        // Two such programs.
        assert_eq!(after_crowding(2.67, 4, 4), Some(2));
        assert_eq!(after_crowding(2.4, 3, 4), Some(2));
        assert_eq!(after_crowding(2.0, 2, 4), None);
        // Four: a core each, and none left over.
        assert_eq!(after_crowding(2.0, 4, 4), Some(1));
        // Six, then five, of twelve cores.
        assert_eq!(after_crowding(6.86, 8, 12), Some(6));
        assert_eq!(after_crowding(7.38, 8, 12), Some(7));
        assert_eq!(after_crowding(7.7, 8, 12), None);
        // Never as many as before, and never none.
        assert_eq!(after_crowding(0.0, 2, 4), Some(1));
        assert_eq!(after_crowding(0.0, 1, 4), None);
    }

    thread_local! {
        /// What this thread's test lets the four cores of its computer have had free.
        static FREE: Cell<Duration> = const { Cell::new(Duration::ZERO) };
    }

    fn on_four_cores() -> Threads {
        Threads {
            cores: 4,
            room: 4,
            now: 1,
            read: None,
            free: || Some(FREE.get()),
        }
    }

    /// Long enough for a new count, with `cores` of the four left free by other programs.
    fn pass(cores: f64) {
        let started = Instant::now();
        std::thread::sleep(SHORTEST);
        FREE.set(FREE.get() + started.elapsed().mul_f64(cores));
    }

    #[test]
    fn a_window_that_others_crowd_is_begun_again_with_fewer_threads() {
        let mut threads = on_four_cores();
        let mut attempts = Vec::new();
        // Two programs start on something heavy just after the window has.
        let decoded = threads.fit(4, |count, crowded| {
            attempts.push(count);
            pass(if count == 4 { 2.67 } else { 2.0 });
            if crowded() { Err("ended") } else { Ok("words") }
        });
        assert_eq!(decoded, Ok("words"));
        assert_eq!(attempts, [4, 2]);
        // So is the next window, a while later.
        pass(2.0);
        assert_eq!(threads.for_window(4), 2);
        // The two have ended. What was counted during a window is what the next one goes by, when
        // it follows at once.
        pass(3.9);
        assert!(!threads.crowded());
        assert_eq!(threads.for_window(4), 4);
    }

    #[test]
    fn a_window_that_fails_by_itself_is_not_begun_again() {
        let mut attempts = 0;
        let failed: Result<(), _> = on_four_cores().fit(4, |_, crowded| {
            attempts += 1;
            assert!(!crowded());
            Err("out of memory")
        });
        assert_eq!((failed, attempts), (Err("out of memory"), 1));
    }

    #[test]
    fn a_window_decoded_with_one_thread_is_never_crowded() {
        let mut threads = on_four_cores();
        // However little is asked for, one thread is the least.
        for most in [1, 0] {
            assert_eq!(threads.for_window(most), 1);
            pass(0.0);
            assert!(!threads.crowded());
        }
    }

    /// Each system's own counts. This thread's work is this program's, so it counts as left to it
    /// however busy the computer that runs the test is.
    #[test]
    fn the_system_says_how_many_cores_other_programs_leave() {
        let mut threads = Threads::default();
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(600) {
            std::hint::spin_loop();
        }
        let left = threads.left().expect("the system counts processor time");
        assert!(
            left > 0.1 && left < f64::from(threads.cores) + 1.0,
            "{left}"
        );
        // Asked again at once, it has nothing new to say.
        assert_eq!(threads.left(), None);
    }

    /// macOS has a count that goes on only a few times a second, and is the same in between.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_cores_are_counted_anew_however_often_they_are_asked_about() {
        let counted = || system::states().unwrap().iter().sum::<u64>();
        let mut last = counted();
        for _ in 0..30 {
            std::thread::sleep(Duration::from_millis(50));
            // Whatever the cores did meanwhile, they spent the time in one state or another.
            let now = counted();
            assert!(now > last, "{now} ticks after {last}");
            last = now;
        }
    }
}
