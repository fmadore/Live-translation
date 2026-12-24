# The public site

<https://live-translation.frederickmadore.com/>: a home page in English, French and German, the user
guides, the privacy policy and what is new. It is made of static files, without a framework, and loads
nothing from another site.

```sh
npm run site:dev    # http://localhost:4180, made again whenever a file changes
npm run site        # writes site/dist, as it is published
```

`site.test.ts`, one of the tests of `npm test`, builds the whole site in memory and reads every page:
links, titles, pictures, prices, languages, and what must not be there.

## What is where

| To change | Edit |
| --- | --- |
| The text of the home page | `content/en.ts`, `content/fr.ts` and `content/de.ts`. The type of the English one holds the others to the same parts. |
| Its layout | `home.ts` and `assets/home.css` |
| A guide | Its Markdown in [`docs/`](../docs/README.md), which GitHub shows too |
| Which guides there are, their order, and what a search result says of each | `guides.ts` |
| The page around a guide, the list of guides, *What is new*, the page for a wrong address | `pages.ts` and `assets/guide.css` |
| What every page has: its head, the bar at the top, the foot | `layout.ts` and `assets/base.css` |

**Numbers are not written by hand.** The rates and the day each was checked, the models and the caption
languages come from the app's own tables (`facts.ts`), and the version, its date and the download links from
the latest release on GitHub (`release.ts`). A feature with `since: '2.7.0'` says *from version 2.7.0* until
that version is out, and nothing afterwards. The guides are the exception: the test holds the prices of
[Cloud engines and keys](../docs/cloud-engines.md) and the counts of
[Caption languages](../docs/language-coverage.md) to the app's.

**A new guide** is a Markdown page in `docs/` with one title, and an entry in `guides.ts`. The French and
German home pages give its title in their language, which their type asks for. Every other page of `docs/` is
for developers: the site has no copy of it, and sends its old address there to GitHub.

**The pictures** of the app and of shared links come from scripts, not by hand
([how](../docs/store-screenshots/README.md#recapturing)). `npm run screenshots:website` and
`npm run screenshots:guides` take them again after a change to the interface.

## Publishing

[`pages.yml`](../.github/workflows/pages.yml) builds the site for each pull request that touches it, and
publishes it from `main`. It also runs after each release, for the new version and its files. *Run
workflow* publishes it by hand.

The repository's **Settings → Pages** needs *GitHub Actions* as its source, and the custom domain
`live-translation.frederickmadore.com`. The domain is kept there alone: GitHub ignores a `CNAME` file when
a workflow publishes.
