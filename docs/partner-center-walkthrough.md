# Partner Center submission walkthrough

The screens of a Microsoft Store submission, in order, with what goes in each. They are the same for
every version; `X.Y.Z` below is the one being submitted. What it changes is at the top of
[store-listing.md](store-listing.md#what-to-replace); what earlier submissions changed is in this
file's [history](https://github.com/fmadore/Live-translation/commits/main/docs/partner-center-walkthrough.md).

- **Product:** Live Translation & Subtitles, Product ID `9PFB8LR3RR9X`.
- **Package:** `Live.Translation_X.Y.Z.msixbundle`, on the version's
  [release page](https://github.com/fmadore/Live-translation/releases/latest) once the tag is built.
- **What is left to try:** *Open verification* in the
  [roadmap](https://github.com/fmadore/Live-translation/blob/main/ROADMAP.md#open-verification).

## Before Partner Center

1. Check that the unsigned bundle holds both native packages at **X.Y.Z.0** with the assigned
   [Store identity](microsoft-store.md#store-identity-assigned), and that each package holds
   `whisper-vulkan.exe`, `transcribe-helper.exe`, `models/ggml-silero-v5.1.2.bin`, the
   wave-to-words icon assets, the [icon variants](packaging-msix.md#icon-variants-and-resourcespri)
   and `resources.pri`, and that the ARM64 package also holds `whisper-npu.exe` and all 13 files
   under `npu-runtime/` (the eight ONNX Runtime / Qualcomm QNN runtime binaries plus
   `Qualcomm_LICENSE.pdf` and the four upstream licence and third-party notice files).
2. Test signed per-architecture packages on x64 and ARM64
   ([packaging instructions](packaging-msix.md)). The side-by-side Whisper Test app is separate
   evidence: do not upload it.
3. Go through the [acceptance checklist](microsoft-store.md#acceptance-checklist).
4. Compare the new [screenshots](store-screenshots/README.md) with the installed app. They must show
   no Zoom window or artwork, no real meeting and no API key.
5. Check that the published
   [privacy policy](https://live-translation.frederickmadore.com/privacy.html) has the effective date
   of `docs/privacy.md` on `main`, which it is published from.

## Pricing and properties

The listing is free and public, in Productivity, in every supported market. Keep the publisher,
the product name and the identity unchanged.

| Field | Value |
| --- | --- |
| Privacy | `https://live-translation.frederickmadore.com/privacy.html` |
| Website | `https://live-translation.frederickmadore.com/` |
| Support | `https://github.com/fmadore/Live-translation/issues` |
| Purchases outside Microsoft commerce | **Ticked since 1.11.0; leave it ticked** (Product declarations, below) |
| Accessibility certification | Do not claim it without a completed audit |
| Generative AI | Yes: optional Gemini, OpenAI, DeepL and Qwen translation, and local Whisper translation into English, generate text |
| Personal-information transmission | Cloud engines send the chosen audio directly to the provider, after the app asks once for each. Gemini, Mistral, OpenAI subtitles and Qwen also receive the names and terms entered; Gemini, Mistral and OpenAI subtitles also receive the spoken language, if chosen. Whisper and Cohere send nothing. Captions in Zoom, once started, sends caption text (never audio) to Zoom |
| Recommended memory | 8 GB. Large v3 Turbo takes about 1 GB more and Cohere 2B about 1.6 GB |

### Product declarations: the support link

Store Policy 10.8.2 lets a voluntary donation that gives nothing in return go through a secure
third-party payment provider, and says: "You must note the use of a secure third-party purchase
API in Partner Center during the submission process." It is noted in two places:

1. **Properties › Product declarations** (*Propriétés › Déclarations de produit*): **This product
   allows users to make purchases, but does not use the Microsoft Store commerce system** is
   ticked, as Microsoft's
   [product declarations guide](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/product-declarations)
   asks. Leave the other declarations as they are.
2. **Submission options › Notes for certification**: the third paragraph of the
   [notes](store-listing.md#notes-for-certification) explains the link, names Buy Me a Coffee as
   the provider and states that nothing is unlocked.

The app meets the rest of 10.8.2: the payment happens in the browser, on Buy Me a Coffee's own
site, which identifies itself, authenticates the supporter and confirms the payment; the app
collects no payment or financial information. The descriptions say that the link is optional and
unlocks nothing (10.8.4). The tip jar of the Mac App Store does not exist on Windows: add no Store
add-on or in-app purchase.

### Captions in Zoom: privacy, notes and trademark

Captions in Zoom needs no product declaration, but three things must stay in place:

1. **Privacy policy** (Store Policy 10.5): the page has the *Optional captions in Zoom* section.
2. **Notes for certification**: the second paragraph says what the feature sends and where, that it
   is off until the user starts it, how a tester can try it in a Zoom meeting they host, and how to
   skip it with a non-Zoom address, which the app refuses without sending anything.
3. **Trademark** (Policies 10.1 and 11.2): each description ends with the line that Zoom is a
   trademark of Zoom Communications, Inc. and that the app is not affiliated with it. The app shows
   no Zoom logo, and Zoom is not a keyword.

The age-rating questionnaire asks about third-party connections: cloud providers and model
downloads the user asks for use the network.

### Qualcomm QNN runtime (Windows ARM64): licence, notices and trademarks

From 2.7.0, the ARM64 package bundles `whisper-npu.exe` and Qualcomm's proprietary QNN HTP runtime
libraries under `npu-runtime/` (x64 packages do not include them). Keep four things in place:

1. **Bundled notices (Qualcomm AI Stack License Sections 1(iv), 2(b) and 10(h)):**
   `npu-runtime/Qualcomm_LICENSE.pdf`, `npu-runtime/onnxruntime-qnn-ThirdPartyNotices.txt`,
   `npu-runtime/onnxruntime-qnn-LICENSE.txt`, `npu-runtime/onnxruntime-ThirdPartyNotices.txt` and
   `npu-runtime/onnxruntime-LICENSE.txt` sit beside the runtime DLLs in the ARM64 `.msix`
   (`release.yml` verifies all 13 files), and `licenses/onnxruntime-qnn.txt` summarises the terms.
   The QNN binaries are distributed solely as object code incorporated in the app.
2. **Additional license terms** in every Store listing (EN, FR, DE): disclose the MIT licence for
   the app, the Qualcomm AI Stack License terms for the ARM64 QNN runtime (object code only, no
   reverse engineering, Section 2(d) prohibited uses, Section 2(e) high-risk applications advisory,
   U.S. export control, and that turning off *Use the graphics processor* runs Whisper on the CPU
   without loading QNN), and Apache 2.0 for optional Qualcomm AI Hub NPU models.
3. **Copyright and trademark info & description closing line** (Store Policies 10.1 and 11.2):
   attribute Qualcomm, Snapdragon and Hexagon to Qualcomm Incorporated alongside Zoom, state
   non-affiliation, and show no Qualcomm logo.
4. **Notes for certification:** name `whisper-npu.exe`, `npu-runtime/` (telemetry disabled), and
   `qaihub-public-assets.s3.us-west-2.amazonaws.com` for on-demand NPU model downloads on
   Snapdragon PCs.

## Packages

Delete every package already listed, then upload the single unsigned
`Live.Translation_X.Y.Z.msixbundle`. The Store signs accepted packages. Never upload an NSIS, MSI,
locally signed or Whisper Test file here.

| Manifest element | Value |
| --- | --- |
| Identity name | `49346FMadore.LiveTranslationSubtitles` |
| Publisher | `CN=5D0ECC96-3998-452E-B7E9-29BE9B576F86` |
| Publisher display name | `FMadore` |
| Version | `X.Y.Z.0` |
| Architectures / family | `x64`, `arm64` / `Windows.Desktop` |

Suggested `runFullTrust` justification:

> Win32 desktop app packaged as MSIX. The full-trust process handles microphone/WASAPI capture, local Whisper and Cohere transcription and translation with temporary audio buffering (on the processor, on the graphics processor through whisper-vulkan.exe, on a Snapdragon Hexagon NPU on Windows ARM64 through whisper-npu.exe and its bundled npu-runtime/ libraries with telemetry disabled, and for Cohere through transcribe-helper.exe), verified model downloads, Windows Credential Manager, a click-through overlay and transcript export. No driver, service, auto-start task, telemetry or developer relay.

## Store listings

The three listings are English (United States), French (France) and German (Germany). For each,
paste from [store-listing.md](store-listing.md):

1. **Description**: the full text, up to 10,000 characters.
2. **What's new**: up to 1,500 characters. It covers what changed since the version the Store
   [has](release-notes.md#published-releases), which is not always the last one on GitHub.
3. **Features**: one line per entry, at most 20 entries of 200 characters.
4. **Short description**: under 270 characters, which is what compact views show.
5. **Additional system requirements**: separate lines, each under 200 characters.
6. **Copyright and trademark info** and **Additional license terms**: paste each language's text
   covering the MIT licence, Zoom and Qualcomm/Snapdragon/Hexagon trademark attribution, and
   Qualcomm's AI Stack License for the ARM64 QNN runtime ([2.7.0 copy](store-listing-next.md#qualcomm-licence-and-trademarks-270)).
7. **Screenshots**, in filename order, each with its [caption](store-listing.md#screenshots).
8. **Store logos**: the Store takes the icon from the package. If an optional **1:1 App tile icon
   (300 × 300)** was uploaded, it must show the wave-to-words mark.
9. **16:9 Super hero art**, under **Trailers and additional assets** › **Windows and Xbox image**
   (in the French interface: *Bandes-annonces et ressources supplémentaires* › *Image de Windows et
   de Xbox* › *Image de super héros 16:9*):
   [`super-hero-art.png`](store-screenshots/super-hero-art.png) (1920 × 1080), the same file in each
   language, unchanged since 24 November 2026. Leave the **Xbox images** slots empty: their hero art
   must carry the product title.

The *supported languages* on the public Store page come from the package, not from these three
listings: English alone up to 2.6.0, whose manifest declares `en-us` only, then the three. When the
first package that declares French and German is uploaded, both appear under **Languages supported in
packages**, with the listings they already have.

## Submission options

Paste the [Notes for certification](store-listing.md#notes-for-certification). Arrange any cloud
test credentials privately before submission: no personal key belongs in public fields or
screenshots.

A clean install opens on Whisper, Base and automatic language detection. Check that the model
download needs a click and works, and that Start is unavailable, with its reason beside it, until a
model is ready. Without a model or a device, Built-in demo is in the engine list; it is chosen for
the reviewer on an x64 processor without AVX2, where the local engine is listed as unavailable. An
existing installation keeps its engine and audio choices.

## Final review and submission

- Packages and copy agree on the version.
- The Product declaration for purchases outside Microsoft commerce is still ticked.
- Each description ends with the Zoom and Qualcomm/Snapdragon/Hexagon trademark and ARM64 licence
  line, and **Copyright and trademark info** plus **Additional license terms** are filled in all
  three languages.
- The screenshots match the installed app, and each listing carries the super hero art.
- Both routes without an account work: Whisper after its download, and the scripted demo. Neither
  replaces testing the cloud features the listing advertises.

Rollout ([route step 9](store-updates.md#the-route)): **gradual**, starting at 10%, for anything that
touches audio capture or the session lifecycle.

A version is live only once Partner Center or the public listing says so: then write the date in its
row of [Releases](release-notes.md#published-releases).
