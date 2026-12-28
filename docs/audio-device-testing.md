# Audio devices and native acceptance

Device handling arrived in 1.2.1/1.2.2. The hardware matrix below remains **pending** for
packaged releases; automated tests and browser previews do not replace it. Repeat key cases with
local Whisper as well as a cloud engine, including Pause and Stop with pending audio.

System capture runs on `wasapi` 0.28, and its
loopback runner was split into named steps with a shared COM guard; the maintainer tested system
audio on ARM64 on 20 October 2026 (on 0.27), and x64 is still to be tested. Microphones that deliver 24-bit
samples, previously refused, now go through one generic stream builder. And Stop gives up on a
capture thread after three seconds instead of waiting forever on a device that stops responding.

Output discovery runs on an isolated MTA thread with balanced COM cleanup, and CPAL
Xrun/RealtimeDenied quality notifications are ignored while fatal errors are kept. This fixes
what the first installed 1.2.1 test exposed: COM apartment conflicts during output enumeration,
and recoverable microphone xruns ending preflight. The user confirmed both fixes on the signed
1.2.2.0 ARM64 MSIX on 8 September 2026.
Regression tests exercise an STA caller and the real error-callback dispatch logic.

## How devices are handled

The source section has a Refresh devices button beside its heading and an output selector for system audio.
Windows add/remove/state/property/default notifications trigger a coalesced refresh.
Microphones and outputs are saved by endpoint ID; an older saved microphone name is migrated
only when it identifies one device. While idle, a saved selection that is missing resets to the
Windows default with a visible explanation. If a refresh fails, the last successful list and
choices are kept.

A chosen endpoint stays pinned. On the system default, microphones and system audio follow a new
default in place, except that system audio on macOS stays on the output it started on
([#386](https://github.com/fmadore/Live-translation/issues/386)). A lost stream is reopened for
about six seconds, except one application's capture, whose end is final. If that fails, the affected
source ends with a microphone- or system-specific error, and the other source can continue. A
banner under the toolbar gives the reason with **Try again**, **Use the default device** for a source
that was on another one, and, on Windows and macOS, **Open system settings**, at the page where that
failure is put right. While the other source is still captioned the first two read **Stop and try
again** and **Stop and use the default device**: both end and drain the whole session before
restarting, and the second resets only the failed source to Default. Both keep the transcript and may
start billable provider capture again.

Notification callbacks only try-send to a bounded worker queue; enumeration and webview events
happen away from callbacks. Device-change notifications trigger availability checks on the
owning capture path, with a periodic fallback if a notification is missed. Loopback checks its
pinned endpoint on notification or at most a second later while servicing capture.

Component tests verify stop-before-retry ordering and transcript preservation; controller
tests cover device-list changes and teardown.

### One application

[Capturing one application](application-capture.md) is a capture of its own:

- **Windows:** WASAPI process loopback of the selected process and its child processes. It runs
  independently of a render endpoint, using explicit 48 kHz stereo float audio and a 20 ms shared/event
  buffer.
- **macOS:** a Core Audio process tap of the application and its helper processes, those whose bundle
  identifier extends the application's, such as browser and Electron helpers
  ([macOS notes](macos.md)).
- **Linux:** a recording of each stream that the application or a helper of it plays, by PulseAudio's
  protocol, which PipeWire speaks too ([Linux notes](linux.md#one-application)).

On Windows, building the list opens a `PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE` handle on each
listed process to read its start time and check whether it is still running; that handle cannot
read memory or run code. Handles are opened only while **One application** is selected (when the
operator chooses that mode or clicks **Refresh devices**), so capturing the full output never opens a
handle on another process. On Linux too, only that mode asks the sound server who plays, and reads in
`/proc` which program that is, what started it and when.

The app checks both the process ID and its creation timestamp (keeping a live handle open on
Windows, or checking `proc_pidinfo` on macOS and `/proc` on Linux), so PID reuse cannot silently redirect capture to
a different program. A missing selection, an unsupported system or a capture failure never falls back
to all system audio. The existing resampling, metering, bounded queues and provider clients are reused,
and process enumeration never runs inside the real-time audio callback. Only the operator window can
enumerate applications; the overlay has no permission to invoke it.

## Hardware matrix

Run on Windows 11 with x64 and ARM64 packages where available. Record OS, driver, device,
architecture, source selection, and result. Repeat key failures during level-only preflight
and a live session; use Both to verify that the unaffected source continues.

| Scenario | Expected result | Status |
| --- | --- | --- |
| USB microphone removal/reinsert | A chosen mic, removed, reports its source after about six seconds of retries; no switch to built-in mic; reinsert appears automatically and Retry uses its ID | Pending |
| Two microphones with identical names | Select either independently; saved ID reselects the same device after restart | Pending |
| USB output removal | System source reports failure after about six seconds of retries; microphone continues; explicit default fallback starts a new session | Pending |
| Bluetooth headset disconnect/reconnect | Lists update through profile/device state changes; a chosen headset is retried for about six seconds, never swapped for another device; Refresh remains available | Pending |
| Default input/output changed while idle | Default markers refresh; explicit choices remain selected | Pending |
| Default input/output changed while capturing | Microphone and Windows system audio on Default move to the new device; chosen devices stay | Pending |
| Dock detach/reattach, mixed-DPI monitors | Device lists refresh; controls remain readable and reachable; overlay placement and scaling checked | Pending |
| Sleep/wake, with and without dock attached | Resumed streams either continue on the pinned endpoints or report source-specific errors; retry/fallback remains usable | Pending |
| Disable active input/output in Windows Sound settings | Exact source reports failure after about six seconds of retries, even when silent; no automatic substitute for a chosen device | Pending |
| 24-bit microphone (a USB interface or headset set to 24-bit in Sound settings) | Opens, meters and captions like a 16-bit one; Test audio works | Pending |
| Microphone privacy denied | Error identifies Privacy & security > Microphone; retry after permission restored | Pending |
| No microphone or render endpoint at launch | Default remains representable; missing saved ID repaired; capture failure is actionable | Pending |
| Rapid connect/disconnect/default changes during Refresh | Latest list settles; selections do not change underneath active capture | Pending |
| Quit during refresh or preflight | No late UI mutation; capture shuts down; app exits normally | Pending |
| System audio and local Whisper together, on a busy machine (B5) | Captions keep up without gaps or garbled stretches; the log shows at most one data-discontinuity warning per 10 s | Pending |

For every session failure, check that finalised transcript text survives Retry and Default
fallback, and that the original provider connection drains before the replacement starts.
