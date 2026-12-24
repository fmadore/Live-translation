// The addresses the site is made of.

export type Lang = 'en' | 'fr' | 'de';
export const LANGS: Lang[] = ['en', 'fr', 'de'];

/** Where the site is, without the last slash. The repository's Pages settings and the app say the
 *  same. */
export const ORIGIN = 'https://live-translation.frederickmadore.com';
export const NAME = 'Live Translation & Subtitles';
/** What the app calls itself on the computer, and the end of a page's title in a search result. */
export const SHORT_NAME = 'Live Translation';
export const AUTHOR = { name: 'Frédérick Madore', url: 'https://www.frederickmadore.com/' };

const REPOSITORY = 'https://github.com/fmadore/Live-translation';
export const LINKS = {
	repository: REPOSITORY,
	/** A file of the repository, as GitHub shows it. */
	blob: `${REPOSITORY}/blob/main`,
	releases: `${REPOSITORY}/releases`,
	latest: `${REPOSITORY}/releases/latest`,
	issues: `${REPOSITORY}/issues`,
	licence: `${REPOSITORY}/blob/main/LICENSE`,
	microsoft: 'https://apps.microsoft.com/detail/9PFB8LR3RR9X?referrer=appbadge&mode=direct',
	apple: 'https://apps.apple.com/app/live-translation-subtitles/id6831243754'
};

/** The path of the home page in a language. */
export const homeOf = (lang: Lang): string => (lang === 'en' ? '/' : `/${lang}/`);
