# Store screenshots

Ten images in English (`en/`), French (`fr/`) and German (`de/`), `1920×1080` at 125% scaling,
Dark theme. Upload each language's images in filename order, with the matching
[caption](../store-listing.md#screenshots).

- **Nine were taken on 22 December 2026** with `npm run screenshots:store`, from the interface
  that follows 2.5.0. Upload them with the release that carries it, not before: the Store must
  show the app people install.
- **`2-overlay.png` is from the v2.2.0 build** (11 December 2026). One speaker in one language
  looks the same since.

The Store still shows the v2.2.0 set until then; it is in this folder at the tag `v2.5.0`.

| File | Shows |
| --- | --- |
| `1-whisper.png` | Subtitles mode after an offline session (*On this computer*: Whisper or Cohere Transcribe), system audio checked, every pre-flight check green, transcript below. |
| `2-overlay.png` | The transparent, click-through caption overlay locked low over a neutral slide (Stable reading, white captions on 92% black backing, 1920×1080). |
| `3-bilingual.png` | The Live tab of a Gemini live-translation session into two caption languages with original speech above, live cost estimate, and one-click saved overlay positions in the running rail. |
| `4-engines-glossary.png` | Translation setup: cloud and offline engines (Gemini 4 Live Translate, OpenAI, DeepL, Qwen LiveTranslate, On this computer), second caption language, and the expanded *Names and terms* list. |
| `5-transcript-markers.png` | The running Transcript tab with highlighted in-transcript search (*Find*), a timestamped section marker, the open *Export* menu set to SRT, and the break-notice form in the running rail. |
| `6-zoom-captions.png` | The *Captions in Zoom* dialog over a running session: masked API token with reveal toggle, caption language selector, and *Start sharing*. |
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

`mac/en/` holds the Mac App Store set, captured on 21 December 2026 on an Apple silicon Mac Studio
(macOS 27.2) from the **v2.4.0 sandboxed build** (`Live Translation (sandbox).app`, the store
build's entitlements, ad hoc signed, Light theme), so no support link appears, as App Review
requires. It still shows the interface of 2.4.0: recapture it on a Mac for the release after 2.5.0
(the script below draws the Windows wording, and the App Store must show the Mac app). It matches
the 10-screenshot Windows set in filename order (replacing the earlier 6-image
November 2026 set). The listing is in English only (see
[mac-app-store.md](../mac-app-store.md#the-listing-english-uk-for-240)). Upload in filename order.

**1280 × 800**, one of the four sizes App Store Connect takes for a Mac (1280 × 800, 1440 × 900,
2560 × 1600, 2880 × 1800): the display is 1920 × 1080 at 1×, and macOS would not make the window
taller than the space above the Dock, so 1440 × 900 could not be captured pixel for pixel. The
window was sized to exactly 1280 × 800 and captured as it is drawn; the images are then flattened
onto white, because App Store Connect refuses screenshots with an alpha channel and a window
capture has transparent rounded corners.

| File | Shows |
| --- | --- |
| `1-whisper.png` | Subtitles mode after an offline Cohere Nano session on system audio (*On this computer*: Whisper or Cohere Transcribe), `Dictate` beside `Rehearse`, every pre-flight check green, community gardens transcript below. |
| `2-overlay.png` | The locked, click-through overlay over a neutral Community gardens slide during that session (Stable reading, white captions on 92% black backing). A full-screen capture cropped to 16:10 (1728 × 1080) and scaled to 1280 × 800. |
| `3-bilingual.png` | The Live tab of a Gemini live-translation session into English and German, with the original French speech above the English, live cost estimate, level meter, and one-click saved overlay positions (`Projector bottom`, `Laptop top`) in the running rail. |
| `4-engines-glossary.png` | Translation setup: Keychain-backed Gemini key, second caption language (`German`), and the expanded *Names and terms* list (6 imported entries) with *Import from file…* and *Export…*. |
| `5-transcript-markers.png` | The running Transcript tab with highlighted in-transcript search (*Find* for `harvest`), a timestamped section marker (`Q&A — Questions from the room`), SRT export selector, and the break-notice form in the running rail. |
| `6-zoom-captions.png` | The *Captions in Zoom* dialog over a running session: masked dummy API token with reveal toggle, caption language selector, Mac wording (*on this Mac*), and *Start sharing*. |
| `7-appearance.png` | Settings › Captions: presets, size, typeface, colours, 92% black backing, contrast rating and both bright and dark slide previews. |
| `8-reading.png` | Settings › Reading: Stable reading, caption update pace, and the editable filler-word list. |
| `9-history.png` | Settings › Transcript history: titled saved sessions with search and date/language filters, preview, and copy, export and delete controls. |
| `10-app-settings.png` | Settings › App: menu bar options, Cloud spending guard (idle auto-pause, cost and duration alerts), and macOS keyboard shortcuts (`⇧⌘Space`, `⇧⌘D`). |

**Content.** The speech is a synthesized talk on community gardens, the subject of the Windows
set, made with macOS's voices (Samantha in English for offline Cohere Nano, Thomas in French for
Gemini) and played through the speakers with `afplay`, captured as system audio. The slide is a
plain neutral page made for these images. Nothing shows a real meeting, API key, account or
personal window.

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

The same render makes the art of the repository's social preview
(`.github/social-preview-art.jpg`): a crop with the floor outside the sculpture masked and the
black point raised, so the ground is pure black and blends into the dark band with
`mix-blend-mode: lighten`. The sidecar's `postprocess` records the steps, and those of the home
page's former hero, which now shows the overlay itself (below). To change the art, edit the prompt
from the sidecar, draft at low quality, render the final once, and regenerate the social preview
with it.

## Recapturing

The home page's hero, `docs/assets/hero.webp`, is `en/2-overlay.png` resized to 1600×900 (WebP,
quality 86): export it again when that screenshot changes.

Recapture whenever the interface these show changes. All but the overlay come from a script:

```sh
npm run build
npm run screenshots:store
```

It opens the production interface in Edge, the engine WebView2 embeds, over the stand-in core of
the style tests, plays the sample talk and writes over the nine files of each language. Nothing
is captured, sent or billed: the meters, captions, saved sessions and cost come from
`e2e/store/`, where the talk is in `content.ts` and each image is one test in
`screenshots.spec.ts`. The user agent is a Windows one on any machine, so the wording is that of
the Windows app. `-- -g " fr "` takes one language, and `BROWSER_PATH` names another Chromium
where Edge is missing, as for the set of 22 December 2026. Look at every image before
uploading it, and at the app itself for what the script cannot show.

Take `2-overlay.png` by hand, from a sideloaded MSIX or a release build of the release's tag
rather than a dev build. Launch the app on an unlocked desktop: an overlay created while Windows
is locked can stay invisible until it is moved and locked again. Check the current Microsoft
[screenshot requirements](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images)
and the [Store rules](../store-updates.md#screenshots) first.
