# Capturing one application

Capture audio from a single open application instead of everything playing on your computer. It works
on Windows and macOS. On Linux, capture an output device instead.

For **System audio** or **Both**, choose **System capture → One application**, select an open
window, and click **Test audio** before you start. **Refresh devices**, the round arrows beside the
step's heading, also reloads the application list. The other option, **All audio on the selected
output**, listens to your default or chosen output device as usual. Every engine can caption one
application, those on your computer included. Rehearsal and the built-in demonstration play their own
sample and never capture an application.

![System audio with System capture set to One application and no application chosen yet: the System audio check asks to choose an application before Start.](assets/guides/application-capture.webp)

The list shows each open application once, however many windows it has, by a window's title and its
process number (PID). Programs without a window are left out, and so are those that the system does
not let the app see.

For a game whose anti-cheat software watches other programs, choose **All audio on the selected
output**. On Windows, the app looks at the other processes only while **One application** is selected,
to read when each started and whether it still runs; it cannot read their memory.

## What is captured, and until when

- **Windows:** the selected application and the processes it started. Requires Windows build 20348 or
  later, so any Windows 11.
- **macOS:** the selected application and its helpers, such as those of a browser. Safari plays through
  a process that macOS shares with other apps, and cannot be captured by itself: use the full output
  for Safari. macOS asks for the *System Audio Recording* permission; no screen content is ever
  recorded ([what macOS asks](installing.md#what-macos-asks)).
- **Linux:** not offered yet; choose **All audio on the selected output** instead.
- Notifications from that application are included. In a browser, one process may host several
  tabs; individual tabs cannot be isolated.
- The capture mode is remembered across launches, but the chosen process is not: select the
  application again after restarting the app. Selecting a process does not start capture.
- If the selected application closes mid-session, that source stops while a working microphone
  keeps running. The banner then lets you pick another source; the transcript is kept.
- The app never captures another program, or all system audio, in the place of the one you chose; only
  you can switch modes.
