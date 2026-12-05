// Builds the Vulkan helper (src-tauri/whisper-vulkan) for one target and puts it where a release
// build looks for it: src-tauri/binaries/whisper-vulkan-<target>[.exe], the sidecar
// tauri.vulkan.conf.json declares (see docs/local-whisper.md#graphics-processor).
//
//   node scripts/build-whisper-vulkan.mjs x86_64-pc-windows-msvc|aarch64-pc-windows-msvc
//   node scripts/build-whisper-vulkan.mjs x86_64-unknown-linux-gnu|aarch64-unknown-linux-gnu
//
// On Windows it needs LunarG's Vulkan SDK (VULKAN_SDK set, its Bin on PATH for the shader
// compiler) and the same Clang setup as the app's own Whisper build. On Linux, the
// distribution's Vulkan headers and glslc (libvulkan-dev and glslc on Debian and Ubuntu).

import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { join, parse, resolve } from 'node:path';

const target = process.argv[2];
const windowsTargets = ['x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc'];
const linuxTargets = ['x86_64-unknown-linux-gnu', 'aarch64-unknown-linux-gnu'];
const windows = windowsTargets.includes(target);
if (!windows && !linuxTargets.includes(target)) {
	console.error(
		`Usage: node scripts/build-whisper-vulkan.mjs ${[...windowsTargets, ...linuxTargets].join('|')}`
	);
	process.exit(1);
}
if (windows && !process.env.VULKAN_SDK) {
	console.error('VULKAN_SDK is not set: install LunarG’s Vulkan SDK first.');
	process.exit(1);
}

// On Windows a short target folder: ggml configures its Vulkan shader generator as a nested CMake
// project deep inside Cargo's build folder, and under src-tauri/target its paths pass Windows'
// 260-character limit (rc.exe then cannot write its files). The runner's temporary folder on CI,
// otherwise a folder at the root of the drive. Linux has no such limit, so the helper builds in
// src-tauri/target. WHISPER_VULKAN_TARGET_DIR chooses another on either.
const targetDir =
	process.env.WHISPER_VULKAN_TARGET_DIR ??
	(!windows
		? join('src-tauri', 'target')
		: process.env.RUNNER_TEMP
			? join(process.env.RUNNER_TEMP, 'wv')
			: join(parse(process.cwd()).root, 'wv'));
const suffix = windows ? '.exe' : '';

execFileSync(
	'cargo',
	['build', '--release', '--locked', '-p', 'whisper-vulkan', '--target', target],
	{
		cwd: 'src-tauri',
		stdio: 'inherit',
		env: { ...process.env, CARGO_TARGET_DIR: resolve(targetDir) }
	}
);
mkdirSync('src-tauri/binaries', { recursive: true });
const sidecar = `src-tauri/binaries/whisper-vulkan-${target}${suffix}`;
copyFileSync(join(targetDir, target, 'release', `whisper-vulkan${suffix}`), sidecar);
console.log(sidecar);
