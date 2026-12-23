# Partner Center submission walkthrough

The screens of a Microsoft Store submission, in order, with what goes in each. It describes the
current submission, **2.6.0** (prepared on 22 December 2026; the Store has 2.4.0.0). For the next
release, change the version here and the list under [What changes in 2.6.0](#what-changes-in-260);
the rest holds until the app or Partner Center changes. What earlier submissions changed is in
[store-listing-next.md](store-listing-next.md) and in this file's
[history](https://github.com/fmadore/Live-translation/commits/main/docs/partner-center-walkthrough.md).

- **Product:** Live Translation & Subtitles, Product ID `9PFB8LR3RR9X`.
- **Package:** `https://github.com/fmadore/Live-translation/releases/download/v2.6.0/Live.Translation_2.6.0.msixbundle`,
  there once the tag is built.
- **Evidence and open checks:** the [release handoff](store-updates.md#release-260-handoff).

## What changes in 2.6.0

| Where | Change |
| --- | --- |
| Packages | `Live.Translation_2.6.0.msixbundle`, 2.6.0.0 |
| What's new | Replaced, in each language |
| Description | Four paragraphs, in each language: named overlay positions, and Cohere named beside Whisper; paste the whole text again |
| Additional system requirements | A line for Cohere Transcribe; AVX2 applies to both local engines |
| Screenshots | Nine of the ten, in each language; `2-overlay.png` and all captions stay |
| Notes for certification | Replaced |
| Features, short description, keywords | No change |
| Properties | *Personal-information transmission* below names Gemini translation among the engines that receive names and terms, and Gemini and Mistral subtitles among those that receive the spoken language: check that yours does |
| Privacy URL | No change; the policy behind it is dated 22 December 2026 |

## Before Partner Center

1. Check that the unsigned bundle holds both native packages at **2.6.0.0** with the assigned
   [Store identity](microsoft-store.md#store-identity-assigned), and that each package holds
   `whisper-vulkan.exe`, `transcribe-helper.exe`, `models/ggml-silero-v5.1.2.bin`, the
   wave-to-words icon assets, the [icon variants](packaging-msix.md#icon-variants-and-resourcespri)
   and `resources.pri`.
2. Test signed per-architecture packages on x64 and ARM64
   ([packaging instructions](packaging-msix.md)). The side-by-side Whisper Test app is separate
   evidence: do not upload it.
3. Go through the [acceptance checklist](microsoft-store.md#acceptance-checklist).
4. Compare the new [screenshots](store-screenshots/README.md) with the installed app. They must show
   no Zoom window or artwork, no real meeting and no API key.
5. Check that the published
   [privacy policy](https://live-translation.frederickmadore.com/privacy.html) reads
   **22 December 2026**. It is published from `docs/privacy.md` on `main`.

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

## Packages

Delete every package already listed, then upload the single unsigned
`Live.Translation_2.6.0.msixbundle`. The Store signs accepted packages. Never upload an NSIS, MSI,
locally signed or Whisper Test file here.

| Manifest element | Value |
| --- | --- |
| Identity name | `49346FMadore.LiveTranslationSubtitles` |
| Publisher | `CN=5D0ECC96-3998-452E-B7E9-29BE9B576F86` |
| Publisher display name | `FMadore` |
| Version | `2.6.0.0` |
| Architectures / family | `x64`, `arm64` / `Windows.Desktop` |

Suggested `runFullTrust` justification:

> Win32 desktop app packaged as MSIX. The full-trust process handles microphone/WASAPI capture, local Whisper and Cohere transcription and translation with temporary audio buffering (on the processor, or on the graphics processor, through the bundled whisper-vulkan.exe and transcribe-helper.exe helpers it starts), verified model downloads, Windows Credential Manager, a click-through overlay and transcript export. No driver, service, auto-start task, telemetry or developer relay.

## Store listings

The three listings are English (United States), French (France) and German (Germany). For each,
paste from [store-listing.md](store-listing.md):

1. **Description**: the full text, up to 10,000 characters.
2. **What's new**: the 2.6.0 block, up to 1,500 characters. It covers the changes since 2.4.0, the
   version the Store serves.
3. **Features**: one line per entry, at most 20 entries of 200 characters.
4. **Short description**: under 270 characters, which is what compact views show.
5. **Additional system requirements**: separate lines, each under 200 characters.
6. **Screenshots**, in filename order, each with its [caption](store-listing.md#screenshots).
7. **Store logos**: the Store takes the icon from the package. If an optional **1:1 App tile icon
   (300 × 300)** was uploaded, it must show the wave-to-words mark.
8. **16:9 Super hero art**, under **Trailers and additional assets** › **Windows and Xbox image**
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

- Packages and copy agree on 2.6.0.0.
- The Product declaration for purchases outside Microsoft commerce is still ticked.
- Each description ends with the Zoom trademark line.
- The screenshots match the installed app, and each listing carries the super hero art.
- Both routes without an account work: Whisper after its download, and the scripted demo. Neither
  replaces testing the cloud features the listing advertises.

Rollout ([route step 9](store-updates.md#the-route)): **gradual**, starting at 10%, because 2.6.0
changes how lost microphones, outputs and connections recover, and moves Mistral subtitles to a new
model.

Submit when the [handoff checklist](store-updates.md#release-260-handoff) is complete, and record
the submission date and the certification result there. A version is live only once Partner Center or
the public listing says so.
