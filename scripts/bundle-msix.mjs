// Builds the Microsoft Store package for one architecture with @choochmeque/tauri-windows-bundle,
// with the Vulkan and Cohere helpers inside (see docs/packaging-msix.md).
//
//   node scripts/bundle-msix.mjs x64|arm64      (npm run bundle:msix:x64 / bundle:msix:arm64)
//
// The bundler reads tauri.conf.json and tauri.windows.conf.json only, and `tauri build` merges the
// latter on Windows by itself, so the release-only configuration (tauri.vulkan.conf.json: the
// helpers as sidecars) is laid in as tauri.windows.conf.json for the build and removed afterwards:
// an ordinary build, CI's tests or `tauri dev` must not need the helpers built. Build them first:
// `node scripts/build-whisper-vulkan.mjs <target>` and
// `node scripts/build-transcribe-helper.mjs <target>`. The same pattern as Kalamu's script.

import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, rmSync } from 'node:fs';

const arch = process.argv[2];
if (arch !== 'x64' && arch !== 'arm64') {
	console.error('Usage: node scripts/bundle-msix.mjs x64|arm64');
	process.exit(1);
}

const target = arch === 'x64' ? 'x86_64-pc-windows-msvc' : 'aarch64-pc-windows-msvc';
const requiredHelpers = [
	['whisper-vulkan', 'build-whisper-vulkan.mjs'],
	['transcribe-helper', 'build-transcribe-helper.mjs']
];
if (arch === 'arm64') {
	requiredHelpers.push(['whisper-npu', 'build-whisper-npu.mjs']);
}
for (const [helper, script] of requiredHelpers) {
	if (!existsSync(`src-tauri/binaries/${helper}-${target}.exe`)) {
		console.error(
			`The ${helper} helper is missing: run \`node scripts/${script} ${target}\` first.`
		);
		process.exit(1);
	}
}
if (arch === 'arm64') {
	for (const file of [
		'onnxruntime.dll',
		'onnxruntime_providers_shared.dll',
		'onnxruntime_providers_qnn.dll',
		'QnnHtp.dll',
		'QnnSystem.dll',
		'QnnHtpV73Stub.dll',
		'libQnnHtpV73Skel.so',
		'libqnnhtpv73.cat',
		'onnxruntime-LICENSE.txt',
		'onnxruntime-ThirdPartyNotices.txt',
		'onnxruntime-qnn-LICENSE.txt',
		'onnxruntime-qnn-ThirdPartyNotices.txt',
		'Qualcomm_LICENSE.pdf'
	]) {
		if (!existsSync(`src-tauri/npu-runtime/${file}`)) {
			console.error(
				`The NPU runtime file ${file} is missing: run \`node scripts/build-whisper-npu.mjs ${target}\` first.`
			);
			process.exit(1);
		}
	}
}

const windows = 'src-tauri/tauri.windows.conf.json';
copyFileSync(
	arch === 'arm64' ? 'src-tauri/tauri.arm64.conf.json' : 'src-tauri/tauri.vulkan.conf.json',
	windows
);
try {
	execFileSync(
		process.execPath,
		[
			'node_modules/@choochmeque/tauri-windows-bundle/dist/cli.js',
			'build',
			'--arch',
			arch,
			'--runner',
			'npm'
		],
		{ stdio: 'inherit' }
	);
} finally {
	rmSync(windows, { force: true });
}
