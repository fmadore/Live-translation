//! Applications on Linux: whose the sound server's streams are, read from `/proc`.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::{Application, ApplicationList, ProcessIdentity};
use crate::audio::players::{self, Player};
use crate::sync::lock;

/// The selected application, checked by its start time so that a recycled PID never stands in for
/// it.
pub struct ProcessGuard {
    identity: ProcessIdentity,
}

impl ProcessGuard {
    pub fn selected(identity: &ProcessIdentity) -> anyhow::Result<Self> {
        let guard = Self {
            identity: identity.clone(),
        };
        anyhow::ensure!(
            guard.running(),
            crate::audio::CaptureLost::ApplicationClosed
        );
        Ok(guard)
    }

    /// Still the same process: alive, and started when it was when selected.
    pub fn running(&self) -> bool {
        is_running(&self.identity)
    }
}

fn is_running(process: &ProcessIdentity) -> bool {
    Stat::of(process.pid).is_some_and(|stat| stat.started == process.created_at)
}

/// The applications that play something, or have since the app started and still run, by name.
/// One that has paused stays in the list, though its stream may be gone.
pub fn list() -> anyhow::Result<ApplicationList> {
    static HEARD: Mutex<Vec<Application>> = Mutex::new(Vec::new());
    let Some(players) = players::playing()? else {
        return Ok(ApplicationList {
            supported: false,
            applications: Vec::new(),
        });
    };
    let mut heard = lock(&HEARD);
    heard.retain(|app| is_running(&app.process));
    for player in players {
        let Some(pid) = application_of(&player) else {
            tracing::info!(?player, "a stream's application was not found");
            continue;
        };
        if !heard.iter().any(|app| app.process.pid == pid)
            && let (Some(Stat { started, .. }), Some(runs)) = (Stat::of(pid), program(pid))
        {
            heard.push(Application {
                process: ProcessIdentity {
                    pid,
                    created_at: started,
                },
                name: label(player.name.as_deref(), &runs),
            });
        }
    }
    heard.sort_by_key(|app| app.name.to_lowercase());
    Ok(ApplicationList {
        supported: true,
        applications: heard.clone(),
    })
}

/// The application a stream belongs to, by its process: the one that plays, or the topmost of
/// those above it that run the same program. A browser plays from a helper it has started, and a
/// chat app often from two. `None` when that cannot be told, and then it is nobody's.
pub(in crate::audio) fn application_of(player: &Player) -> Option<u32> {
    Some(topmost(process_of(player)?, parent, program))
}

fn topmost(
    mut pid: u32,
    parent: impl Fn(u32) -> Option<u32>,
    program: impl Fn(u32) -> Option<String>,
) -> u32 {
    let runs = program(pid);
    while let Some(above) = parent(pid)
        && let (Some(one), Some(other)) = (&runs, program(above))
        && same_program(one, &other)
    {
        pid = above;
    }
    pid
}

/// The process that plays, by its number here. In a namespace of its own, which every Flatpak
/// has, a process knows itself by another number, and by that one something else may run here.
fn process_of(player: &Player) -> Option<u32> {
    let user = status(std::process::id(), "Uid:")?;
    let plays = |pid| {
        status(pid, "NSpid:").is_some_and(|numbers| numbers.last() == Some(&player.pid))
            && status(pid, "Uid:").as_ref() == Some(&user)
            && player.program.as_ref().is_none_or(|told| {
                program(pid).is_some_and(|runs| same_program(&runs, undeleted(told)))
            })
    };
    if plays(player.pid) {
        return Some(player.pid);
    }
    let mut found = processes().filter(|&pid| plays(pid));
    // Two that answer the description are two applications, and one of them is not meant.
    found.next().filter(|_| found.next().is_none())
}

fn processes() -> impl Iterator<Item = u32> {
    std::fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
}

fn about(pid: u32, file: &str) -> PathBuf {
    Path::new("/proc").join(pid.to_string()).join(file)
}

/// The numbers in one line of what the system says of a process. `Uid:` has its user's, and
/// `NSpid:` its own in every namespace it is in, the innermost last.
fn status(pid: u32, line: &str) -> Option<Vec<u32>> {
    let status = std::fs::read(about(pid, "status")).ok()?;
    let status = String::from_utf8_lossy(&status);
    let numbers = status.lines().find_map(|told| told.strip_prefix(line))?;
    let numbers = numbers.split_ascii_whitespace();
    numbers.map(|number| number.parse().ok()).collect()
}

/// The program a process runs, by the name of its file, or by that of the process where the
/// system does not tell the file.
fn program(pid: u32) -> Option<String> {
    if let Ok(file) = std::fs::read_link(about(pid, "exe")) {
        return Some(undeleted(file.file_name()?.to_str()?).to_owned());
    }
    let name = std::fs::read_to_string(about(pid, "comm")).ok()?;
    Some(name.trim_end().to_owned())
}

/// The name of a program's file without what the system adds to it once an update has replaced
/// the file.
fn undeleted(name: &str) -> &str {
    name.strip_suffix(" (deleted)").unwrap_or(name)
}

/// Whether two names are one program's. Of its file's name, a process has the first 15 bytes.
fn same_program(one: &str, other: &str) -> bool {
    one.bytes().take(15).eq(other.bytes().take(15))
}

fn parent(pid: u32) -> Option<u32> {
    Some(Stat::of(pid)?.parent)
}

/// What the system says of a process that has not ended.
#[derive(Debug, PartialEq, Eq)]
struct Stat {
    parent: u32,
    /// When it started, in ticks since the computer did.
    started: String,
}

impl Stat {
    fn of(pid: u32) -> Option<Self> {
        Self::parse(&String::from_utf8_lossy(
            &std::fs::read(about(pid, "stat")).ok()?,
        ))
    }

    fn parse(stat: &str) -> Option<Self> {
        // The second field is a name in parentheses, which can hold any character.
        let (_, fields) = stat.rsplit_once(')')?;
        let mut fields = fields.split_ascii_whitespace();
        // Ended, and only remembered until its parent asks how.
        if matches!(fields.next()?, "Z" | "X") {
            return None;
        }
        let parent = fields.next()?.parse().ok()?;
        let started = fields.nth(17)?.to_owned();
        Some(Self { parent, started })
    }
}

/// What the list calls an application. Many go by the name of what they are built with
/// ("Chromium", "WEBRTC VoiceEngine"), so the program's is added unless one contains the other.
fn label(name: Option<&str>, program: &str) -> String {
    let plain = |text: &str| -> String {
        let letters = text.chars().filter(|c| c.is_alphanumeric());
        letters.flat_map(char::to_lowercase).collect()
    };
    let name = name.unwrap_or(program);
    let (a, b) = (plain(name), plain(program));
    if a.contains(&b) || b.contains(&a) {
        name.to_owned()
    } else {
        format!("{name} · {program}")
    }
}

#[cfg(test)]
mod tests {
    use std::process::{Command, Stdio};

    use super::*;

    fn identity(pid: u32) -> ProcessIdentity {
        ProcessIdentity {
            pid,
            created_at: Stat::of(pid).unwrap().started,
        }
    }

    #[test]
    fn a_process_is_known_by_when_it_started_and_is_gone_once_it_has_ended() {
        let mut child = Command::new("cat").stdin(Stdio::piped()).spawn().unwrap();
        let selected = identity(child.id());
        let guard = ProcessGuard::selected(&selected).unwrap();
        assert_eq!(parent(child.id()), Some(std::process::id()));
        let recycled = ProcessIdentity {
            created_at: "1".into(),
            ..selected.clone()
        };
        let closed = |process| {
            let error = ProcessGuard::selected(process).err().unwrap();
            error.downcast_ref() == Some(&crate::audio::CaptureLost::ApplicationClosed)
        };
        assert!(closed(&recycled));

        // Ended, but not asked how yet: still in `/proc`, as a zombie.
        drop(child.stdin.take());
        while guard.running() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        child.wait().unwrap();
        assert!(closed(&selected));
    }

    #[test]
    fn a_name_with_spaces_and_parentheses_does_not_shift_what_follows() {
        let stat = "4242 (a) S 1 (x) S 77 1 2 0 -1 4194304 1 2 3 4 5 6 7 8 20 0 1 0 138677 9 9";
        let expected = Stat {
            parent: 77,
            started: "138677".into(),
        };
        assert_eq!(Stat::parse(stat), Some(expected));
        assert_eq!(Stat::parse(&stat.replace(") S 77", ") Z 77")), None);
        assert_eq!(Stat::parse("4242 (cut"), None);
    }

    #[test]
    fn a_player_is_found_by_its_number_and_program_and_never_guessed() {
        let mut child = Command::new("cat").stdin(Stdio::piped()).spawn().unwrap();
        // Not "cat" everywhere: it can be one of many tools in a single file.
        let name = program(child.id()).unwrap();
        let found = |pid, program: Option<&str>| process_of(&Player::of(pid, program));
        assert_eq!(found(child.id(), Some(&name)), Some(child.id()));
        assert_eq!(found(child.id(), None), Some(child.id()));
        // Its file was replaced before it opened the stream.
        let replaced = format!("{name} (deleted)");
        assert_eq!(found(child.id(), Some(&replaced)), Some(child.id()));
        // The number of a process in a sandbox, which here is another program's.
        assert_eq!(found(child.id(), Some("sandboxed")), None);
        assert_eq!(found(u32::MAX, Some(&name)), None);
        drop(child.stdin.take());
        child.wait().unwrap();
    }

    /// Whose file may not be asked for, unless the tests run as root.
    #[test]
    fn the_first_process_of_all_has_a_name() {
        assert!(program(1).is_some_and(|name| !name.is_empty()));
    }

    #[test]
    fn a_helper_leads_to_the_application_and_no_further() {
        // sh 1 -> browser 10 -> its helper 11 -> the helper's 12; sh 1 -> player 20
        let parent = |pid| match pid {
            12 => Some(11),
            11 => Some(10),
            10 | 20 => Some(1),
            _ => None,
        };
        let program = |pid| match pid {
            1 => Some("sh".into()),
            10 => Some("chromium-browser".into()),
            // As the system calls a process whose file it does not tell.
            11 | 12 => Some("chromium-browse".into()),
            20 => Some("player".into()),
            _ => None,
        };
        assert_eq!(topmost(12, parent, program), 10);
        assert_eq!(topmost(10, parent, program), 10);
        assert_eq!(topmost(20, parent, program), 20);
        // One whose program may not be read is taken as it is.
        assert_eq!(topmost(99, parent, program), 99);
    }

    #[test]
    fn an_application_is_called_what_tells_it_from_others() {
        for (name, program, called) in [
            ("Firefox", "firefox-bin", "Firefox"),
            ("Google Chrome", "chrome", "Google Chrome"),
            ("ZOOM VoiceEngine", "zoom", "ZOOM VoiceEngine"),
            ("Chromium", "slack", "Chromium · slack"),
            (
                "WEBRTC VoiceEngine",
                "Discord",
                "WEBRTC VoiceEngine · Discord",
            ),
        ] {
            assert_eq!(label(Some(name), program), called);
        }
        assert_eq!(label(None, "mpv"), "mpv");
    }
}
