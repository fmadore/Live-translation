# Capturing one application

Capture audio from a single open application instead of everything playing on your computer. It works
on Windows and macOS and, from the version after 2.7.0, on Linux.

For **System audio** or **Both**, choose **System capture → One application**, select the
application, and click **Test audio** before you start. **Refresh devices**, the round arrows beside the
step's heading, also reloads the application list. The other option, **All audio on the selected
output**, listens to your default or chosen output device as usual. Every engine can caption one
application, those on your computer included. Rehearsal and the built-in demonstration play their own
sample and never capture an application.

![Where the audio comes from: System audio, with System capture set to One application and Zoom Workplace (PID 5236) selected.](assets/guides/application-capture.webp)

On Windows and macOS, the list shows each open application once, however many windows it has, by a
window's title and its process number (PID). Programs without a window are left out, and so are those
that the system does not let the app see.

On Linux, an application joins the list when it plays something, and stays there until it closes: start
playback, then click **Refresh devices**. It has the name it gives the sound server. When that is the name
of what it was built with, the program's own follows, as in *Chromium · slack*.

For a game whose anti-cheat software watches other programs, choose **All audio on the selected
output**. On Windows, the app looks at the other processes only while **One application** is selected,
to read when each started and whether it still runs; it cannot read their memory. On Linux too it looks
at them only then, to read which program each runs, when it started and which other one started it.

## What is captured, and until when

- **Windows:** the selected application and the processes it started. Requires Windows build 20348 or
  later, so any Windows 11.
- **macOS:** the selected application and its helpers, such as those of a browser. Safari plays through
  a process that macOS shares with other apps, and cannot be captured by itself: use the full output
  for Safari. macOS asks for the *System Audio Recording* permission; no screen content is ever
  recorded ([what macOS asks](installing.md#what-macos-asks)).
- **Linux:** the selected application and its helpers that run the same program, such as those of a
  browser. PulseAudio or PipeWire has to be running, as on every current desktop. The application's own
  volume in the desktop's mixer counts: muted there, it is not heard. The computer's volume does not.
- Notifications from that application are included. In a browser, one process may host several
  tabs; individual tabs cannot be isolated.
- The capture mode is remembered across launches, but the chosen process is not: select the
  application again after restarting the app. Selecting a process does not start capture.
- If the selected application closes mid-session, that source stops while a working microphone
  keeps running. The banner then lets you pick another source; the transcript is kept.
- The app never captures another program, or all system audio, in the place of the one you chose; only
  you can switch modes.
