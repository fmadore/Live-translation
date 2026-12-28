// Refuses a .deb or an .rpm whose programs load a library that the package does not ask for:
//
//   node scripts/check-linux-libraries.mjs <app.deb> <app.rpm>
//
// Debian's and Fedora's own tools read a package's dependencies from its programs. Tauri's bundler
// does not: it asks for GTK, WebKit and the tray's library, and tauri.linux.conf.json lists the rest.
// Up to 2.7.0 that left out OpenSSL and ALSA, which other packages brought along, until Ubuntu 26.10
// built those with a newer OpenSSL. So what another package brings does not count here.
//
// It runs where the programs were built, on Ubuntu with rpm installed: the Debian package of a
// library is the one that has it there.

import { execFileSync } from 'node:child_process';
import { mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

/** On every system, or part of what GTK 3 and WebKitGTK 4.1 are: their interfaces are made of it. */
const NEED_NOT_BE_NAMED = [
	/^(ld-linux-x86-64|libc|libm|libgcc_s|libstdc\+\+)\.so/,
	/^lib(gtk-3|gdk-3|gdk_pixbuf-2\.0|cairo|glib-2\.0|gobject-2\.0|gio-2\.0)\.so/,
	/^lib(webkit2gtk-4\.1|javascriptcoregtk-4\.1|soup-3\.0)\.so/
];

const [deb, rpm] = process.argv.slice(2);
if (!deb || !rpm) {
	console.error('Usage: node scripts/check-linux-libraries.mjs <app.deb> <app.rpm>');
	process.exit(1);
}

/** The lines a command prints. */
const lines = (command, ...args) =>
	execFileSync(command, args, { encoding: 'utf8' }).split('\n').filter(Boolean);

/** The libraries that have to be named, and the programs of the package that load each. */
function loaded() {
	const files = mkdtempSync(join(tmpdir(), 'live-translation-deb-'));
	try {
		lines('dpkg-deb', '--extract', deb, files);
		const programs = readdirSync(join(files, 'usr/bin'));
		const loadedBy = new Map();
		for (const program of programs) {
			for (const line of lines('objdump', '-p', join(files, 'usr/bin', program))) {
				const library = /^\s+NEEDED\s+(\S+)/.exec(line)?.[1];
				if (!library || NEED_NOT_BE_NAMED.some((known) => known.test(library))) continue;
				loadedBy.set(library, [...(loadedBy.get(library) ?? []), program]);
			}
		}
		if (loadedBy.size === 0) throw new Error(`${deb}: no program, or none that could be read.`);
		return loadedBy;
	} finally {
		rmSync(files, { recursive: true, force: true });
	}
}

const paths = new Map(
	lines('ldconfig', '-p')
		.map((line) => /^\s+(\S+) \(libc6,x86-64.*\) => (\S+)/.exec(line))
		.filter(Boolean)
		.map(([, library, path]) => [library, path])
);

/** The Debian package that has the library here. */
function packageOf(library) {
	const path = paths.get(library);
	if (!path) throw new Error(`${library} is not installed here, so nothing says whose it is.`);
	// `/lib` leads to `/usr/lib`, and dpkg may know the file by either.
	const bare = path.replace(/^\/usr/, '');
	const owner = lines('dpkg-query', '--search', `*${bare}`).find((line) =>
		[`: ${bare}`, `: /usr${bare}`].some((end) => line.endsWith(end))
	);
	if (!owner) throw new Error(`No package has ${path}.`);
	return owner.split(':')[0];
}

const debAsks = ['Depends', 'Recommends']
	.flatMap((field) => lines('dpkg-deb', '--field', deb, field))
	.flatMap((list) => list.split(/[,|]/))
	.map((name) => name.trim().split(' ')[0]);
const rpmAsks = ['--requires', '--recommends'].flatMap((field) =>
	lines('rpm', '--query', '--package', field, rpm)
);

const missing = [...loaded()].flatMap(([library, programs]) => {
	const owner = packageOf(library);
	const inRpm = `${library}()(64bit)`;
	const by = `which ${programs.join(' and ')} loads`;
	console.log(`${library}: ${owner} in the .deb, ${inRpm} in the .rpm, ${by}`);
	return [
		...(debAsks.includes(owner) ? [] : [`The .deb does not ask for ${owner}, ${by}.`]),
		...(rpmAsks.includes(inRpm) ? [] : [`The .rpm does not ask for ${inRpm}, ${by}.`])
	];
});
for (const problem of missing) console.log(`::error::${problem}`);
process.exit(missing.length > 0 ? 1 : 0);
