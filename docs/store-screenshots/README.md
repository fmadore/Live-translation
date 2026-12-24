# Store screenshots

Two sets of ten images in English, French and German: the Microsoft Store's here and the
[Mac App Store's](#mac-app-store) in `mac/`.

The Microsoft Store set is in `en/`, `fr/` and `de/`, `1920×1080` at 125% scaling, Dark theme. Upload each language's images in filename order, with the matching
[caption](../store-listing.md#screenshots).

- **Nine were taken on 24 December 2026** with `npm run screenshots:store`, from the interface
  of 2.7.0 (`v2.7.0-rc1`). 2.6.0's set, which has been submitted, is in this folder at the tag
  `v2.6.0`.
- **`2-overlay.png` is from the v2.2.0 build** (11 December 2026). One speaker in one language
  looks the same since.

The Store shows the v2.2.0 set until 2.6.0 is live; it is in this folder at the tag `v2.5.0`.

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

## Mac App Store

`mac/en/`, `mac/fr/` and `mac/de/` hold the same ten images for the listing's three languages, at
**2560 × 1600** (1280 × 800 on a Retina display), one of the four sizes App Store Connect takes for
a Mac, in the Light theme and with no alpha channel. Upload them in filename order.

They were taken on 24 December 2026 with `npm run screenshots:store`, from the interface of
2.7.0, so they go up with it. 2.6.0's set is in this folder at the tag `v2.6.0`, and the ten English
images captured on a Mac from the 2.4.0 sandboxed build at the tag `v2.5.0`.
What makes them the Mac's:

- The wording and keys are the Mac app's: Keychain, menu bar, *on this Mac*, `⇧⌘Space`.
- No donation link appears, as in the store build. The tip jar is left out too: App Review asks a
  screenshot that shows an in-app purchase to say so (Guideline 2.3.2).
- `2-overlay.png` is the overlay window as the app draws it, laid over a plain slide where macOS
  would show it. It is not a photograph of a desktop.

They are drawn by Chromium, not by the WebKit view of the Mac app, and without the window's title
bar. App Review wants the app as it is in use (Guideline 2.3.3): **compare the set with the app on
a Mac before uploading it**, checkboxes and key symbols first.

Each file shows what its Windows counterpart does, except that `1-whisper.png` starts at *What to
show* and `5-transcript-markers.png` at the *Overlay* controls, because the window is shorter.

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

Recapture whenever the interface these show changes. All but the Windows overlay come from a script:

```sh
npm run build
npm run screenshots:store
```

It opens the production interface in Edge, the engine WebView2 embeds, over the stand-in core of
the style tests, plays the sample talk and writes over nine Microsoft Store files and ten Mac
App Store ones in each language. Nothing is captured, sent or billed: the meters, captions, saved
sessions and cost come from `e2e/store/`, where the talk is in `content.ts` and each image is one
test in `screenshots.spec.ts`. Each set has the user agent of
its own system on any machine, and with it that system's wording. `-- --project mac` takes one
set, `-- -g " fr "` one language, and `BROWSER_PATH` names another Chromium where Edge is missing,
as for the set of 22 December 2026. Look at every image before uploading it, and at the app itself
for what the script cannot show.

Take the Windows `2-overlay.png` by hand, from a sideloaded MSIX or a release build of the
release's tag rather than a dev build. Launch the app on an unlocked desktop: an overlay created
while Windows is locked can stay invisible until it is moved and locked again.
Check the current Microsoft
[screenshot requirements](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images)
and the [Store rules](../store-updates.md#screenshots) first.

The public site has pictures of its own, taken in the same way and kept as WebP:

- **The guides'**, in `docs/assets/guides/`, by `npm run screenshots:guides`: the window of Windows in
  English, each picture cut to what its guide speaks of. Each is one test in
  `e2e/store/guides.spec.ts`, named as its file, and is taken in both themes: a guide names the
  light one, and the site shows the `-dark` one to a visitor whose system is dark.
- **The home page's**, in `site/assets/app/`, by `npm run screenshots:website`: parts of the window in
  three languages, two themes and, for the wide ones, a second cut for phones. The same command draws
  the picture that comes with a shared link, `site/assets/social-card.jpg` and its translations.

Each picture is described for those who do not see it, in the guide or in `site/content/`: read that
sentence again when a picture changes.
