# Live Translation on Linux

This page records what the Linux port does, why, how to build and try it, and what is still to
check on a real desktop. It follows the [macOS port](macos.md), whose per-feature layout it uses:
one public function behind `#[cfg(target_os = "linux")]`, beside the Windows and macOS ones.

## Status (31 December 2026)

**Published with each release.** `release.yml` calls `linux.yml` for every tag and
attaches its `.deb`, `.rpm` and AppImage (x64) to the GitHub release, and those copies can show
the optional new-version notice, as the Windows installer and the Mac disk image do
([Installing](#installing)). Before this work the Rust core already compiled, linted and passed its
tests on Linux in CI (the `ubuntu-24.04` lane), but every feature that touches the system was a
stub. Those stubs are now filled in, X11 first. System audio capture has been tested
against a PulseAudio server with virtual outputs, and the release build was bundled and started
under Xvfb: the window renders, and the microphone list leaves the outputs' monitors out.
On 7 December the `.deb` was installed and run through the [first run checklist](#first-run-checklist)
on an Ubuntu 24.04 GNOME desktop (X11) in a Hyper-V virtual machine: no graphics processor and
no sound card, so audio came from virtual devices and spoken text from `espeak-ng`. On 31 December
the `2.8.0` (`55664c7`) `.deb` and AppImage were run on the same VM under both GNOME X11 and GNOME 46
Wayland to cover the remaining desktop checklist items. What those runs found is under
[the run on 7 December](#run-on-7-december-2026) and [the run on 31 December](#run-on-31-december-2026).
*Tested* below means a check in a container or that virtual machine, not a meeting.

| Area | Linux implementation | State |
| --- | --- | --- |
| Microphone | cpal's PulseAudio host lists them (PipeWire through pipewire-pulse), `audio/pulse.rs` records them; ALSA when no server | tested on PulseAudio 16 and PipeWire 1.0 with virtual microphones; to test on hardware |
| System audio | the chosen output's `.monitor` source, recorded the same way (`audio/loopback/linux_impl.rs`) | tested on both with null sinks |
| Application capture | [each stream the application plays](#one-application), recorded by itself and mixed (`audio/players.rs`, `audio/applications/linux.rs`) | tested on PulseAudio 16 and PipeWire 1.0 and 1.6, and in the VM on PipeWire 1.0.5 with Firefox (Snap) and a Flatpak |
| Device changes | a worker lists devices every 2 s and compares (`audio/devices.rs`) | tested in the VM: a new output listed within seconds; an unplugged captured output ends the session with its sentence |
| Caption overlay | under X11 out of the window manager's hands while it shows captions, an ordinary always-on-top window in move mode (`overlay/linux_impl.rs`); click-through; created unfocusable and no focus while click-through (GTK `accept-focus`); WebKit's compositing off | tested on GNOME X11, GNOME 46 Wayland (through XWayland) and IceWM in the VM, and with [six window managers](#the-overlay-and-window-managers) and [five Wayland compositors](#under-a-wayland-compositor) on virtual screens |
| Transcript export | the XDG desktop portal's file chooser (rfd); atomic write | tested in the VM (single export and multi-session History export) |
| External links | `xdg-open` with launch overrides and AppImage mount paths scrubbed (`launch_env::leave_out`) | tested from the `.deb` and the AppImage |
| API keys | the Secret Service (GNOME Keyring or KWallet), keyring's zbus backend | tested in the VM with GNOME Keyring (save, persist across relaunch, remove) |
| Local Whisper | Vulkan helper beside the app, as on Windows, with the CPU as fallback | helper's Linux release build tested on Mesa's software renderer; a real graphics processor to test |
| Global shortcuts | under X11, Tauri's global-shortcut plugin; under Wayland, [the desktop's portal, or a command](#the-two-keys-under-wayland) (`hotkeys/`) | tested on GNOME X11 and GNOME 46 Wayland (custom shortcuts) in the VM, and on virtual screens with KDE Plasma's and GNOME's portals |
| Interface | wording for any desktop in EN/FR/DE (`i18n/linux.ts`); Ctrl shortcuts as on Windows | unit-tested |
| Packaging | `.deb`, `.rpm` and AppImage (`tauri.linux.conf.json`); `linux.yml` builds them | built in CI; `.deb` upgraded with `apt` and AppImage run via FUSE3 on Ubuntu 24.04 |

## Decisions

- **System audio from the output's monitor, through PulseAudio's protocol.** Every PulseAudio
  output (sink) has a monitor source carrying everything played to it, named `<output>.monitor`,
  and PipeWire's PulseAudio server (pipewire-pulse, the default on current Ubuntu, Fedora and
  Debian) gives the same. cpal 0.18's `pulseaudio` feature is a client written in Rust, so the
  app links no `libpulse`; with it, cpal's default host on Linux is PulseAudio when a server
  answers and ALSA otherwise. The output list is the server's outputs; capture records the chosen
  output's monitor. With none chosen it records the default's, and goes along when the default
  changes, as on Windows ([#386](https://github.com/fmadore/Live-translation/issues/386); macOS
  does not yet). A sound server that restarts is recovered from; an output that stays away
  for about six seconds ends the source with the error that names a disconnected output.
  Monitors are left out of the microphone list (`audio::hidden_input`).
- **A recording stays on the source it was opened on.** Unless told not to, both servers move it.
  One on the default input goes along when the default changes, and with no microphone the default
  input is the default output's monitor: up to 2.6.0, a headset plugged in during a call turned
  system audio into its microphone. A recording whose output was unplugged could be of the
  microphone too, until the app noticed, and a chosen microphone gave way to a new default one.
  cpal has no setting for this, so the app makes its recordings itself (`audio/pulse.rs`), with the
  client library cpal uses. What to follow is then the app's decision, on every system.
- **30 ms at a time, and room for more.** Left to its default, a PulseAudio record stream delivers
  the server's whole buffer at a time, about two seconds, so speech reached the provider late and in
  bursts. The app asks for 30 ms, and for as much room as the server has, because PulseAudio drops
  a piece that does not fit, without a word. cpal 0.18.2 makes room for one piece only. Up to 2.6.0
  that was 20 ms, and a sound card without timer scheduling, as every one in a virtual machine,
  hands over 25 at a time: nothing arrived. With 30 ms, a null sink still lost 28 to 88 % of what
  ordinary stereo players played; with the room, it loses nothing. A recording from a null sink can
  take a second or two to begin; that is to be measured on hardware.
- **One application is its streams, recorded one by one.** PulseAudio's protocol can record a single
  stream on its way to the output, as volume mixers do for their meters, and PipeWire's server
  does it too. So this takes no PipeWire client, and works with PulseAudio alone
  ([how](#one-application), [#392](https://github.com/fmadore/Live-translation/issues/392)).
- **Devices are polled, not watched.** cpal's PulseAudio host does not pass the server's
  subscription events on, so a worker lists the devices every two seconds and, when an id, a
  name or a default has changed, does what the Windows and macOS watchers do: it bumps the
  presence counter and tells the interface.
- **One connection to the sound server, and one for each recording.** Every device list and every
  check that a captured device is still there goes through `audio/host.rs`, which keeps one
  connection and makes another when the server has gone and come back, or started after the app.
  A recording has its own, and closes it when it ends; so has the capture of one application, for all
  its streams, and the list of applications, while it is made. Up to 2.6.0
  each list and check opened its own and left it open: a PulseAudio or PipeWire server accepts
  64 from all programs together, so system audio stopped by itself after about three minutes, a
  microphone later, and then no program could play or record. The client library closes a
  connection only when it hears from the server again, which an idle one never does; an
  unoptimised build is slow enough to escape that, so only the packages had the fault. Clippy
  now refuses a connection made anywhere else, and the Linux build counts them in the app it
  has just built. One thread asks every question, and a caller waits 2.5 seconds for an answer,
  so a server that hangs holds up neither the interface nor a stop.
- **Dialogs through the desktop portal.** rfd's default Linux backend asks the XDG desktop
  portal over D-Bus, which works from any thread and leaves GTK's main loop, which Tauri runs,
  alone. GNOME, KDE Plasma and most other desktops ship a portal; a bare window manager may
  need `xdg-desktop-portal-gtk`.
- **X11 first, on a Wayland desktop too.** The overlay relies on staying in front and in its place,
  letting clicks through and not taking the keyboard, and X11 allows all four. Wayland lets clicks
  through, but gives an application no say in the rest: GNOME ignores always-on-top, and KDE's compositor
  puts a focused full-screen slide in front of the captions. So where the desktop is a Wayland one, the app
  asks GTK for X11 first, which is XWayland there, and speaks Wayland only without it
  (`launch_env.rs`, [#314](https://github.com/fmadore/Live-translation/issues/314)). That is
  `GDK_BACKEND=x11,wayland`, set as the app starts itself again for WebKit (below), and taken out again for
  the browser that opens a link. One the user has set stands: `GDK_BACKEND=wayland` gives Wayland windows.
  Up to 2.7.0 it took `GDK_BACKEND=x11` to get XWayland.
  [Each compositor was measured](#under-a-wayland-compositor) both ways.
- **No layer surface.** KDE and the wlroots compositors offer one (`zwlr_layer_shell_v1`), in front of
  everything without XWayland. It would take a C library, cannot be dragged or resized in move mode, and
  GNOME has none, so XWayland would still be needed there. It would only gain the clicks under an
  XWayland before 24.1.
- **Under Wayland, the desktop holds the two global keys.** An app hears no key there while another is in
  front, and through XWayland only while that one runs under X11 too. KDE Plasma 6 and GNOME 48 have a
  portal for it, `GlobalShortcuts`: the app suggests its combinations, the desktop asks the user, once, and
  from then on says when one of the two is pressed. Its question must not come up in front of the slides, so
  it is asked when the switch goes on, and, already answered, at launch. The desktop therefore keeps the keys
  from other programs between sessions too, unlike the other systems. A no turns the switch off, or it
  would ask again at each launch. `zbus` is the version Tauri's plugins use; the portal's own crate,
  `ashpd`, would bring a second one.
- **Where the desktop has none to give, it runs the app for a key.** Every desktop can run a command for a
  key of the user's, so `live-translation --toggle-pause` and `--toggle-overlay` press that key of the app
  that is open, and Settings shows both with the path to the program. That is for GNOME before 48, KDE Plasma
  5, Sway and most others, and for the AppImage: from 1.21 on, the portal refuses an app that has no menu
  entry. KDE Plasma 5 is not asked at all, since its portal says yes, binds nothing and opens System
  Settings. The app also grabs the keys through XWayland there, for the programs that run under it.
- **A window is as large as its page.** Told to scale by 150 %, KDE leaves the windows of X11 programs as
  they are and makes their text half as large again. WebKitGTK follows that and draws the whole page
  larger; the window stayed at 1200×820 pixels, too small for it. `textscale::page_scale` is how large a
  page is drawn, and the operator window and the overlay's strip are sized by it, on an X11 desktop too.
  GNOME's *Large Text* arrives the same way.
- **The overlay is created unfocusable.** `tauri.linux.conf.json` gives it `focusable: false`
  (GTK's `accept-focus`). With `focus: false` alone, tao turned `accept-focus` back on at the
  window's first draw, after the setup had turned it off, so the idle overlay stayed focusable,
  and the AppImage catalog's test (IceWM 2.9 under Xvfb, Ubuntu 22.04) found it, not the
  operator window, active at launch. Move mode makes it focusable while it is dragged, as before.
  A platform configuration replaces the whole window list, so that file repeats both windows;
  `src/lib/windowConfig.test.ts` keeps them the same as `tauri.conf.json`.
- **The window manager does not have the overlay while it shows captions.** Several put a focused
  full-screen window, which slides are, in front of every window that is only always on top, so
  the captions vanished behind the presentation, on KDE Plasma among others. Under X11 the overlay
  is therefore an *override-redirect* window, as menus are: in front of full-screen windows,
  panels and notifications, on every workspace, and in no list of windows. In move mode it is an
  ordinary window again, for the window manager to drag and resize. Each change takes it off the
  screen for a few milliseconds. Should it not come back, the app tries once more, then leaves it
  always on top as before and says so in its log. `tauri.linux.conf.json` creates it hidden
  (`visible: false`), and the setup shows it last: MATE's window manager, once it had had the
  window at launch, sometimes no longer drew it.
- **Click-through is asked of GTK, not of tao.** tao's `set_ignore_cursor_events` marks the
  window's surface without telling GTK. Under Wayland GTK draws the frame of tao's windows, even of one
  without a title bar, and each time it lays such a window out it says anew which part of the surface
  takes clicks: all of it. It does so before the overlay is first shown, so up to 2.7.0 the captions
  took the clicks meant for the slides, until **Lock into place**. With GTK's Adwaita theme, which
  the AppImage always has, they took them again as soon as the focus moved; with any theme, once hidden
  and shown again, since a hidden window loses its surface. GTK keeps what it is asked of its own
  window, so `set_click_through` (`overlay/linux_impl.rs`) asks it there, and again each time the
  overlay is shown. Under X11 GTK draws no frame, and clicks always went through.
- **The overlay's transparency needs a compositor.** GNOME and KDE Plasma always composite; a
  bare X11 window manager without one (or Xvfb) draws the overlay's background black.
- **The tray needs AppIndicator.** Tauri's tray on Linux loads `libayatana-appindicator3` at
  run time, and the app stops at launch without it, so the `.deb` (Tauri adds it there) and the
  `.rpm` depend on it; the `.rpm` asks for the library itself, since Fedora and openSUSE name its
  package differently. GNOME shows the icon only with the
  AppIndicator extension (Ubuntu ships it); the window and the overlay work without it.
- **The packages name every library the programs load.** Tauri's bundler asks for GTK, WebKit and
  the tray's. OpenSSL 3, which the app's TLS uses, and ALSA came along with other packages up to
  2.7.0. Ubuntu 26.10 builds those with OpenSSL 4, so the `.deb` installed there and the app did not
  start. `tauri.linux.conf.json` lists them now, by Debian's names for the `.deb` and by their own for
  the `.rpm`, and the Linux build refuses a package that leaves one out
  (`scripts/check-linux-libraries.mjs`).
- **Whisper on the graphics processor through the Windows helper.** The Vulkan helper
  (`whisper-vulkan`) builds on Linux with the distribution's Vulkan headers and `glslc` (Ubuntu
  23.04 and later package it; the test build, on 22.04, takes LunarG's Linux SDK through the
  same `vulkan-sdk` action as Windows), and the
  packages install it beside the app, in `/usr/bin`, where `helper::helper_path` already looks on
  every system but macOS. The packages only recommend the Vulkan loader (`libvulkan1`,
  `vulkan-loader`): without it the helper cannot start and Whisper runs on the processor, as on
  a Windows PC without one. The device rules are the same; Mesa's names (`AMD Radeon RX 6600
  (RADV NAVI23)`) rank as Windows' do, and its software renderer, llvmpipe, is never chosen.
  The helper ends when its input closes, so with the app. Linux has no job object for one stuck
  in a hung driver call, so the helper also asks for `PR_SET_PDEATHSIG`. That signal fires when
  the thread that started the helper ends, not the app, so every helper is started by one thread
  that lives as long as the app (`linux_spawner` in `whisper/helper.rs`).
- **WebKit's accelerated compositing is off.** With it on, the overlay drew its captions in
  colour but with an alpha of zero on every pixel, so the transparent window showed nothing
  during a session; move mode, drawn without a composited layer, was visible. Seen with
  WebKitGTK 2.52 on GNOME X11 without a graphics processor; whether a real one avoids it is
  not known. WebKit reads `WEBKIT_DISABLE_COMPOSITING_MODE` as the process starts, so setting
  it from `run` came too late: unless the user has set it, the app starts itself again once
  with `WEBKIT_DISABLE_COMPOSITING_MODE=1` (`launch_env.rs`: `exec`, same process id and arguments),
  before any window exists. `xdg-open` and `systemd-inhibit` are started without it; when running
  from an AppImage, `launch_env::leave_out` also strips `APPDIR`, `APPIMAGE` and every mount path
  that `AppRun` prepended to `LD_LIBRARY_PATH`, `GTK_PATH`, `GIO_MODULE_DIR`, `XDG_DATA_DIRS` and
  the other GTK/GStreamer path variables, so host browsers and tools do not load the AppImage's
  libraries. A second launch that only forwards `--toggle-pause` or `--toggle-overlay` opens no
  window and skips the `exec` restart. The operator window has nothing that needs the GPU.
- **The operator window fits the display at launch.** It opens at 1200×820 with a 980×660
  minimum. On a work area smaller than that (Ubuntu's dock leaves 958 px of a 1024×768 screen,
  a 1366×768 laptop about 740 px of height), the title bar and controls were off screen and
  the window manager could not bring them back while the minimum was larger. `window_fit`
  shrinks it, and its minimum when need be, to the work area and centres it there; a window
  that fits is left where the system put it. At launch on Linux the window has not been laid
  out, so the size comes from `tauri.conf.json` and room is kept for a title bar not yet
  drawn; one line in the log gives the sizes it found. On every system, as a small Windows laptop has the
  same problem.

## Installing

Each [GitHub release](https://github.com/fmadore/Live-translation/releases/latest) from 1.18.2
has three Linux packages for x64 computers (1.18.1 has none: it was tagged before the release
workflow built them). Between releases, the
[Linux test build](https://github.com/fmadore/Live-translation/actions/workflows/linux.yml) has
the packages of each commit on `main` (a workflow artifact, downloaded while signed in to
GitHub).

- **`.deb`** for Debian, Ubuntu and their derivatives:
  `sudo apt install ./Live.Translation_<version>_amd64.deb`, which also installs AppIndicator
  for the tray.
- **`.rpm`** for Fedora: `sudo dnf install ./Live.Translation_<version>_x86_64.rpm`. For openSUSE,
  `sudo zypper install --allow-unsigned-rpm` with the same file, from 2.7.0: up to
  2.6.0 it asked for a library by Fedora's name, so take the AppImage.
- **AppImage** for any distribution with glibc 2.35 or later (Ubuntu 22.04 and later): make it
  executable (`chmod +x`) and run it.

No package manager updates them. From the second launch the app asks whether to check GitHub
once a day for a newer release, and if one is out says so on the start screen with a link to
its release page; nothing is downloaded or installed ([privacy](privacy.md)). A Flatpak is never
asked (the app finds `/.flatpak-info`), since the remote it came from would update it.

## Building

Install the Tauri prerequisites, as CI does on Ubuntu 24.04:

```sh
sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev libasound2-dev libsoup-3.0-dev \
  libjavascriptcoregtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev pkg-config cmake \
  clang libclang-dev libvulkan-dev glslc
npm ci
npm run tauri dev
```

`npx tauri build` merges `src-tauri/tauri.linux.conf.json` and writes `.deb`, `.rpm` and
AppImage bundles under `src-tauri/target/release/bundle/`. With the Whisper and Cohere helpers:

```sh
node scripts/build-whisper-vulkan.mjs x86_64-unknown-linux-gnu
node scripts/build-transcribe-helper.mjs x86_64-unknown-linux-gnu
npx tauri build --config src-tauri/tauri.vulkan.conf.json
```

The [Cohere helper](local-engines.md#cohere-transcribe) (`transcribe-helper`) needs nothing but
CMake and a C++ compiler, and the packages install it in `/usr/bin` beside the app.

The
[Linux test build workflow](https://github.com/fmadore/Live-translation/blob/main/.github/workflows/linux.yml)
builds them on Ubuntu 22.04, so the AppImage runs on that release's glibc and later ones, starts
the app under a virtual X server, counts its connections to the sound server while an output is
added and removed, and uploads the packages as a workflow artifact.

Eleven tests of the captures need a sound server, with `pactl` and `pacat`, and are ignored by
default. They bring their own virtual devices: a new default is followed, a chosen device is kept,
no microphone takes the place of system audio or of an application, nothing that plays is lost, one
application is heard without what plays beside it, and no connection stays open. CI runs them on
PulseAudio; on PipeWire 1.0.5 and 1.6.8 they have passed by hand.

```sh
cargo test --manifest-path src-tauri/Cargo.toml --all-features -- --ignored live_sound_server
```

## First run checklist

To try on a real desktop, ideally Ubuntu 24.04 (GNOME, PipeWire) under both X11 and Wayland, and
one KDE Plasma system:

1. Install the `.deb` (or run the AppImage) and launch it from the application menu. The tray
   icon appears (on GNOME, with the AppIndicator extension).
2. Microphone: the list shows the desktop's names for the inputs and no `Monitor of …` entry;
   Test audio moves the meter within a fraction of a second of speaking.
3. System audio: the output list matches the Sound settings; play a video and run Test audio,
   then a session. Change the default output while it runs: with no output chosen, the capture goes
   along within a few seconds; a chosen one is kept. Plug in a headset with a microphone, on a
   computer that has no other: the captions stay those of the computer's sound. Unplug a USB or
   Bluetooth output that was chosen: the session reports the output disconnected.
4. Plug a headset in while the window is open: the lists update within a few seconds.
5. Save a key, quit, relaunch: the key is still there (Secret Service), and Remove deletes it.
6. Overlay on X11: stays above a full-screen browser and a presentation, on KDE Plasma too, lets
   clicks through, does not take the keyboard; move mode drags and resizes it. Then the same under
   Wayland, at 100 % and at a fractional scale: at launch, after **Lock into place**, and hidden and
   shown again, over a program that speaks Wayland.
7. Export a transcript and save several from History: the portal's dialogs open, and the files
   are written.
8. *Get a key*, the support link and the Zoom guide open in the default browser, from the `.deb` and from
   the AppImage (whose environment can leak into the browser it starts).
9. Local Whisper: download Base and caption a minute of speech. The setup names the graphics
   processor the latest session used; switch it off and the same minute runs on the processor.
10. The global Pause and overlay keys: under X11; under Wayland on KDE Plasma 6 and GNOME 48 or later, where
    the desktop asks once and they then work over a full-screen program that speaks Wayland, with other keys
    chosen in the desktop's settings too; and elsewhere, or with the AppImage, through a key for each of the
    two commands Settings shows.
11. One application: with two programs playing, choose one of them under **System capture → One
    application** and run Test audio. The meter follows that one alone, falls when it is paused and rises
    when it plays again, in another tab too. Close it: the source ends and says why. With Firefox, a
    Flatpak and a Snap.

## Run on 7 December 2026

The `.deb` from `linux.yml` (1.18.1, `6b1b297`), installed with `apt` on Ubuntu 24.04 with
GNOME on X11, in a Hyper-V virtual machine at 1024×768: no graphics processor, no sound card.
Outputs were PulseAudio null sinks on PipeWire 1.0.5, the microphone a remapped null sink, and
the speech an `espeak-ng` recording played into them.

| Item | Result |
| --- | --- |
| 1. Install and launch | passed: `apt` resolved every dependency; launched from the app grid; tray icon in the top bar (Ubuntu's AppIndicator extension) |
| 2. Microphone | passed: the desktop's names, no monitor; Test audio shows sound at once |
| 3. System audio | passed: captures the chosen output's monitor; stays on it when the default changes; removing it ends the session with *The output being captioned was disconnected…* (below the transcript on a small screen) |
| 4. Plugging in | passed: a new output listed within seconds, without Refresh |
| 5. Keys | not run: the test account has no login keyring and no key was typed |
| 6. Overlay on X11 | passed after the compositing fix above: above a full-screen window, clicks pass through, never takes the keyboard; move mode drags and resizes from the window edge. Wayland not run |
| 7. Export | passed for one transcript: the portal's dialog, file written; saving from History not run |
| 8. Links | passed from the `.deb` once the system had a default browser; the AppImage not run |
| 9. Local Whisper | passed on the processor (Base, about 25 s behind on four virtual cores); a graphics processor not available |
| 10. Global keys | passed: Ctrl+Alt+Shift+P paused and Ctrl+Alt+Shift+O hid and showed the overlay from a full-screen terminal |

Both fixes under [Decisions](#decisions) were then checked with a build of this branch,
started with nothing set by hand: the overlay showed its captions during a
session, and the operator window opened at 958×688 beside the dock with its title bar and
controls on the screen.

Also seen on that first run: whisper.cpp wrote its progress to standard error, which a desktop
session sends to the user's journal, several lines a second while captioning. Both the in-process
Whisper/VAD path now calls `whisper_rs::install_logging_hooks()`, routing its messages through
`tracing` (silenced below `warn` by default; opt in with `RUST_LOG=whisper_rs=debug`).
`transcribe-helper` is silenced, and `whisper-vulkan` writes only warnings and errors, which the
app reads to say why the graphics processor failed.

## Run on 31 December 2026

The `2.8.0` `.deb` and AppImage from `linux.yml` (`55664c7`), tested on the same Ubuntu 24.04.5
Hyper-V virtual machine (GNOME 46.0, PipeWire 1.0.5, XWayland 23.2.6) under both X11 and Wayland:

| Item | Result |
| --- | --- |
| 1. Upgrade and AppImage | passed: `apt` upgraded `.deb` cleanly from `2.3.1` to `2.8.0` with `whisper-vulkan` and `transcribe-helper`; the AppImage ran directly on Ubuntu 24.04 via FUSE3 (`libfuse3.so.3`, no `libfuse2` needed), fit `958×688` beside the dock, and registered the tray icon |
| 5. Keys | passed: with an unlocked GNOME Keyring `login` collection (`org.freedesktop.secrets`), saving a Mistral key wrote `keyring:mistral-api-key@io.github.fmadore.live-translation`, persisted across quit and relaunch, and **Remove** → **Remove key** deleted it |
| 6. Overlay on GNOME 46 Wayland | passed: auto-restarted with `GDK_BACKEND=x11,wayland` and `WEBKIT_DISABLE_COMPOSITING_MODE=1`; over a focused native Wayland full-screen window (`GdkWaylandDisplay`), kernel mouse clicks via `/dev/uinput` passed through the overlay at launch, after **Move overlay → Lock into place**, and after hide/show, while keyboard focus stayed on the Wayland window. With GNOME *Large Text* (`text-scaling-factor = 1.5`), `window_fit` read `144` DPI (`page scale of 1.5`) and clamped cleanly to `958×648` |
| 7. History multi-export | passed: **Select all shown** → **Save selected to a folder…** opened the native `xdg-desktop-portal-gnome` folder chooser at `~/Documents` and wrote both `.md` transcripts atomically |
| 8. Links (`.deb` and AppImage) | passed with Firefox Snap; inspection of `/proc/<pid>/environ` showed the AppImage still leaked `APPDIR`, `APPIMAGE` and `GTK_PATH` (and would leak `LD_LIBRARY_PATH` and `GIO_MODULE_DIR` to a non-Snap browser). `launch_env::leave_out` now strips those AppImage paths before spawning `xdg-open` and `systemd-inhibit` |
| 10. Wayland global keys (GNOME 46) | passed: the portal reported no `GlobalShortcuts` interface and Settings fell back to the two CLI commands (`/usr/bin/live-translation --toggle-pause` and `--toggle-overlay`). Bound to real GNOME custom shortcuts (`Ctrl+Alt+Shift+P` and `Ctrl+Alt+Shift+O`) and triggered via `/dev/uinput` over the focused native Wayland full-screen window, Pause/Resume and Hide/Show overlay both worked without leaking `P` or `O` or moving focus; direct `.deb` CLI latency was `151 ms` (the AppImage's took `3–7 s` to mount FUSE; `--toggle-pause` / `--toggle-overlay` now also skip the `launch_env::complete` re-exec) |
| 11. One application (PipeWire 1.0.5) | passed with both Firefox Snap and a real Flatpak (`org.gnome.Platform//51`, inner `NSpid=2` resolved to its host PID): zero bleed while competing native `paplay` and Flatpak streams played loudly, second Firefox tab captured automatically, closing either application ended capture with *selected application has closed*, and PulseAudio client count stayed flat (`15`) |

## One application

[Capturing one application](application-capture.md) records the streams the application plays, before
they are mixed with the others:

- **Finding them.** The client library cpal uses can record one stream but not list them, and drops what
  the server says of a recording later, so `audio/players.rs` speaks the protocol itself, over a
  connection of its own. An application opens a stream when something plays, a browser one for each tab,
  and closes it afterwards. They are looked for whenever the server says that one has come or gone, and
  once a second. `audio/mix.rs` adds up those that play at once.
- **Whose they are.** The server says which process plays, and a browser plays from a helper. So
  `audio/applications/linux.rs` goes from there to the parent for as long as that runs the same
  program, and lists the topmost. In a Flatpak a process goes by another number than outside: it is then
  looked for by that number (`NSpid` in `/proc`), its user and its program. If two fit, neither is taken.
  Under Wayland no program is told of the windows of others, which is why the list is of what plays.
- **Never anything else.** When a stream ends, PipeWire's session manager links its recording to the
  default input, which is the microphone. WirePlumber 0.4 leaves it alone if the recording asks not to be
  moved, 0.5 if it has `node.dont-fallback`: the app asks both, and ends a recording that the server says
  is of anything but an output. An application that pauses is silent; one that closes ends the source.

On 28 December 2026 this ran on virtual outputs with PulseAudio 16.1, PipeWire 1.0.5 (WirePlumber 0.4.17)
and PipeWire 1.6.8 (WirePlumber 0.5.17). With the first two it was tried in the app too: Chromium, with two
tabs playing, was listed once, was heard without the other program that played, and ended the test when it
closed. With PipeWire 1.0.5 that was also as an ordinary user with Chromium's sandbox on, and a player in a
process namespace of its own, as every Flatpak has, was captured as well. Not tried: a real desktop,
Firefox, a real Flatpak, and a Snap.

## The overlay and window managers

On 23 December 2026 the app ran on a virtual screen, without a graphics processor, under one
window manager after the other, with a slide in full screen and focused:

| Window manager | Captions over the slide before | Now |
| --- | --- | --- |
| KWin 5.27 (KDE Plasma) | behind it | in front |
| Marco 1.26 (MATE), Metacity 3.52, Openbox 3.6 | behind it | in front |
| Mutter 46 (GNOME), Xfwm 4.18 (Xfce) | in front | in front |
| Mutter 46 as a Wayland compositor, the app under XWayland | not tried | in front |

Under each, the overlay was dragged, resized, put back with Escape, hidden, shown and closed with
Alt+F4 in move mode, and let a click through; under Wayland, only moved. Under KWin, Alt+F4 works
from the second time the overlay is moved: the first time, KWin passes it the keys but does not
count it as the active window. Escape, Enter and its buttons work every time. KWin, Xfwm and Marco
were also killed and started again under the running app, and with KWin and Xfwm the overlay was put
on a second display, which was then unplugged and plugged in again. Not tried: a real screen, and
other desktops. Wayland compositors came [five days later](#under-a-wayland-compositor).

On 24 December 2026 KWin and Xfwm also had
[a second overlay](caption-layout.md#captions-on-a-second-display) on another virtual display: one
language on each over two full-screen windows, moved, put back, hidden, shown, its display unplugged
and plugged in again, and switched off and on. Each overlay is taken from the window manager on its
own, so one can be moved while the other captions. With Mutter as a Wayland compositor and two
monitors, both were in place under XWayland; without XWayland, the desktop puts both where it likes,
as it does the first alone.

On 25 December 2026, under Openbox with virtual displays, the second overlay's display was unplugged
while that overlay was being moved, and the window was put on the display that was left, as Windows and
macOS do. The overlay went, and came back in its place with the display. A third display, plugged in
while it was being moved, left it where it was.

### Under a Wayland compositor

On 28 December 2026 the app ran on virtual screens over a window that speaks Wayland, counts the clicks
it gets, and went to full screen with the focus, as slides do. First as it now starts by itself, under
XWayland:

| Compositor | XWayland | Captions over the full-screen slide | Clicks on them | Hidden and shown again |
| --- | --- | --- | --- | --- |
| KWin 6.7 (KDE Plasma 6) | 24.1 | in front | reach the slide | in place, without the keyboard |
| Mutter 51 and 46 (GNOME) | 24.1 and 23.2 | in front | reach the slide | in place, without the keyboard |
| Sway 1.12 | 24.1 | in front | reach the slide | in place, without the keyboard |
| KWin 5.27 (KDE Plasma 5), Sway 1.9 | 23.2 | in front | **are lost**, unless the slide's program runs under X11 too | in place, without the keyboard |

The clicks were tried at launch, while captioning, over the full-screen slide, hidden and shown again and
after **Done**; in move mode the overlay took them. XWayland tells the compositor which part of a window
takes clicks only since 24.1. GNOME reads that from X11 itself. Elsewhere an older one, as in Debian 12 and
Ubuntu 24.04, keeps for the captions what was meant for a program that speaks Wayland. KDE Plasma 5 has an
X11 session, where nothing is lost. With KWin 5.27 at 100, 150 and 200 %, the window and the captions had
the size they have at 100 %.

Sway tiles a window it does not know, so in move mode the overlay filled the screen, and the captions kept
that size. With `for_window [title="^Captions$"] floating enable` in its configuration it floats.

Then as a Wayland program (`GDK_BACKEND=wayland`), which is what it is without XWayland:

| Compositor | Captions over the full-screen slide | Clicks on them | Hidden and shown again |
| --- | --- | --- | --- |
| KWin 6.7 and 5.27 | behind it | reach what is under them | in the middle of the screen, with the keyboard |
| Mutter 51 and 46 | behind it | reach what is under them | where GNOME puts it, with the keyboard |
| Sway 1.12, floating | behind it | reach what is under them | in the middle of the screen, without the keyboard |

Not tried: a real screen, a whole KDE Plasma or GNOME desktop, and how sharp the text is on GNOME at a
fractional scale, where XWayland's windows may be enlarged.

### Clicks without XWayland

The same day, before that, the app ran as a Wayland program in 2.7.0 and with the fix for its clicks:

| Compositor | The captions, up to 2.7.0 | Now |
| --- | --- | --- |
| KWin 5.27 and 6.7 (KDE Plasma), GTK theme Breeze | took clicks until the first **Lock into place**, and once hidden and shown again | let them through |
| The same, GTK theme Adwaita, as in the AppImage | took all but the first after **Lock into place** | let them through |
| Sway 1.12 | took all but the first after **Lock into place** | let them through |
| Mutter 46 (GNOME) | took all but one, after **Lock into place** | let them through, after **Lock into place** once the pointer has left them |
| Sway 1.9 | took all | take none, but Sway gives them to no other window |

Under KWin that was at launch, while captioning, after **Lock into place** and **Done**, hidden and
shown again, and with a second overlay (5.27 only); under the others, at launch and after **Lock into
place** and **Done**. In move mode the overlay took every click, before and now. A user of KDE Plasma
saw them fall through it there ([#314](https://github.com/fmadore/Live-translation/issues/314)); the
packages of 2.6.0 and 2.7.0 did not do that here.

Only the clicks are settled that way. For the rest the app now runs
[under XWayland](#under-a-wayland-compositor).

### The two keys under Wayland

On 29 December 2026 the switch was turned on in the app on the same virtual screens, each with its desktop's own
portal running, and the keys were pressed over a window that speaks Wayland:

| Desktop | Portal | What the app gets |
| --- | --- | --- |
| KDE Plasma 6.7, GNOME 51 | 1.21 | both keys, once the user has said yes |
| The same, without a menu entry for the app, as with the AppImage | 1.21 | no keys, so the two commands |
| GNOME 46, Sway 1.9 and 1.12, KDE Plasma 5.27 | none that gives keys | no keys, so the two commands |

On KDE Plasma 6.7 and GNOME 51:

- The question came in front of the app with both combinations filled in. After a no, by Escape, the switch
  was off again and Settings said why. Left unanswered, it held nothing up.
- During a session each press paused or resumed the captions, or hid or showed them, once. Without a session
  it did nothing. The program in front got neither P nor O.
- F9 chosen for Pause, with the call the desktop's settings make, worked at once, and the app's Settings
  showed it.
- Switched off, or the app closed, the keys were the other programs' again. Switched on again, and at the
  next launch, there was no question.
- After a no, KDE remembers that the app has no keys: turned on again, Settings says to choose them in the
  desktop's. GNOME asks again.
- With `xdg-desktop-portal` stopped, the app asked it again three seconds later, without a question. On KDE
  the keys then worked. On GNOME they did nothing: its own part of the portal, which had not stopped, still
  held them for the time before.

The commands took 0.15 seconds at most on every desktop in the table, left the focus with the slides, and
ended with an error, without a window, when no app was open. On KDE Plasma 6.7 they were run by keys of
KDE's own, set to the app's combinations: a press counted once. Not tried: a real desktop, the commands under
keys of GNOME's and Sway's own, GNOME 48 to 50, and portals of other desktops.

## Still to do

- The checklist items that still need bare metal or another desktop: KDE Plasma and GNOME 48+
  (`GlobalShortcuts` portal) on a real desktop, and a real graphics processor and microphone.
- A channel that updates the app itself: Flathub
  ([#315](https://github.com/fmadore/Live-translation/issues/315)) is closed to it for now, as
  its policy refuses AI-written manifests; a self-hosted Flatpak repository or an APT/RPM
  repository would do it. Until then the release packages and the new-version notice stand in.
- An ARM64 build.
