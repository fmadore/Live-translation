# Store screenshots

Captured 11 December 2026 from the **v2.2.0** build (`1920×1080`, 125% scaling in Microsoft Edge /
WebView2, Dark theme, update checks disabled as in the Store package) in English (`en/`), French
(`fr/`) and German (`de/`). Upload each language's 10 images in filename order, with the matching
[caption](../store-listing.md#screenshots). This 10-screenshot set replaces the 6-image v1.16.1 set
of 24 November 2026 and covers the redesigned v2.2.0 operator layout, Cohere Transcribe beside
Whisper (*On this computer*), all five translation engines, *Names and terms*, live transcript
markers and search, saved multi-monitor overlay positions, break notices, *Captions in Zoom*, and
the cloud spending guard.

| File | Shows |
| --- | --- |
| `1-whisper.png` | Subtitles mode after an offline session (*On this computer*: Whisper or Cohere Transcribe), system audio checked, every pre-flight check green, transcript below. |
| `2-overlay.png` | The transparent, click-through caption overlay locked low over a neutral slide (Stable reading, white captions on 92% black backing, 1920×1080). |
| `3-bilingual.png` | The Live tab of a Gemini live-translation session into two caption languages with original speech above, live cost estimate, and one-click saved overlay positions in the running rail. |
| `4-engines-glossary.png` | Translation setup: cloud and offline engines (Gemini 4 Live Translate, OpenAI, DeepL, Qwen LiveTranslate, On this computer), second caption language, and the expanded *Names and terms* list with import/export. |
| `5-transcript-markers.png` | The running Transcript tab with highlighted in-transcript search (*Find*), a timestamped section marker, SRT export selector, and the break-notice form in the running rail. |
| `6-zoom-captions.png` | The *Captions in Zoom* dialog over a running session: masked API token with reveal toggle, caption language and source selectors, and *Start sharing*. |
| `7-appearance.png` | Settings › Captions: presets, size, typeface, colours, contrast rating and both bright and dark slide previews. |
| `8-reading.png` | Settings › Reading: Stable reading, caption update pace, editable filler-word list, and original speech under translations. |
| `9-history.png` | Settings › Transcript history: saved sessions with titles, search and date/language filters, preview, and copy, export and delete controls. |
| `10-app-settings.png` | Settings › App: tray behaviour, Cloud spending guard (idle auto-pause, cost and duration alerts), and keyboard shortcuts. |

## Content

All captions come from a neutral sample talk on community gardens; nothing shows a real meeting,
API key, account or personal window. The slide behind the overlay is a plain page localised to
each listing language.

| Set | Offline subtitles | Bilingual: speech → captions | Overlay |
| --- | --- | --- | --- |
| `en/` | English | French → English + German | English |
| `fr/` | French | English → French + German | French |
| `de/` | German | French → German + English | German |

## Mac App Store (English)

`mac/en/` holds the Mac App Store set, captured on 11 November 2026 on an M2 Mac mini (macOS
26.7.3) from the **sandboxed build** of the `fix/macos-first-run` branch (the store build's
entitlements, ad hoc signed), so no support link appears, as App Review requires. The listing is
in English only (see [mac-app-store.md](../mac-app-store.md#the-listing-english-us)). Upload in
filename order.

**1280 × 800**, one of the four sizes App Store Connect takes for a Mac (1280 × 800, 1440 × 900,
2560 × 1600, 2880 × 1800): the display is 1920 × 1080 at 1×, and macOS would not make the window
taller than the space above the Dock, so 1440 × 900 could not be captured pixel for pixel. The
window was sized to exactly 1280 × 800 and captured as it is drawn; the images are then flattened
onto white, because App Store Connect refuses screenshots with an alpha channel and a window
capture has transparent rounded corners.

| File | Shows |
| --- | --- |
| `1-whisper.png` | Subtitles after a real local Whisper session on system audio: spoken language English, Base model ready, every pre-flight check green, the transcript below. |
| `2-overlay.png` | The locked, click-through overlay over a neutral slide during that session (Fit window). A full-screen capture cropped to 16:10 (1728 × 1080) and scaled to 1280 × 800. |
| `3-bilingual.png` | A Gemini live-translation session into English and German, with the original speech shown above the English. |
| `4-appearance.png` | Settings › Captions: presets, size, typeface, colours, backing and the bright and dark slide previews. |
| `5-reading.png` | Settings › Reading: Stable reading and the editable filler-word list. |
| `6-history.png` | Settings › Transcript history: a titled session found by search, with copy and export controls and its transcript. |

**Content.** The speech is a synthesized talk on community gardens, the subject of the Windows
set, made with macOS's voices (Samantha in English for Whisper, Thomas in French for Gemini) and
played through the speakers with `afplay`, captured as system audio. The slide is a plain
illustration made for these images. Whisper ran on the Base model, so its transcript keeps a few
slips ("Gardner's Eag"); Gemini's wording is as returned. Nothing shows a real meeting, API key,
account or personal window. In `6-history.png` macOS capitalised the search word as it was typed.

## Super hero art

`super-hero-art.png` is the listing's 16:9 Super hero art, uploaded under **Trailers and
additional assets**, where the Store shows it at the top of the listing and in promotional
layouts. It is an illustration generated with OpenAI GPT Image (`gpt-image-2.6-flare`, high
quality, 24 November 2026), rendered at 2560×1440 and resized to 1920×1080; the prompt and
model are in `super-hero-art.png.json`, kept beside it. It replaced a glowing-tube rendering
of the same idea, chosen against a Gemini (`gemini-nano-banana-2.1`) rendering of the same
prompt.

It extends the icon's wave-to-words mark as a quiet studio object: graphite bars shaped like a
speech wave lie down at the centre into four rows of frosted-glass caption bars, one in the
accent mint. Microsoft's rules for this image exclude text, app UI, devices and flags, and ask
for the key content in the centre and out of the bottom third. It has no text, so one file
serves every language.

The same render makes the home page's hero (`docs/assets/hero.jpg`) and the art of the
repository's social preview (`.github/social-preview-art.jpg`): crops with the floor outside
the sculpture masked and the black point raised, so the ground is pure black and the page
blends it into the dark band with `mix-blend-mode: lighten`. The sidecar's `postprocess`
records the steps. To change the art, edit the prompt from the sidecar, draft at low quality,
render the final once, and regenerate all three files and the social preview together.

## Recapturing

Re-capture whenever the UI these show changes, from a sideloaded MSIX or a release build of the
release's tag rather than a dev build, and keep the same order and names in every language.
Launch the app on an unlocked desktop: an overlay created while Windows is locked can stay
invisible until it is moved and locked again. Since 1.9.0 the window follows Windows' light or
dark app mode by default, so set Settings › App › Theme to **Dark** before
capturing, whatever mode the capture PC is in: the whole set has to show one theme, and the
current shots are dark. Check the current Microsoft
[screenshot requirements](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images)
and the [Store rules](../store-updates.md#screenshots) first.
