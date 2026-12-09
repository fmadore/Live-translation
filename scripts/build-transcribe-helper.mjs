// Builds the Cohere helper (src-tauri/transcribe-helper) for one target and puts it where a
// release build looks for it: src-tauri/binaries/transcribe-helper-<target>[.exe], the sidecar
// that tauri.vulkan.conf.json (Windows and Linux) and tauri.cohere.conf.json (macOS) declare
// (see docs/local-whisper.md#cohere-transcribe).
//
//   node scripts/build-transcribe-helper.mjs x86_64-pc-windows-msvc|aarch64-pc-windows-msvc
//   node scripts/build-transcribe-helper.mjs x86_64-unknown-linux-gnu|aarch64-unknown-linux-gnu
//   node scripts/build-transcribe-helper.mjs aarch64-apple-darwin|x86_64-apple-darwin
//
// It needs CMake and a C++ compiler, as the app's own Whisper build does; no GPU SDK. The
// instruction sets come from TRANSCRIBE_CMAKE_ARGS in .cargo/config.toml.

import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { join, resolve } from 'node:path';

const target = process.argv[2];
const windowsTargets = ['x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc'];
const targets = [
	...windowsTargets,
	'x86_64-unknown-linux-gnu',
	'aarch64-unknown-linux-gnu',
	'aarch64-apple-darwin',
	'x86_64-apple-darwin'
];
if (!targets.includes(target)) {
	console.error(`Usage: node scripts/build-transcribe-helper.mjs ${targets.join('|')}`);
	process.exit(1);
}

// transcribe-cpp-sys builds through a short junction of its own on Windows, so the usual
// target folder serves everywhere. TRANSCRIBE_HELPER_TARGET_DIR chooses another.
const targetDir = process.env.TRANSCRIBE_HELPER_TARGET_DIR ?? join('src-tauri', 'target');
const suffix = windowsTargets.includes(target) ? '.exe' : '';

execFileSync(
	'cargo',
	['build', '--release', '--locked', '-p', 'transcribe-helper', '--target', target],
	{
		cwd: 'src-tauri',
		stdio: 'inherit',
		env: { ...process.env, CARGO_TARGET_DIR: resolve(targetDir) }
	}
);
mkdirSync('src-tauri/binaries', { recursive: true });
const sidecar = `src-tauri/binaries/transcribe-helper-${target}${suffix}`;
copyFileSync(join(targetDir, target, 'release', `transcribe-helper${suffix}`), sidecar);
console.log(sidecar);
