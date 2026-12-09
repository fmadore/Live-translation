//! Trial: Cohere Transcribe 2 Nano beside the app's Whisper, on the same clips.
//!
//! One engine per build (`--features whisper` or `--features cohere`): whisper.cpp and
//! transcribe.cpp each bring a static ggml, and linked together one silently runs on the other's
//! (README.md). One engine per run, too, so the peak memory reported is that engine's alone.
//!
//! ```text
//! cohere-trial --engine cohere|whisper --model PATH --manifest TSV
//!              [--threads N] [--auto] [--snr DB] [--reverb] [--out TSV]
//! ```
//!
//! The manifest has one clip per line: WAV path, language code, reference text (tab-separated).
//! Each clip is decoded whole, as one caption window (FLEURS clips are 5-25 s, the app's windows
//! 10 s, or up to 28 s in a backlog).

use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

const RATE: u32 = 16_000;

struct Args {
    engine: String,
    model: PathBuf,
    manifest: PathBuf,
    threads: i32,
    auto: bool,
    snr: Option<f32>,
    reverb: bool,
    out: Option<PathBuf>,
}

fn args() -> Result<Args, String> {
    let mut args = Args {
        engine: String::new(),
        model: PathBuf::new(),
        manifest: PathBuf::new(),
        threads: 4,
        auto: false,
        snr: None,
        reverb: false,
        out: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--engine" => args.engine = value()?,
            "--model" => args.model = value()?.into(),
            "--manifest" => args.manifest = value()?.into(),
            "--threads" => args.threads = value()?.parse().map_err(|e| format!("{e}"))?,
            "--auto" => args.auto = true,
            "--snr" => args.snr = Some(value()?.parse().map_err(|e| format!("{e}"))?),
            "--reverb" => args.reverb = true,
            "--out" => args.out = Some(value()?.into()),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if args.engine.is_empty() || args.model.as_os_str().is_empty() {
        return Err("--engine and --model are required".into());
    }
    Ok(args)
}

/// What one engine returns for a window.
struct Decoded {
    text: String,
    /// The language the engine reported, when it reports one.
    language: Option<String>,
}

enum Engine {
    #[cfg(feature = "whisper")]
    Whisper {
        state: whisper_rs::WhisperState,
        // Kept alive for the state.
        _context: whisper_rs::WhisperContext,
    },
    #[cfg(feature = "cohere")]
    Cohere {
        session: transcribe_cpp::Session,
        _model: transcribe_cpp::Model,
    },
}

impl Engine {
    #[cfg_attr(not(feature = "cohere"), allow(unused_variables))]
    fn load(kind: &str, path: &Path, threads: i32) -> Result<Self, String> {
        match kind {
            #[cfg(feature = "whisper")]
            "whisper" => {
                let context = whisper_rs::WhisperContext::new_with_params(
                    path.to_str().ok_or("model path is not UTF-8")?,
                    whisper_rs::WhisperContextParameters::default(),
                )
                .map_err(|e| format!("whisper load: {e}"))?;
                let state = context
                    .create_state()
                    .map_err(|e| format!("whisper state: {e}"))?;
                Ok(Self::Whisper {
                    state,
                    _context: context,
                })
            }
            #[cfg(feature = "cohere")]
            "cohere" => {
                transcribe_cpp::disable_logging();
                let model = transcribe_cpp::Model::load_with(
                    path,
                    &transcribe_cpp::ModelOptions {
                        backend: transcribe_cpp::Backend::Cpu,
                        ..Default::default()
                    },
                )
                .map_err(|e| format!("cohere load: {e}"))?;
                let session = model
                    .session_with(&transcribe_cpp::SessionOptions {
                        n_threads: threads,
                        ..Default::default()
                    })
                    .map_err(|e| format!("cohere session: {e}"))?;
                Ok(Self::Cohere {
                    session,
                    _model: model,
                })
            }
            other => Err(format!("engine {other} is not in this build")),
        }
    }

    #[cfg_attr(not(feature = "whisper"), allow(unused_variables))]
    fn decode(&mut self, samples: &[f32], language: Option<&str>, threads: i32) -> Decoded {
        match self {
            #[cfg(feature = "whisper")]
            Self::Whisper { state, .. } => {
                // The app's parameters for a window (`whisper-vulkan/src/engine.rs`,
                // `decode_params`), without the names-and-terms prompt.
                let mut params =
                    whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::Greedy {
                        best_of: 1,
                    });
                params.set_language(language);
                params.set_translate(false);
                params.set_no_context(true);
                params.set_n_threads(threads);
                params.set_print_progress(false);
                params.set_print_realtime(false);
                params.set_print_timestamps(false);
                params.set_print_special(false);
                params.set_suppress_blank(true);
                params.set_suppress_nst(true);
                if let Err(error) = state.full(params, samples) {
                    return Decoded {
                        text: format!("<error: {error}>"),
                        language: None,
                    };
                }
                let mut text = String::new();
                for segment in state.as_iter() {
                    if let Ok(part) = segment.to_str_lossy() {
                        text.push_str(&part);
                    }
                }
                Decoded {
                    text: text.trim().to_owned(),
                    language: whisper_rs::get_lang_str(state.full_lang_id_from_state())
                        .map(str::to_owned),
                }
            }
            #[cfg(feature = "cohere")]
            Self::Cohere { session, .. } => {
                let options = transcribe_cpp::RunOptions {
                    language: language.map(str::to_owned),
                    timestamps: transcribe_cpp::TimestampKind::None,
                    ..Default::default()
                };
                match session.run(samples, &options) {
                    Ok(transcript) => Decoded {
                        text: transcript.text.trim().to_owned(),
                        language: transcript.language,
                    },
                    Err(error) => Decoded {
                        text: format!("<error: {error}>"),
                        language: None,
                    },
                }
            }
        }
    }
}

fn read_wav(path: &Path) -> Result<Vec<f32>, String> {
    let mut reader =
        hound::WavReader::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let spec = reader.spec();
    if spec.sample_rate != RATE {
        return Err(format!(
            "{}: {} Hz, not 16 kHz",
            path.display(),
            spec.sample_rate
        ));
    }
    let channels = usize::from(spec.channels);
    let interleaved: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().filter_map(Result::ok).collect(),
        hound::SampleFormat::Int => {
            let scale = (1_i64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .filter_map(Result::ok)
                .map(|s| s as f32 / scale)
                .collect()
        }
    };
    Ok(interleaved
        .chunks(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect())
}

/// A small deterministic generator, so every engine hears the same noise.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1_u64 << 23) as f32 - 1.0
    }
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt()
}

/// Pink noise (Paul Kellet's economy filter over white noise).
fn pink(len: usize, rng: &mut Rng) -> Vec<f32> {
    let (mut b0, mut b1, mut b2) = (0.0_f32, 0.0_f32, 0.0_f32);
    (0..len)
        .map(|_| {
            let white = rng.next();
            b0 = 0.99765 * b0 + white * 0.099_046;
            b1 = 0.96300 * b1 + white * 0.296_516_4;
            b2 = 0.57000 * b2 + white * 1.052_691_3;
            b0 + b1 + b2 + white * 0.1848
        })
        .collect()
}

/// A crude far-field room: the direct sound plus a sparse, exponentially decaying tail
/// (RT60 0.6 s), at about the same energy as the direct sound.
fn reverberate(samples: &[f32], rng: &mut Rng) -> Vec<f32> {
    let rt60 = 0.6_f32;
    let taps: Vec<(usize, f32)> = (0..1000)
        .map(|_| {
            let t = 0.005 + (rng.next() + 1.0) / 2.0 * rt60;
            let gain = rng.next() * 0.15 * (-6.9 * t / rt60).exp();
            ((t * RATE as f32) as usize, gain)
        })
        .collect();
    let mut out = samples.to_vec();
    for (delay, gain) in taps {
        for (i, s) in samples.iter().enumerate() {
            if let Some(o) = out.get_mut(i + delay) {
                *o += s * gain;
            }
        }
    }
    out
}

fn degrade(samples: &[f32], snr: Option<f32>, reverb: bool, seed: u64) -> Vec<f32> {
    let mut rng = Rng(seed | 1);
    let mut out = if reverb {
        reverberate(samples, &mut rng)
    } else {
        samples.to_vec()
    };
    if let Some(snr) = snr {
        let noise = pink(out.len(), &mut rng);
        let gain = rms(&out) / rms(&noise) / 10_f32.powf(snr / 20.0);
        for (o, n) in out.iter_mut().zip(noise) {
            *o += n * gain;
        }
    }
    let peak = out.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
    if peak > 1.0 {
        out.iter_mut().for_each(|s| *s /= peak);
    }
    out
}

/// Languages scored by character: no spaces between words.
fn by_character(language: &str) -> bool {
    matches!(language, "zh" | "ja")
}

/// Lowercase, punctuation and symbols out; words, or characters for Chinese and Japanese.
fn units(text: &str, language: &str) -> Vec<String> {
    let cleaned: String = text
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    if by_character(language) {
        cleaned
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(String::from)
            .collect()
    } else {
        cleaned.split_whitespace().map(str::to_owned).collect()
    }
}

fn edit_distance(reference: &[String], hypothesis: &[String]) -> usize {
    let mut previous: Vec<usize> = (0..=hypothesis.len()).collect();
    for (i, r) in reference.iter().enumerate() {
        let mut current = vec![i + 1; hypothesis.len() + 1];
        for (j, h) in hypothesis.iter().enumerate() {
            let substitution = previous[j] + usize::from(r != h);
            current[j + 1] = substitution.min(previous[j + 1] + 1).min(current[j] + 1);
        }
        previous = current;
    }
    previous[hypothesis.len()]
}

fn peak_memory_mib() -> Option<f64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    let kib: f64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib / 1024.0)
}

#[derive(Default)]
struct Tally {
    errors: usize,
    units: usize,
    audio_s: f64,
    compute_s: f64,
    clips: usize,
    runaway: usize,
    wrong_language: usize,
    slowest_s: f64,
}

fn main() {
    let args = match args() {
        Ok(args) => args,
        Err(message) => {
            eprintln!("cohere-trial: {message}");
            std::process::exit(2);
        }
    };
    let manifest = fs::read_to_string(&args.manifest).expect("manifest");
    let started = Instant::now();
    let mut engine = Engine::load(&args.engine, &args.model, args.threads).unwrap_or_else(|e| {
        eprintln!("cohere-trial: {e}");
        std::process::exit(1);
    });
    let load_s = started.elapsed().as_secs_f64();

    let mut out = args
        .out
        .as_ref()
        .map(|p| fs::File::create(p).expect("output file"));
    let mut tallies: Vec<(String, Tally)> = Vec::new();
    for (index, line) in manifest.lines().enumerate() {
        let mut fields = line.splitn(3, '\t');
        let (Some(path), Some(language), Some(reference)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let reference = reference.replace("\\\t", " ");
        let clean = read_wav(Path::new(path)).expect("clip");
        let samples = degrade(&clean, args.snr, args.reverb, index as u64 + 1);
        let hint = (!args.auto).then_some(language);
        let begun = Instant::now();
        let decoded = engine.decode(&samples, hint, args.threads);
        let compute_s = begun.elapsed().as_secs_f64();

        let reference_units = units(&reference, language);
        let hypothesis_units = units(&decoded.text, language);
        let errors = edit_distance(&reference_units, &hypothesis_units);
        let tally = match tallies.iter().position(|(l, _)| l == language) {
            Some(i) => &mut tallies[i].1,
            None => {
                tallies.push((language.to_owned(), Tally::default()));
                &mut tallies.last_mut().expect("just pushed").1
            }
        };
        tally.errors += errors;
        tally.units += reference_units.len();
        tally.audio_s += samples.len() as f64 / f64::from(RATE);
        tally.compute_s += compute_s;
        tally.clips += 1;
        tally.slowest_s = tally.slowest_s.max(compute_s);
        // A loop or an invented continuation: far more output than was said.
        if hypothesis_units.len() > reference_units.len() * 3 / 2 + 5 {
            tally.runaway += 1;
        }
        if args.auto
            && decoded
                .language
                .as_deref()
                .is_some_and(|detected| detected != language)
        {
            tally.wrong_language += 1;
        }
        if let Some(out) = out.as_mut() {
            writeln!(
                out,
                "{path}\t{language}\t{}\t{compute_s:.3}\t{errors}\t{}\t{}",
                decoded.language.as_deref().unwrap_or("-"),
                reference_units.len(),
                decoded.text.replace(['\t', '\n'], " ")
            )
            .expect("write");
        }
    }

    // Nothing said: does the engine invent text over silence or a quiet hiss?
    let mut silence_report = String::new();
    let mut rng = Rng(7);
    let hiss: Vec<f32> = pink(10 * RATE as usize, &mut rng);
    let hiss_gain = 0.003 / rms(&hiss);
    let quiet = [
        ("silence", vec![0.0_f32; 10 * RATE as usize]),
        (
            "hiss",
            hiss.iter().map(|s| s * hiss_gain).collect::<Vec<_>>(),
        ),
    ];
    for (name, samples) in quiet {
        let decoded = engine.decode(&samples, Some("en"), args.threads);
        let _ = write!(silence_report, "{name}: {:?}  ", decoded.text);
    }

    let condition = match (args.snr, args.reverb) {
        (None, false) => "clean".to_owned(),
        (Some(snr), false) => format!("pink noise {snr} dB SNR"),
        (None, true) => "reverb".to_owned(),
        (Some(snr), true) => format!("reverb + pink noise {snr} dB SNR"),
    };
    println!(
        "# {} {} | {condition} | language {} | {} threads | load {load_s:.2} s | peak memory {}",
        args.engine,
        args.model
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("?"),
        if args.auto { "detected" } else { "given" },
        args.threads,
        peak_memory_mib().map_or("n/a".to_owned(), |m| format!("{m:.0} MiB")),
    );
    println!("lang\tclips\terror%\t×realtime\tslowest_s\trunaway\twrong_lang");
    let mut total = Tally::default();
    for (language, t) in &tallies {
        println!(
            "{language}\t{}\t{:.1}\t{:.1}\t{:.2}\t{}\t{}",
            t.clips,
            100.0 * t.errors as f64 / t.units.max(1) as f64,
            t.audio_s / t.compute_s,
            t.slowest_s,
            t.runaway,
            if args.auto {
                t.wrong_language.to_string()
            } else {
                "-".into()
            },
        );
        total.audio_s += t.audio_s;
        total.compute_s += t.compute_s;
        total.clips += t.clips;
    }
    println!(
        "all\t{}\t\t{:.1}\t\t\t | {silence_report}",
        total.clips,
        total.audio_s / total.compute_s
    );
}
