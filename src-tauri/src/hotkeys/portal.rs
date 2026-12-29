//! Linux under Wayland: the two keys from the desktop itself.
//!
//! There no app hears a key pressed while another is in front, and a grab on XWayland's display is
//! only heard while the app in front runs there too. What a desktop may have instead is a service
//! for it, the `GlobalShortcuts` portal (KDE Plasma 6, GNOME 48). The app names what its two keys
//! do and suggests a combination for each. The desktop asks the user, once, and remembers the
//! answer. From then on it tells the app when one of the two was pressed, and nothing else.
//!
//! So the desktop has the last word: the user may refuse, or choose other keys there, then or
//! later. And its question must not come in front of an audience, so it is asked when the switch
//! goes on, and at launch while it is on, never as a session starts. The desktop therefore keeps
//! the keys from other apps for as long as the switch is on and the app open; outside a session
//! the app leaves a press alone.
//!
//! `zbus` is what Tauri's own Linux plugins speak D-Bus with. The portal has a crate of its own,
//! `ashpd`, but it brings a second `zbus`, for four calls.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::time::Duration;

use futures_util::StreamExt;
use serde::Serialize;
use tokio::time::{sleep, timeout};
use zbus::zvariant::{DynamicType, ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, Proxy};

use super::{DesktopKeys, GlobalShortcut, PerKey};

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const REGISTRY: &str = "org.freedesktop.host.portal.Registry";
const SHORTCUTS: &str = "org.freedesktop.portal.GlobalShortcuts";
const REQUEST: &str = "org.freedesktop.portal.Request";
const SESSION: &str = "org.freedesktop.portal.Session";

/// How long the portal has for everything it answers by itself. D-Bus may have to start it first.
const PATIENCE: Duration = Duration::from_secs(10);
/// An answer that takes longer than this is the user's: the desktop is showing its question.
const ASKING: Duration = Duration::from_millis(500);
/// Before the keys are asked for again after the desktop has let go of them, as it does when its
/// portal is restarted by an update.
const AGAIN: Duration = Duration::from_secs(3);

/// The portal's own list: an ID and what is known about it.
type Shortcuts = Vec<(String, HashMap<String, OwnedValue>)>;

/// How the app introduces itself: the desktop asks about the keys, remembers them and lists them
/// in its settings under this name and these descriptions.
pub struct Introduction {
    /// The name of the app's desktop file, without `.desktop`.
    pub app: String,
    /// What each key does, in the interface's language.
    pub names: PerKey,
}

/// Why the keys are no longer the app's.
#[derive(Debug, PartialEq, Eq)]
enum End {
    Refused,
    Missing,
    /// The desktop had given them and let go.
    Lost,
}

/// Whether to leave this desktop's portal alone. KDE Plasma 5 has one that answers yes, binds
/// nothing and opens System Settings.
pub fn is_hollow(get: impl Fn(&str) -> Option<OsString>) -> bool {
    get("KDE_SESSION_VERSION").as_deref() == Some(OsStr::new("5"))
}

/// Ask the desktop for the keys, and pass on what it says about them and each press. Ends once it
/// is clear that the desktop gives none; dropped, it hands them back.
pub async fn hold(
    app: &Introduction,
    say: impl Fn(DesktopKeys) + Sync,
    pressed: impl Fn(GlobalShortcut) + Sync,
) {
    loop {
        // One connection for each attempt: the desktop takes an app's name only as the first
        // thing a connection says, and the session bus itself may be what went away.
        let end = match timeout(PATIENCE, Connection::session()).await {
            Ok(Ok(connection)) => stay(&connection, app, &say, &pressed).await,
            Ok(Err(error)) => Err(error),
            Err(_) => Ok(End::Missing),
        };
        match end {
            Ok(End::Lost) => {
                tracing::warn!("the desktop let go of the system-wide keys; asking again");
                sleep(AGAIN).await;
            }
            Ok(End::Refused) => return say(DesktopKeys::Refused),
            Ok(End::Missing) => return say(DesktopKeys::missing()),
            Err(error) => {
                tracing::info!("this desktop has no system-wide keys to give: {error}");
                return say(DesktopKeys::missing());
            }
        }
    }
}

/// One attempt. An error means that the portal could not be asked.
async fn stay(
    connection: &Connection,
    app: &Introduction,
    say: &(impl Fn(DesktopKeys) + Sync),
    pressed: &(impl Fn(GlobalShortcut) + Sync),
) -> zbus::Result<End> {
    let Ok(opened) = timeout(PATIENCE, open(connection, app)).await else {
        return Ok(End::Missing);
    };
    let Some((portal, session)) = opened? else {
        return Ok(End::Missing);
    };

    // Listened to before the keys are asked for, so that nothing said in between is missed.
    let mut news = portal.receive_all_signals().await?;
    let mut owners = portal.receive_owner_changed().await?;
    let mut closed = Proxy::new(connection, PORTAL, session.clone(), SESSION)
        .await?
        .receive_signal("Closed")
        .await?;

    let mut asked = false;
    let answer = {
        let answer = bind(connection, &portal, &session, app);
        tokio::pin!(answer);
        tokio::select! {
            answer = &mut answer => answer?,
            () = sleep(ASKING) => {
                asked = true;
                say(DesktopKeys::Asking);
                tokio::select! {
                    answer = &mut answer => answer?,
                    _ = owners.next() => return Ok(End::Lost),
                }
            }
        }
    };
    match answer {
        Ok(keys) if keys.is_empty() => return Ok(End::Missing),
        Ok(keys) => say(DesktopKeys::Granted { keys }),
        // No one answers a question this fast: the desktop could not even put it.
        Err(FAILED) if !asked => return Ok(End::Missing),
        Err(_) => return Ok(End::Refused),
    }

    loop {
        let signal = tokio::select! {
            // In order: what was said before the end is still heard.
            biased;
            Some(signal) = news.next() => signal,
            _ = closed.next() => return Ok(End::Lost),
            _ = owners.next() => return Ok(End::Lost),
        };
        match News::of(&signal, &session) {
            Some(News::Pressed(key)) => pressed(key),
            Some(News::Changed(keys)) => say(DesktopKeys::Granted { keys }),
            None => {}
        }
    }
}

/// What the portal says once the app has the keys.
enum News {
    Pressed(GlobalShortcut),
    /// Other keys were chosen in the desktop's settings.
    Changed(PerKey),
}

impl News {
    /// What a signal says about this session's keys, if anything.
    fn of(signal: &zbus::Message, session: &OwnedObjectPath) -> Option<Self> {
        let body = signal.body();
        let (of, news) = match signal.header().member()?.as_str() {
            "Activated" => {
                let (of, id, ..): (OwnedObjectPath, &str, u64, HashMap<&str, Value<'_>>) =
                    body.deserialize().ok()?;
                (of, Self::Pressed(GlobalShortcut::called(id)?))
            }
            "ShortcutsChanged" => {
                let (of, now): (OwnedObjectPath, Shortcuts) = body.deserialize().ok()?;
                (of, Self::Changed(ours(&now)))
            }
            _ => return None,
        };
        (of == *session).then_some(news)
    }
}

/// Introduce the app and open a session with the portal. `None` if the desktop will not.
async fn open(
    connection: &Connection,
    app: &Introduction,
) -> zbus::Result<Option<(Proxy<'static>, OwnedObjectPath)>> {
    // Refused where no desktop file has that name, as with an AppImage. Then there is no session
    // either, unless the desktop started the app from a menu entry of its own or is an older one.
    let registry = Proxy::new(connection, PORTAL, PORTAL_PATH, REGISTRY).await?;
    if let Err(error) = registry
        .call_method("Register", &(&app.app, HashMap::<&str, Value<'_>>::new()))
        .await
    {
        tracing::info!("the desktop does not know this app by name: {error}");
    }

    let portal: Proxy<'static> = Proxy::new(connection, PORTAL, PORTAL_PATH, SHORTCUTS).await?;
    let options = HashMap::from([
        ("handle_token", Value::from("CreateSession")),
        // An older KDE keeps the keys of an app without a name under this one.
        ("session_handle_token", Value::from("live_translation")),
    ]);
    let (code, mut results) = ask(connection, &portal, "CreateSession", &(options,)).await?;
    if code != 0 {
        return Ok(None);
    }
    // A string, though every other method takes it as an object path.
    let handle = results
        .remove("session_handle")
        .and_then(|handle| String::try_from(handle).ok())
        .ok_or(zbus::Error::InvalidReply)?;
    Ok(Some((portal, ObjectPath::try_from(handle)?.into())))
}

/// The portal's answer when something other than the user ended the request.
const FAILED: u32 = 2;

/// Ask for the keys: which the desktop has for each, or its answer when that is no.
async fn bind(
    connection: &Connection,
    portal: &Proxy<'_>,
    session: &OwnedObjectPath,
    app: &Introduction,
) -> zbus::Result<Result<PerKey, u32>> {
    let wanted: Vec<_> = GlobalShortcut::ALL
        .into_iter()
        .map(|key| {
            let name = app.names.get(&key).map_or(key.id(), String::as_str);
            let about = HashMap::from([
                ("description", Value::from(name)),
                ("preferred_trigger", Value::from(key.suggestion())),
            ]);
            (key.id(), about)
        })
        .collect();
    let options = HashMap::from([("handle_token", Value::from("BindShortcuts"))]);
    let (code, mut results) = ask(
        connection,
        portal,
        "BindShortcuts",
        &(session, wanted, "", options),
    )
    .await?;
    if code != 0 {
        return Ok(Err(code));
    }
    let bound = results
        .remove("shortcuts")
        .and_then(|bound| Shortcuts::try_from(bound).ok())
        .unwrap_or_default();
    Ok(Ok(ours(&bound)))
}

/// Call one of the portal's methods and wait for its answer. The call itself only returns where
/// the answer will be announced, and it can be announced before that: so the app listens at the
/// place it will be, which `handle_token`, the method's name, settles.
async fn ask(
    connection: &Connection,
    portal: &Proxy<'_>,
    method: &'static str,
    body: &(impl Serialize + DynamicType),
) -> zbus::Result<(u32, HashMap<String, OwnedValue>)> {
    let me = connection
        .unique_name()
        .map_or("peer".into(), |name| name[1..].replace('.', "_"));
    let mut answers = Proxy::new(
        connection,
        PORTAL,
        format!("{PORTAL_PATH}/request/{me}/{method}"),
        REQUEST,
    )
    .await?
    .receive_signal("Response")
    .await?;
    portal.call_method(method, body).await?;
    let answer = answers.next().await.ok_or(zbus::Error::InvalidReply)?;
    answer.body().deserialize()
}

/// The keys the portal lists for the app's shortcuts.
fn ours(shortcuts: &Shortcuts) -> PerKey {
    shortcuts
        .iter()
        .filter_map(|(id, about)| {
            let keys = about
                .get("trigger_description")
                .and_then(|keys| keys.downcast_ref::<&str>().ok())
                .unwrap_or_default();
            Some((GlobalShortcut::called(id)?, keys.to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixStream;
    use std::sync::Mutex;

    use zbus::connection::Builder;
    use zbus::message::Type;
    use zbus::{Guid, Message, MessageStream};

    use GlobalShortcut::{ToggleOverlay, TogglePause};

    use super::*;
    use crate::sync::lock;

    const OURS: &str = "/org/freedesktop/portal/desktop/session/peer/live_translation";
    const NOT_OURS: &str = "/org/freedesktop/portal/desktop/session/peer/other";

    /// What the desktop does, played over a socket of its own.
    #[derive(Clone, Default)]
    struct Desktop {
        /// It knows no app by this one's name.
        nameless: bool,
        /// It has no such portal.
        without: bool,
        /// How the user, or the desktop alone, answers, and after how long.
        answer: u32,
        after: Duration,
        /// The keys it then has for each.
        keys: Vec<(&'static str, &'static str)>,
        /// What it says after that.
        news: Vec<Then>,
    }

    #[derive(Clone)]
    enum Then {
        Pressed(&'static str, &'static str),
        Changed(Vec<(&'static str, &'static str)>),
        Closed,
    }

    type Listed = Vec<(&'static str, HashMap<&'static str, Value<'static>>)>;

    fn listed(keys: &[(&'static str, &'static str)]) -> Listed {
        keys.iter()
            .map(|(id, keys)| {
                (
                    *id,
                    HashMap::from([("trigger_description", Value::from(*keys))]),
                )
            })
            .collect()
    }

    impl Desktop {
        async fn play(self, desktop: Connection, asked: &Mutex<Vec<String>>) -> zbus::Result<()> {
            let mut calls = MessageStream::from(&desktop);
            while let Some(call) = calls.next().await {
                let call = call?;
                let header = call.header();
                if header.message_type() != Type::MethodCall {
                    continue;
                }
                let method = header.member().map_or("", |name| name.as_str());
                match method {
                    "Register" if !self.nameless => {
                        let (app, _): (String, HashMap<String, OwnedValue>) =
                            call.body().deserialize()?;
                        lock(asked).push(app);
                        desktop.reply(&header, &()).await?;
                    }
                    "CreateSession" if !self.without => {
                        let results = HashMap::from([("session_handle", Value::from(OURS))]);
                        answer(&desktop, &call, 0, results).await?;
                    }
                    "BindShortcuts" => {
                        let (session, wanted, ..): (
                            OwnedObjectPath,
                            Shortcuts,
                            String,
                            HashMap<String, OwnedValue>,
                        ) = call.body().deserialize()?;
                        assert_eq!(session.as_str(), OURS);
                        lock(asked).extend(wanted.iter().map(|(id, about)| {
                            let said = |what| about[what].downcast_ref::<String>().unwrap();
                            format!(
                                "{id}: {}, {}",
                                said("description"),
                                said("preferred_trigger")
                            )
                        }));
                        sleep(self.after).await;
                        let results =
                            HashMap::from([("shortcuts", Value::from(listed(&self.keys)))]);
                        answer(&desktop, &call, self.answer, results).await?;
                        for news in &self.news {
                            news.tell(&desktop).await?;
                        }
                    }
                    // The bus itself is asked who the portal is, and there is none here.
                    _ => {
                        desktop
                            .reply_error(&header, "org.freedesktop.DBus.Error.UnknownMethod", &"no")
                            .await?;
                    }
                }
            }
            Ok(())
        }
    }

    /// Reply to a call, and then send its answer.
    async fn answer(
        desktop: &Connection,
        call: &Message,
        code: u32,
        results: HashMap<&str, Value<'_>>,
    ) -> zbus::Result<()> {
        let header = call.header();
        let method = header.member().map_or("", |name| name.as_str());
        let place = format!("{PORTAL_PATH}/request/peer/{method}");
        desktop
            .reply(&header, &ObjectPath::try_from(place.as_str())?)
            .await?;
        desktop
            .emit_signal(None::<()>, place, REQUEST, "Response", &(code, results))
            .await
    }

    impl Then {
        async fn tell(&self, desktop: &Connection) -> zbus::Result<()> {
            let none = HashMap::<&str, Value<'_>>::new();
            let ours = ObjectPath::try_from(OURS)?;
            let (path, interface) = (PORTAL_PATH, SHORTCUTS);
            match self {
                Self::Pressed(session, id) => {
                    let body = (ObjectPath::try_from(*session)?, id, 0_u64, none);
                    desktop
                        .emit_signal(None::<()>, path, interface, "Activated", &body)
                        .await
                }
                Self::Changed(keys) => {
                    let body = (ours, listed(keys));
                    desktop
                        .emit_signal(None::<()>, path, interface, "ShortcutsChanged", &body)
                        .await
                }
                Self::Closed => {
                    let body = (none,);
                    desktop
                        .emit_signal(None::<()>, ours, SESSION, "Closed", &body)
                        .await
                }
            }
        }
    }

    /// What the app makes of it: the end, what it said on the way, the keys it heard, and what
    /// the desktop was asked.
    struct Heard {
        end: zbus::Result<End>,
        said: Vec<DesktopKeys>,
        pressed: Vec<GlobalShortcut>,
        asked: Vec<String>,
    }

    async fn ask_for_keys(desktop: Desktop) -> Heard {
        let (one, other) = UnixStream::pair().unwrap();
        let (app, portal) = tokio::try_join!(
            Builder::async_io_unix_stream(one).p2p().build(),
            Builder::async_io_unix_stream(other)
                .server(Guid::generate())
                .unwrap()
                .p2p()
                .build(),
        )
        .unwrap();
        let introduction = Introduction {
            app: "Live Translation".into(),
            names: PerKey::from([
                (TogglePause, "Pause".into()),
                (ToggleOverlay, "Hide".into()),
            ]),
        };
        let (said, pressed, asked) = <(Mutex<Vec<_>>, Mutex<Vec<_>>, Mutex<Vec<_>>)>::default();
        let say = |keys| lock(&said).push(keys);
        let press = |key| lock(&pressed).push(key);
        let end = tokio::select! {
            end = stay(&app, &introduction, &say, &press) => end,
            played = desktop.play(portal, &asked) => panic!("the desktop stopped: {played:?}"),
            () = sleep(PATIENCE) => panic!("no end"),
        };
        Heard {
            end,
            said: said.into_inner().unwrap(),
            pressed: pressed.into_inner().unwrap(),
            asked: asked.into_inner().unwrap(),
        }
    }

    const KEYS: [(&str, &str); 2] = [("toggle-pause", "Ctrl+Alt+Shift+P"), ("toggle-overlay", "")];

    fn granted(pause: &str, overlay: &str) -> DesktopKeys {
        DesktopKeys::Granted {
            keys: PerKey::from([(TogglePause, pause.into()), (ToggleOverlay, overlay.into())]),
        }
    }

    #[tokio::test]
    async fn the_desktop_gives_the_keys_and_says_when_one_is_pressed() {
        let heard = ask_for_keys(Desktop {
            keys: KEYS.into(),
            news: vec![
                Then::Pressed(NOT_OURS, "toggle-pause"),
                Then::Pressed(OURS, "something-else"),
                Then::Pressed(OURS, "toggle-overlay"),
                Then::Changed(vec![("toggle-pause", "F9"), ("toggle-overlay", "F10")]),
                Then::Pressed(OURS, "toggle-pause"),
                Then::Closed,
            ],
            ..Desktop::default()
        })
        .await;
        assert_eq!(
            heard.asked,
            [
                "Live Translation",
                "toggle-pause: Pause, CTRL+ALT+SHIFT+p",
                "toggle-overlay: Hide, CTRL+ALT+SHIFT+o",
            ]
        );
        assert_eq!(
            heard.said,
            [granted("Ctrl+Alt+Shift+P", ""), granted("F9", "F10")]
        );
        assert_eq!(heard.pressed, [ToggleOverlay, TogglePause]);
        assert_eq!(heard.end.unwrap(), End::Lost);
    }

    /// The question is on screen once the answer takes longer than a program would.
    #[tokio::test]
    async fn the_user_is_asked_and_says_no() {
        let heard = ask_for_keys(Desktop {
            nameless: true,
            // GNOME's answer to Escape, where KDE says 1.
            answer: 2,
            after: ASKING + Duration::from_millis(200),
            ..Desktop::default()
        })
        .await;
        assert_eq!(heard.said, [DesktopKeys::Asking]);
        assert_eq!(heard.end.unwrap(), End::Refused);
    }

    #[tokio::test]
    async fn a_no_that_comes_at_once_is_only_the_users_if_the_desktop_says_so() {
        let at_once = |answer| Desktop {
            answer,
            ..Desktop::default()
        };
        assert_eq!(ask_for_keys(at_once(1)).await.end.unwrap(), End::Refused);
        assert_eq!(ask_for_keys(at_once(2)).await.end.unwrap(), End::Missing);
    }

    #[tokio::test]
    async fn a_desktop_without_the_portal_or_that_binds_nothing_has_no_keys() {
        let without = Desktop {
            without: true,
            ..Desktop::default()
        };
        assert!(ask_for_keys(without).await.end.is_err());
        let heard = ask_for_keys(Desktop::default()).await;
        assert_eq!(heard.end.unwrap(), End::Missing);
        assert!(heard.said.is_empty());
    }

    #[test]
    fn plasma_5_is_not_asked() {
        let version = |set: Option<&'static str>| move |_: &str| set.map(OsString::from);
        assert!(is_hollow(version(Some("5"))));
        assert!(!is_hollow(version(Some("6"))));
        assert!(!is_hollow(version(None)));
    }
}
