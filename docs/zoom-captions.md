# Captions in Zoom

Put live captions in the caption bar of a Zoom meeting. Everyone who wants them turns them on in Zoom, and
nobody but you installs anything.

It works through the
[third-party captions](https://support.zoom.com/hc/en/article?id=zm_kb&sysparm_article=KB0060368) that
Zoom offers to the host, with a free (Basic) account too: it was tried in a meeting on 27 October 2026.

Zoom receives **the text of the captions and nothing else**. The sound and the engine are set up as for
any other session: the microphone for the room, the sound of the computer or of one application for the
people who are far away, and Whisper, Cohere or a cloud engine. Sharing adds nothing to the cost.

## Setting it up

The host of the meeting does the first two steps, in Zoom. The host does not have to be the person who runs
this app.

1. **Once, on Zoom's website**, as the host or an administrator of the account:
   1. Sign in at zoom.us, open **Settings**, then the **Meeting** tab.
   2. Under **In Meeting (Advanced)**, turn on **Manual captions**, also called *Manual captioning*.
   3. Below it, tick **Allow use of caption API Token to integrate with 3rd-party Closed Captioning
      services**, and save.

   If the switch is greyed out, an administrator has locked it. Zoom moves and renames its settings from
   time to time: search the page for "caption".
2. **In each meeting**, the host or a co-host clicks the small arrow beside **Show Captions**, chooses
   **Set up manual captioner**, and clicks **Copy the API token**. The host can send it to you in the chat
   of the meeting. A token is for one meeting only: copy a new one for the next.
3. **In the app**, click **Zoom captions** at the top of the window and paste the token into **Caption link
   (API token)**. Choose the language, if you caption in two, and the sources, if you listen to both the
   microphone and the computer. Then click **Start sharing**. The app checks the link with Zoom, and nothing
   shows in the meeting yet.
4. Click **Send test caption**, and ask someone in the meeting whether they see it.
5. **Those who want captions** click **Show Captions**, or **CC**, in their own Zoom.

![The Captions in Zoom dialog: the three setup steps, the step-by-step guide link, the masked Caption link (API token) field with its Show link button, the caption language, the sources to share, Show captions on this screen too, Not sharing and Start sharing.](assets/guides/zoom-captions-dialog.webp)

You can start sharing before a session or during it. It goes on when you stop the captions and start them
again, until you click **Stop sharing** or quit the app. To change the language or the sources, stop sharing
and start it again. Rehearsals and the built-in demo never go to Zoom.

To have captions in Zoom and none on your own screen, untick **Show captions on this screen too**. This is
the same as hiding the overlay with its button, from the tray or with `Ctrl+Shift+O` (`⇧⌘O`), and Zoom still
receives them.

### What the status means

| Status | Meaning |
| --- | --- |
| Sharing | Zoom takes the captions. The number beside it counts them. |
| Waiting | The meeting has not started. The captions appear once it has. |
| Refused | The link has expired, was withdrawn or was not copied whole. Copy a new API token. |
| Unreachable | No connection, no answer in time or an error at Zoom. The app tries again with each new caption. |

After a break in the connection, a caption that has waited for 15 seconds is skipped, and counted as such:
people read what is being said, and not a backlog. A slow Zoom never holds up the overlay, the transcript or
an export.

## What is sent, and when

The link is as good as a password for the captions of the meeting. The app keeps it in memory until you
quit, so that you need not paste it again for a second session. It never writes it in the settings, a
profile, the history, the recovery copy or a log, and the field hides it in case your screen is projected.

A caption goes to Zoom once its words can no longer change:

- **Gemini and Qwen translation, OpenAI and Mistral:** a sentence goes when the next one begins. A sentence
  that goes on for more than 160 characters is sent in parts.
- **Gemini subtitles, DeepL, Whisper and Cohere:** a line goes when the engine has finished it.
- **With Leave out the call heard by the room mic:** the lines of the microphone wait until they are
  finished, whatever the engine, because the app may still leave one out as an echo of the call.

Each caption has 120 characters at most. A longer one is divided between two sentences, or between two words.

A meeting gets one caption language, the one chosen when sharing starts. Zoom is said to show every
language it receives at the same time, without letting people pick theirs.

## Limits

- Not tried: breakout rooms, Zoom Rooms, and Zoom's own automatic or translated captions at the same time.
- Zoom gives no limit for the length of a caption. The 120 characters follow Microsoft's advice for Teams.
- On Zoom's forum for developers, some report 15 seconds or more before the first caption of a meeting.
- Whether the captions are in the transcript that Zoom saves, or in its cloud recording, has not been
  checked.
