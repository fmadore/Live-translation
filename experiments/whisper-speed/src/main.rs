//! How long the app's Whisper takes over a live window of ten seconds on this computer: with each
//! number of threads, alone and beside programs that take all the processor time they are given,
//! and then with the number the app chooses. See README.md.

use std::error::Error;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use helper_common::threads::Threads;
use helper_common::verify::verify_file;
use whisper_rs::{WhisperContext, WhisperContextParameters, WhisperState};

/// The app's own: the same parameters, the same way of ending a window early.
#[allow(dead_code)]
#[path = "../../../src-tauri/whisper-vulkan/src/engine.rs"]
mod engine;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The files the app downloads (`src-tauri/src/whisper/models.rs`), at the same revision.
const REVISION: &str = "5359861c739e955e79d9a303bcbc70fb988958b1";
const MODELS: [(&str, &str, u64, &str); 4] = [
    (
        "tiny",
        "ggml-tiny-q5_1.bin",
        32_152_673,
        "818710568da3ca15689e31a743197b520007872ff9576237bda97bd1b469c3d7",
    ),
    (
        "base",
        "ggml-base-q5_1.bin",
        59_707_625,
        "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898",
    ),
    (
        "small",
        "ggml-small-q5_1.bin",
        190_085_487,
        "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
    ),
    (
        "turbo",
        "ggml-large-v3-turbo-q5_0.bin",
        574_041_195,
        "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
    ),
];

/// A live window, and what is in it halfway through.
const WINDOW: usize = 10 * 16_000;
const HALF: usize = WINDOW / 2;

fn main() -> Result<()> {
    if std::env::args().nth(1).is_some_and(|arg| arg == "--burn") {
        burn();
    }
    let cores = std::thread::available_parallelism()?.get();
    let models = option("--models", "tiny,base");
    let busy = numbers("--busy", &format!("0,{},{cores}", cores / 2))?;
    let counts: Vec<usize> = numbers("--threads", "1,2,3,4,6,8,10,12")?
        .into_iter()
        .filter(|&threads| threads <= cores)
        .collect();
    let limit = Duration::from_secs(option("--limit", "15").parse()?);

    println!("{}\n", computer(cores));
    print!("| model | busy programs |");
    counts.iter().for_each(|threads| print!(" {threads} |"));
    println!(" the app, from when they start | the app, after that | a preview |");
    println!("|---|---|{}---|---|---|", "---|".repeat(counts.len()));
    whisper_rs::install_logging_hooks();
    let samples = recording()?;
    for name in models.split(',') {
        let mut model = load(name)?;
        for &busy in &busy {
            print!("| {name} | {busy} |");
            let mut threads = Threads::default();
            std::thread::sleep(Duration::from_secs(1));
            // The app counted the free cores just before the others took them.
            let _others = Others::start(busy)?;
            let first = model.as_the_app(&mut threads, cores, &samples, false, limit);
            for &count in &counts {
                let time = median(|| model.with(count, &samples, limit));
                print!(" {} |", seconds(time, limit));
            }
            let later = median(|| model.as_the_app(&mut threads, cores, &samples, false, limit));
            let half = &samples[..HALF];
            let preview = median(|| model.as_the_app(&mut threads, cores, half, true, limit));
            println!(
                " {} | {} | {} |",
                seconds(first, limit),
                seconds(later, limit),
                seconds(preview, limit)
            );
        }
    }
    Ok(())
}

struct Model(WhisperState);

impl Model {
    /// How long a window takes with `threads` threads; `None` when more than `limit`.
    fn with(&mut self, threads: usize, samples: &[f32], limit: Duration) -> Option<Duration> {
        let started = Instant::now();
        let overdue = || started.elapsed() > limit;
        let threads = i32::try_from(threads).unwrap_or(i32::MAX);
        engine::run(&mut self.0, &decode(false), threads, samples, overdue)
            .is_ok()
            .then(|| started.elapsed())
    }

    /// The same as the app decodes it: with as many threads as there is room for, and begun again
    /// when others crowd it.
    fn as_the_app(
        &mut self,
        threads: &mut Threads,
        cores: usize,
        samples: &[f32],
        preview: bool,
        limit: Duration,
    ) -> Option<Duration> {
        let started = Instant::now();
        let overdue = || started.elapsed() > limit;
        let ran = threads.fit(at_most(cores), |count, crowded| {
            engine::run(&mut self.0, &decode(preview), count, samples, || {
                overdue() || crowded()
            })
        });
        ran.is_ok().then(|| started.elapsed())
    }
}

fn decode(preview: bool) -> engine::Decode {
    engine::Decode {
        language: Some("en".into()),
        preview,
        ..Default::default()
    }
}

/// `inference_threads` in `src-tauri/src/whisper/pipeline.rs`.
fn at_most(cores: usize) -> i32 {
    let threads = if cfg!(any(windows, target_arch = "x86_64")) {
        cores / 2
    } else {
        cores.saturating_sub(1)
    };
    i32::try_from(threads).unwrap_or(i32::MAX).clamp(1, 8)
}

/// The middle one of three, or the one that took too long.
fn median(mut run: impl FnMut() -> Option<Duration>) -> Option<Duration> {
    let mut times = [run()?, run()?, run()?];
    times.sort();
    Some(times[1])
}

fn seconds(time: Option<Duration>, limit: Duration) -> String {
    time.map_or_else(
        || format!("over {}", limit.as_secs()),
        |time| format!("{:.2}", time.as_secs_f64()),
    )
}

/// Programs that take all the processor time they are given, until this is dropped.
struct Others(Vec<Child>);

impl Others {
    fn start(count: usize) -> Result<Self> {
        let program = std::env::current_exe()?;
        let mut others = Self(Vec::new());
        for _ in 0..count {
            others.0.push(
                Command::new(&program)
                    .arg("--burn")
                    .stdin(Stdio::piped())
                    .spawn()?,
            );
        }
        Ok(others)
    }
}

impl Drop for Others {
    fn drop(&mut self) {
        for other in &mut self.0 {
            let _ = other.kill();
            let _ = other.wait();
        }
    }
}

/// One of those programs. It ends with the one that started it, even one that was stopped.
fn burn() -> ! {
    std::thread::spawn(|| {
        let _ = std::io::stdin().read_to_end(&mut Vec::new());
        std::process::exit(0);
    });
    let mut x = 1_u64;
    loop {
        x = std::hint::black_box(x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1));
    }
}

/// What the app would load `name` from, downloaded here the first time.
fn load(name: &str) -> Result<Model> {
    let (_, file, bytes, sha256) = MODELS
        .into_iter()
        .find(|(known, ..)| *known == name)
        .ok_or_else(|| format!("{name} is none of tiny, base, small and turbo"))?;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("models");
    let path: PathBuf = dir.join(file);
    if !path.exists() {
        std::fs::create_dir_all(&dir)?;
        let url = format!("https://huggingface.co/ggerganov/whisper.cpp/resolve/{REVISION}/{file}");
        eprintln!("downloading {url}");
        let fetched = Command::new("curl")
            .args(["--fail", "--location", "--silent", "--show-error"])
            .arg("--output")
            .arg(&path)
            .arg(&url)
            .status()?;
        if !fetched.success() {
            let _ = std::fs::remove_file(&path);
            return Err("the model could not be downloaded".into());
        }
    }
    verify_file(&path, bytes, sha256, "Whisper")
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let mut params = WhisperContextParameters::default();
    params.use_gpu(false);
    let context = WhisperContext::new_from_buffer_with_params(&std::fs::read(&path)?, params)?;
    Ok(Model(context.create_state()?))
}

/// The first window of the app's English rehearsal.
fn recording() -> Result<Vec<f32>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../src-tauri/resources/fixtures/rehearsal-en.wav");
    let samples = hound::WavReader::open(path)?
        .samples::<i16>()
        .take(WINDOW)
        .map(|sample| sample.map(|sample| f32::from(sample) / 32_768.0))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(samples)
}

/// The value after `name` on the command line.
fn option(name: &str, default: &str) -> String {
    std::env::args()
        .skip_while(|arg| arg != name)
        .nth(1)
        .unwrap_or_else(|| default.to_owned())
}

fn numbers(name: &str, default: &str) -> Result<Vec<usize>> {
    let list = option(name, default);
    let numbers = list.split(',').map(|number| number.trim().parse());
    Ok(numbers.collect::<std::result::Result<_, _>>()?)
}

/// What the times depend on besides the model.
fn computer(cores: usize) -> String {
    let processor = std::env::var("PROCESSOR_IDENTIFIER").ok().or_else(|| {
        let info = std::fs::read_to_string("/proc/cpuinfo").ok()?;
        let name = info.lines().find(|line| line.starts_with("model name"))?;
        Some(name.split_once(':')?.1.trim().to_owned())
    });
    format!(
        "{}, {cores} logical processors, {} built for {}{}",
        processor.as_deref().unwrap_or("Unknown processor"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        power()
    )
}

#[cfg(windows)]
fn power() -> &'static str {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: `status` lives through the call.
    if unsafe { GetSystemPowerStatus(&raw mut status) } == 0 {
        return "";
    }
    match status.ACLineStatus {
        0 => ", on battery",
        1 => ", plugged in",
        _ => "",
    }
}

#[cfg(not(windows))]
fn power() -> &'static str {
    ""
}
