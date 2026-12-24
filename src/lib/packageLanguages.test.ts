import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { LOCALES } from './i18n';

// Neither system looks inside the app for its languages: the two packages have to declare them.
// The stores show what they declare as the languages of the app, and macOS words its own parts of
// the app (the Save dialog, the end of a menu) in one of them. Up to 2.6.0 both said English only.

const read = (path: string) =>
	readFileSync(new URL(`../../src-tauri/${path}`, import.meta.url), 'utf8');

it('are declared to Windows, English first, which makes it the default', () => {
	const declared = [
		...read('gen/windows/AppxManifest.xml.template').matchAll(/<Resource Language="([^"]+)" \/>/g)
	].map(([, tag]) => tag);
	expect(declared.map((tag) => tag.split('-')[0])).toEqual([...LOCALES]);
});

it('are declared to macOS', () => {
	const list = /<key>CFBundleLocalizations<\/key>\s*<array>(.*?)<\/array>/s.exec(
		read('Info.plist')
	)?.[1];
	const declared = [...(list ?? '').matchAll(/<string>([^<]+)<\/string>/g)].map(([, tag]) => tag);
	expect(declared).toEqual([...LOCALES]);
});
