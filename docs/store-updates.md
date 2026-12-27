# Releasing a version

From a version number to GitHub, the Microsoft Store and the Mac App Store. GitHub publishes by itself
once a tag is pushed. Each store is submitted **by hand**. For the Microsoft Store that is not a
preference and not a stopgap: it is the only route this account has, for a reason Microsoft enforces
and we cannot work around. [Why by hand](#why-by-hand) has the detail; the short version is that the
submission API is a Company-account feature and this is an Individual account. It takes about five
minutes once the packages are built.

**Looking for the handoff of an earlier version?** Up to 2.6.0, each version had a section of its own
here, with its checks. They are in the [archive](archive/store-handoffs.md) under the same headings.
Two stay at the end of this page until the Stores have the newer one: [2.6.0](#release-260-handoff),
on its way there, and [2.4.0](#release-240-handoff), which they have.

## What to write, and where

Each thing is written once, in the place below. Every other page links to it instead of saying it
again.

| What | Where | When |
| --- | --- | --- |
| What changed, for the people who use the app | `docs/release-X.Y.Z.md`, which becomes the text of the GitHub release ([how to write it](release-notes.md#writing-the-notes)) | Before the tag |
| Where the version is | A row in [Releases](release-notes.md#published-releases): *Not yet* for both stores, then the date | Before the tag, and as each store shows it |
| What the Stores' texts will have to say | [store-listing-next.md](store-listing-next.md) | As each change is merged |
| What to paste in the Stores, and what to replace there | [store-listing.md](store-listing.md) and [mac-app-store.md](mac-app-store.md). They hold the current texts alone: write over those of the last version, which stay readable at its tag | Before the tag |
| The latest release in one sentence | *Latest release* in the README | Before the tag |
| What nobody has tried yet | [Open verification](https://github.com/fmadore/Live-translation/blob/main/ROADMAP.md#open-verification) in the roadmap: one list for every version | Add what the version leaves open; take out what has been tried |

The steps below are the checklist, the same for every version, so a version needs no handoff of its
own. A guide that describes something newer than the published version says so: *From the version after
X.Y.Z*, that one's number. At the next version, `npm test` lists the pages where its own number goes.

## The route

1. **Bump the version** in `package.json`, `src-tauri/Cargo.toml`,
   `src-tauri/whisper-vulkan/Cargo.toml`, `src-tauri/whisper-npu/Cargo.toml`,
   `src-tauri/transcribe-helper/Cargo.toml` and `src-tauri/tauri.conf.json`, synchronize the root
   app versions in `package-lock.json` and `src-tauri/Cargo.lock` (the `live-translation`,
   `whisper-vulkan`, `whisper-npu` and `transcribe-helper` entries), and set `version` and
   `date-released` in `CITATION.cff`.
   `npm test` fails until the files it reads agree (`src/lib/version.test.ts`); the release
   workflow also refuses a tag when the six manifests differ. They must match and be
   **higher than the version already in the Store** — Partner Center
   rejects a package that does not increase. The first segment can never be `0`. Commit them
   together as `chore(release): X.Y.Z`, with the texts of the [table above](#what-to-write-and-where).
   The release body has to be **in the tagged commit**: the workflow publishes it from there, and
   refuses a plain tag without it.
2. **Tag and push after manual testing**: `git tag vX.Y.Z` then `git push origin vX.Y.Z`,
   with the tested version; never reuse a published tag. The
   [`Release installers`](https://github.com/fmadore/Live-translation/blob/main/.github/workflows/release.yml) workflow first checks that the tag
   is `v` followed by the version in all six manifests, then that CI passed on the tagged
   commit, waiting up to four hours for a run still going or due another try, before anything
   is built. It then
   creates the GitHub release as a **draft** and attaches the NSIS and MSI installers, the
   macOS disk image, the Linux `.deb`, `.rpm` and AppImage packages, both
   architectures' `.msix` and one multi-architecture `Live.Translation_<version>.msixbundle`. It
   starts each app it has built, on Windows, macOS and Linux, and stops if one does not come up. Only
   once the bundle is attached does it publish the release, titled "Live Translation & Subtitles
   X.Y.Z", with `docs/release-X.Y.Z.md` as the body, and update the Homebrew cask. Download the bundle
   from there.
3. **If a job fails, nothing is public.** The release stays a draft; re-run the failed jobs,
   and the `bundle` job publishes it when it passes; it refuses to publish until all nine
   assets are attached to the release under their exact names. A job that GitHub gave no machine
   (cancelled, with no log; the macOS ones, mostly) needs nothing: *Jobs without a machine*
   ([`rerun.yml`](https://github.com/fmadore/Live-translation/blob/main/.github/workflows/rerun.yml))
   starts it again, up to eight times over about five hours. After that, re-run it by hand. If
   the version or CI check fails, nothing was built and no
   release exists for the tag, so it can be deleted (`git push origin --delete
   vX.Y.Z` and `git tag -d vX.Y.Z`) and the fixed commit tagged again.

   **To try the workflow itself**, after a change to `release.yml` or to an action or script it uses,
   push a hyphenated tag first (`vX.Y.Z-check.1`) on a commit CI has passed on. It builds, checks and
   attaches the same assets to a draft prerelease, which is never published by itself and leaves the
   Homebrew cask alone. Delete the draft and the tag afterwards.
4. **Sideload-test before submitting.** Install the bare per-architecture `.msix` with
   [`scripts/install-local-msix.ps1`](https://github.com/fmadore/Live-translation/blob/main/scripts/install-local-msix.ps1), *not* the bundle —
   signing a bundle does not sign the packages inside it. Walk the manual release checklist in
   [`accessibility-checks.md`](accessibility-checks.md#release-checklist-manual-on-windows) against this
   install, because package identity changes how Windows treats the window.
5. **Re-capture the screenshots** in every listing language if anything they show has
   changed — see [Screenshots](#screenshots).
6. Partner Center → **Apps and games** → *Live Translation & Subtitles* → **Create new
   submission**. In French: **Applications et jeux**, **Créer une soumission**.
7. Under **Packages**, **delete every package already listed**, then upload the single
   `.msixbundle`. One bundle in, nothing else — see
   [Why the package is one bundle](#why-the-package-is-one-bundle).
8. **Paste the listing text** for every language from [`store-listing.md`](store-listing.md), whose
   top lists what to replace. **What's new in this version** has to be rewritten
   for every release, in every listing language. Editing that file changes nothing on its own;
   the Store only knows what is typed into Partner Center.
9. Set a **gradual rollout** percentage for anything touching audio capture or the session
   lifecycle. Start at 10% and raise it once the crash and review data look clean.
10. **Submit to the Store**, then watch certification: an accepted upload is not a pass.
11. **Write the date down** in the version's row of [Releases](release-notes.md#published-releases),
    once the store's public page shows the version. Not before: an upload, a submission and an
    approval are not a version people can install.

[`partner-center-walkthrough.md`](partner-center-walkthrough.md) has the screen-by-screen
version of steps 6–10, and [`mac-app-store.md`](mac-app-store.md#each-version) the steps for the Mac
App Store, which starts from the same tag.

## Screenshots

The Store listing is per-language, so each language has its own set under
`docs/store-screenshots/<language>/`, named in upload order — the order is what a visitor
scrolls through. The [capture plan](store-screenshots/README.md) lists the current set and its
status. Each set is re-captured and overwritten in place; git history holds the previous ones.

All but the Windows `2-overlay.png` come from `npm run screenshots:store`
([how](store-screenshots/README.md#recapturing)); take that one by hand, from a sideloaded MSIX or
a release build. Compare the set with the installed app before uploading it. Store rules:

- `.png`, at least 1366×768 and under 50 MB. Ten desktop screenshots at most; Microsoft
  recommends five to eight.
- Anything that matters belongs in the **top two-thirds**, because the Store draws its own text
  overlays across the bottom third.
- No logo, wordmark or marketing line burned into the image. The per-screenshot Description
  field in Partner Center carries that instead, in 200 characters, doubling as the alt text a
  screen reader announces.

Re-capture whenever the UI they show changes; the
[acceptance checklist](microsoft-store.md#acceptance-checklist) includes it.

## Why by hand

Verified 27 August 2026.

The submission API authenticates as a Microsoft Entra application, which has to live in a
tenant associated with the Partner Center account. Tenant association, user management and
Entra applications are **Company-account features**. This is an Individual account, and
Microsoft is explicit that
[Entra ID sign-up "is currently supported only for Company accounts"](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account?tabs=individual).
In the dashboard it shows up as `account-settings/organization/tenant-management` rendering a
blank page. Nothing is misconfigured; the feature is not there.

**Converting is not a way out.** Partner Center does not support changing an account from
Individual to Company — it needs a *new* account, which means a new publisher identity, which
means a new Store listing at a new URL. The current identity
(`49346FMadore.LiveTranslationSubtitles`) is baked into every package shipped so far, so
switching would abandon the published listing and its installs.

A `Microsoft Store submission` workflow driving the `msstore` CLI was removed because a
workflow that cannot run reads as an option that exists. It is in the git history;
[If the account ever becomes a Company account](#if-the-account-ever-becomes-a-company-account)
has what it needed.

## Why the package is one bundle

The Store submission is a single multi-architecture `.msixbundle` containing both the x64 and
the ARM64 package, rather than two single-architecture bundles.

Partner Center treats packages in a submission as a set to be replaced, and it is on the person
doing the replacing to remove the old ones — which is why step 7 says delete every package
already listed. One bundle in and nothing else leaves no room for an architecture to survive
from the previous submission and ship stale. 1.0.5 went up as two per-architecture packages and
had to be cleaned up by hand for exactly this reason.

## Constraints worth knowing

- **One pending submission per product.** Finish or delete the pending one before starting
  another.
- **Certification can still fail.** 1.0.3 uploaded perfectly well and then failed policy
  10.1.2.20 — the reviewer pressed **Start Subtitles** and nothing happened on their device.
  See [`microsoft-store.md`](microsoft-store.md) for what the bundled demonstration exists to
  prevent.
- **The listing is not in this repository.** `store-listing.md` is paste-ready source text, not
  a deployment. Nothing in `docs/` reaches the Store without someone typing or uploading it.

## If the account ever becomes a Company account

None of this is possible on an Individual account; it is kept because it is correct.

1. **Give the Partner Center account a Microsoft Entra tenant.** Partner Center → **Account
   settings** → **Tenants**. Either
   [associate an existing tenant](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/associate-existing-azure-ad-tenant-with-partner-center-account)
   or [create one](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/create-new-azure-ad-tenant).
   The API authenticates against the tenant, not the Microsoft account used to sign in.
2. **Register an application in the tenant.** [Entra admin center](https://entra.microsoft.com/)
   → **Identity** → **Applications** → **App registrations** → **New registration**. No
   redirect URI and no API permissions; it exists only to hold a client secret. Then
   **Certificates & secrets** → **New client secret**, copied immediately because it is shown
   once, and noted for its expiry.
3. **Give that application the Manager role.** Partner Center → **Account settings** → **User
   management** → **Microsoft Entra applications**. Without it the credentials authenticate and
   every submission call is refused.
4. **Add four repository secrets** — `AZURE_AD_TENANT_ID`,
   `AZURE_AD_APPLICATION_CLIENT_ID`, `AZURE_AD_APPLICATION_SECRET` (step 2) and `SELLER_ID`
   (Partner Center → Account settings → Identifiers).

What the removed workflow had learned: Microsoft supports Store update operations through
GitHub Actions for **free products only**, which this app is; and the `msstore` CLI is in
preview with documentation that trails it — Learn documents an `--inputFile` option for
`msstore publish` that the released CLI does not have, taking the package path as a positional
argument instead.

`msstore submission updateMetadata` could also replace the listing text from a committed JSON
file, making the Store description reviewable in a pull request. But a bad metadata push is
more disruptive than a bad package push: it goes live on the product page rather than waiting
for certification.

## Release 2.6.0 handoff

**Published on GitHub on 22 December 2026**, and its Mac build uploaded to App Store Connect the same
day ([run 51012075895](https://github.com/fmadore/Live-translation/actions/runs/51012075895)). It has
been submitted to both Stores (recorded on 24 December 2026). The public pages of 22 December show
**2.4.0.0** live in the Microsoft Store and **2.4.0** live in the Mac App Store. Target
version: **2.6.0**, MSIX **2.6.0.0**, in `Live.Translation_2.6.0.msixbundle`, with
`Live.Translation_2.6.0_aarch64.dmg` (and the Homebrew cask) for the Mac, a Mac App Store upload from
tag `v2.6.0`, and Linux's `Live.Translation_2.6.0_amd64.deb`, `_x86_64.rpm` and `_amd64.AppImage`.

**Why a minor release.** The window changes visibly (what Start waits for, one-line engines, the
Export menu, one row per source, the overlay's two languages grouped by speaker) and Mistral
subtitles move to a new model. Saved setups, profiles and transcripts carry over unchanged.

- [#409](https://github.com/fmadore/Live-translation/pull/409): the [21 December review](app-review-2026-12-21.md), and Mistral subtitles on
  Voxtral Realtime 3.1.
- [#410](https://github.com/fmadore/Live-translation/pull/410): what Start waits for, and the quieter setup and live views.
- [#411](https://github.com/fmadore/Live-translation/pull/411): each speaker's two caption languages held together on the overlay.
- [#412](https://github.com/fmadore/Live-translation/pull/412): both Stores' screenshots in three languages, merged on 22 December.
- After it: a review of the documentation and both listings, and this release.

**Changed under the surface:** no new MSIX capability, App Sandbox entitlement, network recipient or
product declaration. The [privacy policy](privacy.md) has a new date, 22 December 2026, because it now
describes two behaviours it had left out; the app itself sends and keeps what it did.

### Still to try

The version was tagged without these.

- [ ] **Voxtral 3.1:** a short live session with a Mistral key
  ([what to check](mistral-realtime-api.md#live-check-pending-on-31)).
- [ ] **On a Mac:** Quit in the Dock and a log-out with unsaved lines, the application menu in French
  or German, the new screens, and AirPods connected during a session.
- [ ] **On Windows:** a Bluetooth headset connected during a session, and an application closed just
  before Start.
- [ ] **On a projector:** the overlay with two speakers in two caption languages.
- [ ] **Screenshots:** the Mac set against the app on a Mac, and two or three of the Windows set
  against the installed app.
- [ ] **French and German** sentences new in 2.6.0, in [store-listing.md](store-listing.md) and
  [mac-app-store.md](mac-app-store.md), read by the maintainer.

### Preparation

- [x] The version bump in the files of [the route](#the-route), `docs/release-2.6.0.md`, and the
  texts of both Stores.
- [x] CI passed on the pull request, on every platform.
- [x] The release preparation merged. The home page already shows the new screenshots, since #412,
  so tag soon after.

### Release and Store acceptance

- [x] Tag `v2.6.0` (annotated: `"Live Translation & Subtitles v2.6.0"`) on the merged commit;
  `release.yml` publishes the release with all nine assets and updates the Homebrew cask.
- [x] **Microsoft Store:** submit 2.6.0.0 with the
  [walkthrough](partner-center-walkthrough.md). Rollout **gradual**, starting at 10%.
- [x] **Mac App Store:** the build is uploaded; go on with
  [each version's steps](mac-app-store.md#each-version). Add the **French and German** listings,
  which the store does not have yet, and attach the three tip products unless a 2.5.0 submission
  already carried them. (Submitted; whether the two languages and the tips went with it is not
  recorded.)
- [ ] Both: write the date in the version's row of [Releases](release-notes.md#published-releases) once
  the public page shows 2.6.0.
- [ ] What earlier versions left to try is in the
  [roadmap](https://github.com/fmadore/Live-translation/blob/main/ROADMAP.md#open-verification).

## Release 2.4.0 handoff

**Published on GitHub on 21 December 2026**
([run 50755940729](https://github.com/fmadore/Live-translation/actions/runs/50755940729), all 11
jobs including the first live `homebrew` cask update to `fmadore/homebrew-tap`), and **submitted to
both Stores on 21 December 2026**: **2.4.0.0** to the Microsoft Store (where **2.3.0.0** is
currently live; 2.3.1 and 2.3.2 were published on GitHub on 15 and 18 December 2026 and not
submitted separately) and **2.4.0 (build 30)** to the Mac App Store
([run 50755969233](https://github.com/fmadore/Live-translation/actions/runs/50755969233), *Waiting
for Review*, where **1.16.0** went live on 21 December 2026 at the
[App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754)). Target app
version: **2.4.0**, MSIX **2.4.0.0**, in `Live.Translation_2.4.0.msixbundle`, with
`Live.Translation_2.4.0_aarch64.dmg` (and Homebrew cask update) for the Mac, the **2.4.0 (build
30)** Mac App Store upload, and Linux's `Live.Translation_2.4.0_amd64.deb`, `_x86_64.rpm` and
`_amd64.AppImage`.

**Why a minor release.** Adds a new user-facing feature — **Quick dictation to clipboard** — plus
automatic Homebrew cask updates on release and the live Mac App Store listing and badges. Saved
setups, profiles and transcripts carry over unchanged.

- [#404](https://github.com/fmadore/Live-translation/pull/404): Store-safe **Dictate** button
  (`Ctrl+Shift+D` / `⇧⌘D`) beside Rehearse; captures the microphone using any local (Whisper /
  Cohere Transcribe 2) or cloud engine (including translation), routes captions only to the operator
  window (never overlay, Zoom, transcript, history or crash recovery), and copies clean plain text
  on **Stop & copy** via the operator-only `write_clipboard` command (`arboard` 3.7.0, text-only).
- [#400](https://github.com/fmadore/Live-translation/pull/400): `homebrew` job in `release.yml`
  computing the published `.dmg`'s SHA-256 and updating `Casks/live-translation.rb` in
  `fmadore/homebrew-tap` via `HOMEBREW_TAP_TOKEN`, plus Homebrew install documentation.
- [#401](https://github.com/fmadore/Live-translation/pull/401),
  [#402](https://github.com/fmadore/Live-translation/pull/402),
  [#403](https://github.com/fmadore/Live-translation/pull/403): routine Cargo, npm dev and GitHub
  Actions (`taiki-e/install-action` 2.91.2) dependency updates.
- Release PR: Mac App Store live badge and links (`README.md`, `docs/index.html`, `docs/macos.md`,
  `ROADMAP.md`) and refreshed 2.4.0 listing/review copy for both Microsoft Store and Mac App Store.

**Changed under the surface:** new operator-only Tauri command `write_clipboard`
(`src-tauri/src/clipboard.rs`, `arboard` 3.7.0 with `default-features = false` on Windows/macOS and
`wayland-data-control` on Linux), new `StartOptions.dictate` flag, and `error.clipboardWrite`. No
new MSIX capability, App Sandbox entitlement, CSP change, network recipient or product declaration.
The [14 December 2026 privacy policy](privacy.md) stands, so both Stores' privacy answers are
unchanged.

### Preparation

- [x] The version bump in the 8 files of [the route](#the-route), `CITATION.cff` (21 December 2026),
  `docs/release-2.4.0.md`, Microsoft Store copy ([store-listing.md](store-listing.md)) and Mac App
  Store copy ([mac-app-store.md](mac-app-store.md)) merged in PR
  [#405](https://github.com/fmadore/Live-translation/pull/405) (`9ac3fcd`); local `npm run verify`
  and `npm run verify:rust` passed, and CI passed on all platforms (including `app-store.yml`'s
  `sandbox` job).
- [x] Store copy reviewed by the maintainer on 21 December 2026.

### Release and Store acceptance

- [x] Tag `v2.4.0` (annotated: `"Live Translation & Subtitles v2.4.0"`) pushed on `9ac3fcd`;
  [run 50755940729](https://github.com/fmadore/Live-translation/actions/runs/50755940729) published
  the release with `docs/release-2.4.0.md` and all nine assets, and its `homebrew` job updated
  `fmadore/homebrew-tap` on its first live tag run.
- [ ] Verify `Live.Translation_2.4.0.msixbundle` at **2.4.0.0**, with `whisper-vulkan.exe`,
  `transcribe-helper.exe` and `models/ggml-silero-v5.1.2.bin` in both packages, and the disk image
  signed and stapled (CI's in-workflow checks passed).
- [x] **Microsoft Store:** submitted `Live.Translation_2.4.0.msixbundle` (`2.4.0.0`) in Partner
  Center on 21 December 2026, as reported by the maintainer; live as 2.4.0.0 by 22 December 2026,
  read from the public Store page.
- [x] **Mac App Store:** uploaded build **30** from tag `v2.4.0` via
  [run 50755969233](https://github.com/fmadore/Live-translation/actions/runs/50755969233), created
  macOS version **2.4.0** in App Store Connect with the 2.4.0 copy from
  [mac-app-store.md](mac-app-store.md), attached build `2.4.0 (30)`, and submitted for App Review
  on 21 December 2026; live on 22 December 2026, in English only: the French and German texts were
  not added.
- [ ] Open checks from the [2.3.2](archive/store-handoffs.md#release-232-handoff) and earlier handoffs carry over.

## Sources

- [Open a developer account](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account?tabs=individual)
- [Publish app updates to Microsoft Store with GitHub Actions](https://learn.microsoft.com/en-us/windows/apps/publish/msstore-dev-cli/github-actions)
- [Microsoft Store Developer CLI commands](https://learn.microsoft.com/en-us/windows/apps/publish/msstore-dev-cli/commands)
- [Package version numbering](https://learn.microsoft.com/en-us/windows/uwp/publish/package-version-numbering)
- [App screenshots, images, and trailers](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/screenshots-and-images)
