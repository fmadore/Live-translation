// The latest version on GitHub. Its files have the version in their names, so an address written
// by hand would lead nowhere between the commit that names a version and its publication: the
// build asks GitHub, and a new release builds the site again (.github/workflows/pages.yml).

const LATEST = 'https://api.github.com/repos/fmadore/Live-translation/releases/latest';

/** The files that people are sent to, by how their names end. */
const KINDS = {
	exe: '_x64-setup.exe',
	msi: '.msi',
	dmg: '.dmg',
	deb: '.deb',
	rpm: '.rpm',
	appimage: '.AppImage'
};
export type Kind = keyof typeof KINDS;

export interface Release {
	version: string;
	/** The day it was published, as `YYYY-MM-DD`. */
	date: string;
	files: Partial<Record<Kind, { url: string; bytes: number }>>;
}

interface Answer {
	tag_name: string;
	published_at: string;
	assets: { name: string; size: number; browser_download_url: string }[];
}

export function readRelease({ tag_name, published_at, assets }: Answer): Release {
	const files: Release['files'] = {};
	for (const [kind, ending] of Object.entries(KINDS) as [Kind, string][]) {
		const file = assets.find(({ name }) => name.endsWith(ending));
		if (file) files[kind] = { url: file.browser_download_url, bytes: file.size };
	}
	return { version: tag_name.replace(/^v/, ''), date: published_at.slice(0, 10), files };
}

export async function latestRelease(token = process.env.RELEASE_TOKEN): Promise<Release> {
	const response = await fetch(LATEST, {
		headers: {
			accept: 'application/vnd.github+json',
			...(token && { authorization: `Bearer ${token}` })
		},
		signal: AbortSignal.timeout(15_000)
	});
	if (!response.ok) throw new Error(`GitHub answered ${response.status} for the latest release`);
	return readRelease((await response.json()) as Answer);
}

/** Whether a version is out. One that GitHub was not asked about is taken not to be. */
export function isOut(version: string, release: Release | null): boolean {
	if (!release) return false;
	const [wanted, latest] = [version, release.version].map((v) => v.split('.').map(Number));
	for (const [i, part] of wanted.entries()) {
		if (part !== (latest[i] ?? 0)) return part < (latest[i] ?? 0);
	}
	return true;
}
