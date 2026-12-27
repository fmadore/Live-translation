//! How many threads ggml decodes a window with: no more than the cores other programs and the
//! operating system leave available.
//!
//! ggml's threads meet after every operation, hundreds of times for each word, and spin while they
//! wait for one another. Nothing is quicker while each has a core to itself. Once another program
//! takes one of those cores — or Windows parks part of the processor (as Windows 11 does on
//! Snapdragon laptops, leaving 6 of 12 cores parked under Balanced mode) — the thread that loses
//! its core stands still until its next turn, and all the others spin until then. On four cores
//! with two taken, Whisper Tiny needed 2 s for a ten-second window with two threads and more than
//! 15 with four; on a 12-core Snapdragon X Elite with 6 cores parked, it needed 0.37 s with 6
//! threads and more than 15 with 7 or 8 (`experiments/whisper-speed`).
//!
//! So the busy time of the system and of this process are counted separately (parked cores show up
//! as idle in `GetSystemTimes`, never in non-idle busy time), and on Windows `GetSystemCpuSetInformation`
//! reports how many cores are actually unparked. While decoding, a window that other programs or
//! core parking crowd is begun again with fewer threads, and the unparked ceiling is remembered so
//! the next window after an idle pause does not jump back above it. On Windows, decoding also
//! briefly opts the process out of background EcoQoS throttling (`ProcessPowerThrottling`) so a
//! session running behind Zoom or Teams is not contained to the smallest efficiency cluster.

use std::time::{Duration, Instant};

/// The systems count processor time in steps of 10 to 16 ms, so over less than this the counts say
/// little.
const SHORTEST: Duration = Duration::from_millis(200);
/// A core this close to free counts as free: no computer is ever quite idle.
const NEARLY: f64 = 0.2;
/// A window goes on while its threads lack no more than this much of a core between them.
const SPARED: f64 = 0.35;
/// When non-idle system load is within this much of the currently unparked cores, every unparked
/// core is saturated and Windows is holding the rest parked despite demand.
const SATURATED: f64 = 0.5;

/// Processor time summed across every core since an arbitrary epoch: `busy` is all non-idle core
/// time (excluding idle and parked cores) and `own` is this process's own time on them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Sample {
    busy: Duration,
    own: Duration,
}

/// Core utilisation over the last measurement interval, in units of whole cores.
#[derive(Debug, Clone, Copy)]
struct Load {
    busy: f64,
    own: f64,
}

impl Load {
    /// Cores used by programs other than this one.
    fn other(self) -> f64 {
        (self.busy - self.own).max(0.0)
    }
}

/// The number of threads to decode with, from one window to the next.
pub struct Threads {
    cores: i32,
    /// Highest number of cores the system has let work run on at once; starts at `cores`, drops
    /// when `crowded` sees Windows hold cores parked under full multi-thread load, and rises again
    /// if system busy time later exceeds it.
    usable: i32,
    /// How many threads the last count found room for, and how many the window being decoded has.
    room: i32,
    now: i32,
    /// When the counters were last read, and what they were.
    read: Option<(Instant, Sample)>,
    /// What reads them: [`system::sample`], but in a test.
    sample: fn() -> Option<Sample>,
    /// How many logical processors are currently unparked (`None` on Unix), but in a test.
    unparked: fn() -> Option<i32>,
}

impl Default for Threads {
    /// As many as each window asks for, until the free cores have been counted.
    fn default() -> Self {
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let cores = i32::try_from(cores).unwrap_or(i32::MAX);
        Self {
            cores,
            usable: cores,
            room: cores,
            now: 1,
            read: system::sample().map(|sample| (Instant::now(), sample)),
            sample: system::sample,
            unparked: system::unparked,
        }
    }
}

impl Threads {
    /// Decode a window with at most `most` threads. `attempt` is given how many to take, and what
    /// to ask between two of the window's words, from whichever thread: once that says yes, other
    /// programs or parked cores have crowded the window, and the attempt is best ended with an
    /// error. It is then made again, with fewer.
    pub fn fit<T, E>(
        &mut self,
        mut most: i32,
        mut attempt: impl FnMut(i32, &mut (dyn FnMut() -> bool + Send)) -> Result<T, E>,
    ) -> Result<T, E> {
        let _qos = system::high_qos();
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
        if let Some(load) = self.load() {
            self.raise_usable(load.busy);
            let active = self.active_for_window(load);
            let left = (f64::from(active) - load.other()).max(0.0);
            self.room = fitting(left, active);
        }
        self.now = self.room.min(self.usable).min(most).max(1);
        self.now
    }

    /// Whether other programs or parked cores have crowded the window being decoded, so that it is
    /// best begun again with fewer threads. Never yes for one that a single thread is decoding.
    fn crowded(&mut self) -> bool {
        let Some(load) = self.load() else {
            return false;
        };
        self.raise_usable(load.busy);
        let active =
            (self.unparked)().map_or(self.usable, |unparked| unparked.clamp(1, self.cores));
        let left = (f64::from(active) - load.other()).max(0.0);
        let fewer = after_crowding(left, self.now, active);
        if fewer.is_some() && active < self.usable {
            self.usable = active;
        }
        // Windows that follow one another at once have no other count between them than these.
        self.room = fewer.unwrap_or_else(|| fitting(left, active));
        fewer.is_some()
    }

    /// How many cores are available to divide before a window starts. While the computer is idle,
    /// Windows parks cores on purpose and unparks them on demand, so we use `usable`; once every
    /// unparked core is already saturated by busy work, Windows is holding the rest parked despite
    /// demand and only the unparked ones are available.
    fn active_for_window(&self, load: Load) -> i32 {
        let mut active = self.usable;
        if let Some(unparked) = (self.unparked)() {
            let unparked = unparked.clamp(1, self.cores);
            if load.busy >= f64::from(unparked) - SATURATED {
                active = active.min(unparked);
            }
        }
        active
    }

    /// If the OS later unparks more cores (for instance when plugged in or switched to Best
    /// Performance), let `usable` rise to what was actually seen running.
    fn raise_usable(&mut self, busy: f64) {
        if busy > f64::from(self.usable) + NEARLY {
            self.usable = fitting(busy, self.cores);
        }
    }

    /// System and own core usage since the last count, which this one replaces. `None` when that
    /// was a moment ago, or where the system does not say.
    fn load(&mut self) -> Option<Load> {
        let now = Instant::now();
        if self
            .read
            .is_some_and(|(at, _)| now.duration_since(at) < SHORTEST)
        {
            return None;
        }
        let sample = (self.sample)()?;
        let (at, before) = self.read.replace((now, sample))?;
        let elapsed = now.duration_since(at).as_secs_f64();
        if elapsed <= 0.0 {
            return None;
        }
        let busy = sample.busy.checked_sub(before.busy)?.as_secs_f64() / elapsed;
        let own = sample.own.checked_sub(before.own)?.as_secs_f64() / elapsed;
        Some(Load { busy, own })
    }
}

/// The most cores the operating system will unpark under load, up to `max`.
///
/// On Windows 11 (particularly Snapdragon and hybrid laptops under Balanced mode), the OS may keep
/// half the cores parked even under full multi-thread demand, which causes `ggml`'s spinning
/// barrier to stall when given more threads than unparked cores. A 150 ms burst of independent
/// workers (with no barrier) finds the limit without stalling. On systems without core parking,
/// returns `max` immediately.
pub fn unparkable_cores(max: i32) -> i32 {
    if max <= 1 {
        return max.max(1);
    }
    system::unparkable_cores(max).unwrap_or(max)
}

/// The most threads, up to `most`, that `left` cores hold with one each.
fn fitting(left: f64, most: i32) -> i32 {
    (2..=most)
        .rev()
        .find(|&threads| f64::from(threads) <= left + NEARLY)
        .unwrap_or(1)
}

/// How many threads to begin a window again with that was being decoded with `threads` while other
/// programs left only `left` of the `cores` active on the computer to it; `None` when that was
/// enough, or when there are no fewer.
fn after_crowding(left: f64, threads: i32, cores: i32) -> Option<i32> {
    let (running, cores) = (f64::from(threads), f64::from(cores));
    if threads < 2 || left + SPARED >= running {
        return None;
    }
    // The others were held up as much as these threads were: every thread had the same share of a
    // core, so what they had is less than what they are after.
    let share = (left / running).max(0.05);
    let wanted = (cores - left).max(0.0) / share;
    Some(fitting(cores - wanted, threads - 1))
}

#[cfg(windows)]
mod system {
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::SystemInformation::{
        CpuSetInformation, GetSystemCpuSetInformation, SYSTEM_CPU_SET_INFORMATION,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetProcessTimes, GetSystemTimes,
        PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        PROCESS_POWER_THROTTLING_STATE, ProcessPowerThrottling, SetProcessInformation,
    };

    use super::Sample;

    const NONE: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };

    /// Bit 0 of `SYSTEM_CPU_SET_INFORMATION::Anonymous.CpuSet.Anonymous1.AllFlags`
    /// (`SYSTEM_CPU_SET_INFORMATION_PARKED_FLAG` in WinNT.h).
    const PARKED_FLAG: u8 = 1;

    /// Refcount for active `HighQos` guards so nested or parallel callers do not reset power
    /// throttling prematurely.
    static HIGH_QOS: Mutex<usize> = Mutex::new(0);

    pub struct HighQos;

    /// Opt this process out of background EcoQoS throttling while decoding, restoring automatic OS
    /// power management on drop.
    pub fn high_qos() -> HighQos {
        let mut count = HIGH_QOS.lock().unwrap_or_else(|e| e.into_inner());
        if *count == 0 {
            set_power_throttling(PROCESS_POWER_THROTTLING_EXECUTION_SPEED, 0);
        }
        *count += 1;
        HighQos
    }

    impl Drop for HighQos {
        fn drop(&mut self) {
            let mut count = HIGH_QOS.lock().unwrap_or_else(|e| e.into_inner());
            *count = count.saturating_sub(1);
            if *count == 0 {
                set_power_throttling(0, 0);
            }
        }
    }

    fn set_power_throttling(control_mask: u32, state_mask: u32) {
        let state = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: control_mask,
            StateMask: state_mask,
        };
        let Ok(size) = u32::try_from(size_of::<PROCESS_POWER_THROTTLING_STATE>()) else {
            return;
        };
        // SAFETY: `state` lives through the call and matches `ProcessPowerThrottling`.
        unsafe {
            SetProcessInformation(
                GetCurrentProcess(),
                ProcessPowerThrottling,
                (&raw const state).cast::<c_void>(),
                size,
            );
        }
    }

    /// A `FILETIME` that holds a length of time counts it in units of 100 nanoseconds.
    fn duration(time: FILETIME) -> Duration {
        let units = (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
        Duration::from_micros(units / 10)
    }

    pub fn sample() -> Option<Sample> {
        let (mut idle, mut kernel, mut user) = (NONE, NONE, NONE);
        // SAFETY: the three live through the call.
        let read = unsafe { GetSystemTimes(&raw mut idle, &raw mut kernel, &raw mut user) };
        if read == 0 {
            return None;
        }
        // `GetSystemTimes` includes idle (and parked) time inside `kernel`.
        let busy = duration(kernel).saturating_sub(duration(idle)) + duration(user);

        let (mut created, mut exited, mut own_kernel, mut own_user) = (NONE, NONE, NONE, NONE);
        // SAFETY: the four live through the call, and this process's handle needs no closing.
        let read = unsafe {
            GetProcessTimes(
                GetCurrentProcess(),
                &raw mut created,
                &raw mut exited,
                &raw mut own_kernel,
                &raw mut own_user,
            )
        };
        if read == 0 {
            return None;
        }
        let own = duration(own_kernel) + duration(own_user);
        Some(Sample { busy, own })
    }

    /// Count of logical processors that Windows has not parked right now.
    pub fn unparked() -> Option<i32> {
        // SAFETY: pseudo-handle for current process; needs no closing.
        let process = unsafe { GetCurrentProcess() };
        let mut needed: u32 = 0;
        // SAFETY: query required buffer length with null buffer.
        unsafe {
            GetSystemCpuSetInformation(null_mut(), 0, &raw mut needed, process, 0);
        }
        let needed_bytes = usize::try_from(needed).ok()?;
        if needed_bytes < size_of::<SYSTEM_CPU_SET_INFORMATION>() {
            return None;
        }
        // 8-byte aligned storage matching `SYSTEM_CPU_SET_INFORMATION`'s max field alignment.
        let mut storage = vec![0_u64; needed_bytes.div_ceil(size_of::<u64>())];
        let mut returned: u32 = 0;
        let capacity = u32::try_from(storage.len() * size_of::<u64>()).ok()?;
        // SAFETY: `storage` has `capacity` writable bytes and 8-byte alignment.
        let ok = unsafe {
            GetSystemCpuSetInformation(
                storage.as_mut_ptr().cast::<SYSTEM_CPU_SET_INFORMATION>(),
                capacity,
                &raw mut returned,
                process,
                0,
            )
        };
        if ok == 0 {
            return None;
        }
        let limit = usize::try_from(returned)
            .ok()?
            .min(storage.len() * size_of::<u64>());
        let base = storage.as_ptr().cast::<u8>();
        let min_size = size_of::<SYSTEM_CPU_SET_INFORMATION>();
        let mut offset = 0;
        let mut count: i32 = 0;
        while offset + min_size <= limit {
            // SAFETY: `offset + min_size <= limit` stays within `storage`, and `read_unaligned`
            // avoids any alignment assumption if a future Windows version changes record stride.
            let entry = unsafe {
                base.add(offset)
                    .cast::<SYSTEM_CPU_SET_INFORMATION>()
                    .read_unaligned()
            };
            let step = usize::try_from(entry.Size).ok()?;
            if step < min_size || offset + step > limit {
                break;
            }
            if entry.Type == CpuSetInformation {
                // SAFETY: `Type == CpuSetInformation` selects the `CpuSet` union variant, and
                // `AllFlags` is the raw byte overlay of its bitfield.
                let flags = unsafe { entry.Anonymous.CpuSet.Anonymous1.AllFlags };
                if (flags & PARKED_FLAG) == 0 {
                    count = count.saturating_add(1);
                }
            }
            offset += step;
        }
        (count > 0).then_some(count)
    }

    pub fn unparkable_cores(max: i32) -> Option<i32> {
        let before = unparked()?;
        if before >= max {
            return Some(max);
        }
        let _qos = high_qos();
        let workers = usize::try_from(max).ok()?;
        let stop = AtomicBool::new(false);
        let mut peak = before;
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    let mut x = 1_u64;
                    while !stop.load(Ordering::Relaxed) {
                        for _ in 0..10_000 {
                            x = std::hint::black_box(
                                x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1),
                            );
                        }
                    }
                });
            }
            for _ in 0..3 {
                std::thread::sleep(Duration::from_millis(50));
                if let Some(now) = unparked() {
                    peak = peak.max(now);
                    if peak >= max {
                        break;
                    }
                }
            }
            stop.store(true, Ordering::Relaxed);
        });
        Some(peak.clamp(1, max))
    }
}

#[cfg(unix)]
mod system {
    use std::time::Duration;

    use super::Sample;

    pub struct HighQos;

    pub fn high_qos() -> HighQos {
        HighQos
    }

    pub fn unparked() -> Option<i32> {
        None
    }

    pub fn unparkable_cores(_max: i32) -> Option<i32> {
        None
    }

    /// `count` ticks of the clock that processor time is counted with.
    fn ticks(count: u64) -> Option<Duration> {
        // SAFETY: `sysconf` only reads.
        let each_second = u64::try_from(unsafe { libc::sysconf(libc::_SC_CLK_TCK) }).ok()?;
        let micros = count.checked_mul(1_000_000)?.checked_div(each_second)?;
        Some(Duration::from_micros(micros))
    }

    #[cfg(target_os = "linux")]
    fn busy() -> Option<Duration> {
        // "cpu  user nice system idle iowait irq softirq steal …": all cores since boot.
        // Guest columns (8, 9) are already included in user/nice, so stop at column 8 and exclude
        // idle (3) and iowait (4).
        let stat = std::fs::read_to_string("/proc/stat").ok()?;
        let all = stat.lines().next()?.strip_prefix("cpu ")?;
        let busy = all
            .split_whitespace()
            .take(8)
            .enumerate()
            .filter(|(i, _)| *i != 3 && *i != 4)
            .map(|(_, count)| count.parse::<u64>().ok())
            .sum::<Option<u64>>()?;
        ticks(busy)
    }

    #[cfg(target_os = "macos")]
    fn busy() -> Option<Duration> {
        let s = states()?;
        let active = s[libc::CPU_STATE_USER as usize]
            + s[libc::CPU_STATE_SYSTEM as usize]
            + s[libc::CPU_STATE_NICE as usize];
        ticks(active)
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
    fn busy() -> Option<Duration> {
        None
    }

    fn own() -> Option<Duration> {
        let mut time = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `time` lives through the call.
        let read = unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &raw mut time) };
        let (seconds, nanoseconds) = (time.tv_sec.try_into().ok()?, time.tv_nsec.try_into().ok()?);
        (read == 0).then(|| Duration::new(seconds, nanoseconds))
    }

    pub fn sample() -> Option<Sample> {
        Some(Sample {
            busy: busy()?,
            own: own()?,
        })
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
    /// are given, twelve cores by the same arithmetic, and twelve cores with six parked.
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
        // Twelve cores with six parked: eight threads on six unparked cores drop straight to six.
        assert_eq!(after_crowding(5.97, 8, 6), Some(6));
        // Six threads on six unparked cores with no other load keep going.
        assert_eq!(after_crowding(5.95, 6, 6), None);
        // Six threads on six unparked cores beside six busy programs drop to one.
        assert_eq!(after_crowding(3.0, 6, 6), Some(1));
        // Never as many as before, and never none.
        assert_eq!(after_crowding(0.0, 2, 4), Some(1));
        assert_eq!(after_crowding(0.0, 1, 4), None);
    }

    thread_local! {
        /// Cumulative system busy and own time in unit tests.
        static SAMPLE: Cell<Sample> = const { Cell::new(Sample { busy: Duration::ZERO, own: Duration::ZERO }) };
        /// Currently unparked core count in unit tests (`None` simulates Unix).
        static UNPARKED: Cell<Option<i32>> = const { Cell::new(None) };
    }

    fn fake(cores: i32, unparked: Option<i32>) -> Threads {
        SAMPLE.set(Sample::default());
        UNPARKED.set(unparked);
        Threads {
            cores,
            usable: cores,
            room: cores,
            now: 1,
            read: None,
            sample: || Some(SAMPLE.get()),
            unparked: || UNPARKED.get(),
        }
    }

    /// Long enough for a new count, with `busy` total active cores and `own` of them ours.
    fn pass(busy: f64, own: f64) {
        let started = Instant::now();
        std::thread::sleep(SHORTEST);
        let dt = started.elapsed();
        let prev = SAMPLE.get();
        SAMPLE.set(Sample {
            busy: prev.busy + dt.mul_f64(busy),
            own: prev.own + dt.mul_f64(own),
        });
    }

    #[test]
    fn a_window_that_others_crowd_is_begun_again_with_fewer_threads() {
        let mut threads = fake(4, None);
        let mut attempts = Vec::new();
        // Two programs start on something heavy just after the window has.
        let decoded = threads.fit(4, |count, crowded| {
            attempts.push(count);
            if count == 4 {
                pass(4.0, 2.67);
            } else {
                pass(4.0, 2.0);
            }
            if crowded() { Err("ended") } else { Ok("words") }
        });
        assert_eq!(decoded, Ok("words"));
        assert_eq!(attempts, [4, 2]);
        // So is the next window, a while later.
        pass(2.0, 0.0);
        assert_eq!(threads.for_window(4), 2);
        // The two have ended. What was counted during a window is what the next one goes by, when
        // it follows at once.
        pass(0.1, 0.0);
        assert!(!threads.crowded());
        assert_eq!(threads.for_window(4), 4);
    }

    /// Snapdragon X Elite (12 cores, Windows parks 6): parked cores show up as idle in
    /// `GetSystemTimes`, never in `busy`, and `unparked` exposes the active ceiling.
    #[test]
    fn parked_cores_lower_the_thread_count_and_are_remembered_after_idle_pauses() {
        let mut threads = fake(12, Some(6));
        let mut attempts = Vec::new();
        // Asked for 8 threads while Windows keeps 6 parked (0 other load, 6 busy/own).
        let decoded = threads.fit(8, |count, crowded| {
            attempts.push(count);
            pass(6.0, 6.0);
            if crowded() { Err("ended") } else { Ok("words") }
        });
        assert_eq!(decoded, Ok("words"));
        assert_eq!(attempts, [8, 6]);

        // An idle pause: Windows parks down to 2 cores, yet the next window still uses 6 (not 2,
        // and not 8!).
        UNPARKED.set(Some(2));
        pass(0.0, 0.0);
        assert_eq!(threads.for_window(8), 6);

        // Busy background programs saturate all 4 unparked efficiency cores: `for_window` sees all
        // unparked cores saturated (`other == 4` on `unparked == 4`) and drops straight to 1.
        UNPARKED.set(Some(4));
        pass(4.0, 0.0);
        assert_eq!(threads.for_window(8), 1);

        // If the laptop later unparks more cores (e.g. switched to Best Performance), `usable`
        // rises with observed busy cores.
        UNPARKED.set(Some(10));
        pass(9.0, 8.0);
        assert_eq!(threads.for_window(8), 8);
    }

    #[test]
    fn a_window_that_fails_by_itself_is_not_begun_again() {
        let mut attempts = 0;
        let failed: Result<(), _> = fake(4, None).fit(4, |_, crowded| {
            attempts += 1;
            assert!(!crowded());
            Err("out of memory")
        });
        assert_eq!((failed, attempts), (Err("out of memory"), 1));
    }

    #[test]
    fn a_window_decoded_with_one_thread_is_never_crowded() {
        let mut threads = fake(4, None);
        // However little is asked for, one thread is the least.
        for most in [1, 0] {
            assert_eq!(threads.for_window(most), 1);
            pass(4.0, 0.0);
            assert!(!threads.crowded());
        }
    }

    /// Each system's own counts. This thread's work is this program's, so it counts as `own` and
    /// `busy` however busy the computer that runs the test is.
    #[test]
    fn the_system_says_how_many_cores_are_busy_and_ours() {
        let mut threads = Threads::default();
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(600) {
            std::hint::spin_loop();
        }
        let load = threads.load().expect("the system counts processor time");
        assert!(
            load.own > 0.1 && load.own < f64::from(threads.cores) + 1.0,
            "{load:?}"
        );
        assert!(
            load.busy + 0.25 >= load.own && load.busy < f64::from(threads.cores) + 1.0,
            "{load:?}"
        );
        // Asked again at once, it has nothing new to say.
        assert!(threads.load().is_none());
    }

    #[cfg(windows)]
    #[test]
    fn windows_reports_unparked_cores_within_logical_count() {
        let cores = i32::try_from(std::thread::available_parallelism().unwrap().get()).unwrap();
        let unparked = system::unparked().expect("GetSystemCpuSetInformation");
        assert!((1..=cores).contains(&unparked), "{unparked} of {cores}");
        let cap = unparkable_cores(cores);
        assert!((1..=cores).contains(&cap), "{cap} of {cores}");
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
