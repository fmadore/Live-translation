// Builds the Hexagon NPU helper (src-tauri/whisper-npu) for Windows ARM64 and stages the pinned
// ONNX Runtime and Qualcomm QNN runtime files into src-tauri/npu-runtime/ for the ARM64 MSIX
// package (see docs/local-engines.md#hexagon-npu).
//
//   node scripts/build-whisper-npu.mjs aarch64-pc-windows-msvc
//
// Uses Node built-ins only (no npm install required) and verifies every downloaded wheel and
// extracted runtime binary against its pinned SHA-256 digest.

import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { inflateRawSync } from 'node:zlib';

const target = process.argv[2];
if (target !== 'aarch64-pc-windows-msvc') {
	console.error('Usage: node scripts/build-whisper-npu.mjs aarch64-pc-windows-msvc');
	process.exit(1);
}

/** Pinned Windows ARM64 PyPI wheels and the exact files extracted from each. */
const WHEELS = [
	{
		name: 'onnxruntime-1.30.0-cp313-cp313-win_arm64.whl',
		url: 'https://files.pythonhosted.org/packages/11/2f/ef00b45b911e7f2115273a24ed1b43e73c8c6c9ec17f9bfa13f8492581f8/onnxruntime-1.30.0-cp313-cp313-win_arm64.whl',
		sha256: 'c389b6887fc95e0fcb80e89b156bc2cb18e662c29df55e9326fe64140e7d7b4f',
		files: [
			{
				entry: 'onnxruntime/capi/onnxruntime.dll',
				out: 'onnxruntime.dll',
				sha256: '88b5fdd5f1ea2030803a0c431a27c1da9acc19ec8aafcd35e829a57f4cb9d639'
			},
			{
				entry: 'onnxruntime/capi/onnxruntime_providers_shared.dll',
				out: 'onnxruntime_providers_shared.dll',
				sha256: '857b6da3ed172ed782281acaf1a4ae0e978ebb969a680ab04b03126262a2c6e5'
			},
			{ entry: 'onnxruntime/LICENSE', out: 'onnxruntime-LICENSE.txt' },
			{ entry: 'onnxruntime/ThirdPartyNotices.txt', out: 'onnxruntime-ThirdPartyNotices.txt' }
		]
	},
	{
		name: 'onnxruntime_qnn-2.7.0-cp313-cp313-win_arm64.whl',
		url: 'https://files.pythonhosted.org/packages/88/74/97e08eba0a2ac3704840a25f3a74a0c000902e1c57713d188c84651faf9f/onnxruntime_qnn-2.7.0-cp313-cp313-win_arm64.whl',
		sha256: 'da52c20c0934b2e35b7197ce17333687296da0f11f1f9a60e39858d5a662ea8e',
		files: [
			{
				entry: 'onnxruntime_qnn/onnxruntime_providers_qnn.dll',
				out: 'onnxruntime_providers_qnn.dll',
				sha256: 'de9f4dcb3d165f4b0235485398de7083a82c4858b52a7418ccaee5814fb1bd4b'
			},
			{
				entry: 'onnxruntime_qnn/QnnHtp.dll',
				out: 'QnnHtp.dll',
				sha256: 'b12363877c1b7d0355467f4f16092b21a8ca0b9f5871a71459b5590378699450'
			},
			{
				entry: 'onnxruntime_qnn/QnnSystem.dll',
				out: 'QnnSystem.dll',
				sha256: '836d9ae9b46f1c217727d6d1c812297b13d2ed1b738de99455a4c742316e74a9'
			},
			{
				entry: 'onnxruntime_qnn/QnnHtpV73Stub.dll',
				out: 'QnnHtpV73Stub.dll',
				sha256: '2c1ac50b3d799949e402f40ba7246805877ddd0cbd8f924970c4682cf537f76a'
			},
			{
				entry: 'onnxruntime_qnn/libQnnHtpV73Skel.so',
				out: 'libQnnHtpV73Skel.so',
				sha256: '4b53a5499d70459814079722dc4b57ba0bd23b915d50b89cdee99266a0624a28'
			},
			{
				entry: 'onnxruntime_qnn/libqnnhtpv73.cat',
				out: 'libqnnhtpv73.cat',
				sha256: 'c275fd4293f3d81493b7d23ec546954d77245b6ac96a1be9ee91d19ef9186a8b'
			},
			{ entry: 'onnxruntime_qnn/LICENSE', out: 'onnxruntime-qnn-LICENSE.txt' },
			{
				entry: 'onnxruntime_qnn/ThirdPartyNotices.txt',
				out: 'onnxruntime-qnn-ThirdPartyNotices.txt'
			},
			{ entry: 'onnxruntime_qnn/Qualcomm_LICENSE.pdf', out: 'Qualcomm_LICENSE.pdf' }
		]
	}
];

function sha256Of(buffer) {
	return createHash('sha256').update(buffer).digest('hex');
}

/** Read the ZIP central directory of a wheel buffer and return a map of entry name -> bytes. */
function extractFromZip(zip, wanted) {
	const wantedSet = new Set(wanted);
	let eocd = -1;
	const minOffset = Math.max(0, zip.length - 65557);
	for (let pos = zip.length - 22; pos >= minOffset; pos -= 1) {
		if (
			zip.readUInt32LE(pos) === 0x06054b50 &&
			zip.readUInt16LE(pos + 20) === zip.length - pos - 22
		) {
			eocd = pos;
			break;
		}
	}
	if (eocd < 0) throw new Error('Invalid wheel archive: end-of-central-directory not found');

	const entryCount = zip.readUInt16LE(eocd + 10);
	const cdOffset = zip.readUInt32LE(eocd + 16);
	const extracted = new Map();

	let cursor = cdOffset;
	for (let i = 0; i < entryCount; i += 1) {
		if (zip.readUInt32LE(cursor) !== 0x02014b50) {
			throw new Error('Invalid wheel archive: central directory header mismatch');
		}
		const method = zip.readUInt16LE(cursor + 10);
		const compSize = zip.readUInt32LE(cursor + 20);
		const uncompSize = zip.readUInt32LE(cursor + 24);
		const nameLen = zip.readUInt16LE(cursor + 28);
		const extraLen = zip.readUInt16LE(cursor + 30);
		const commentLen = zip.readUInt16LE(cursor + 32);
		const localOffset = zip.readUInt32LE(cursor + 42);
		const name = zip.subarray(cursor + 46, cursor + 46 + nameLen).toString('utf8');
		cursor += 46 + nameLen + extraLen + commentLen;

		if (!wantedSet.has(name)) continue;
		if (zip.readUInt32LE(localOffset) !== 0x04034b50) {
			throw new Error(`Invalid wheel archive: local header mismatch for ${name}`);
		}
		const localNameLen = zip.readUInt16LE(localOffset + 26);
		const localExtraLen = zip.readUInt16LE(localOffset + 28);
		const dataStart = localOffset + 30 + localNameLen + localExtraLen;
		const compressed = zip.subarray(dataStart, dataStart + compSize);
		let data;
		if (method === 0) {
			data = Buffer.from(compressed);
		} else if (method === 8) {
			data = inflateRawSync(compressed);
		} else {
			throw new Error(`Unsupported ZIP compression method ${method} for ${name}`);
		}
		if (data.length !== uncompSize) {
			throw new Error(`Size mismatch extracting ${name}: ${data.length} vs ${uncompSize}`);
		}
		extracted.set(name, data);
	}
	return extracted;
}

async function fetchWheel(wheel, cacheDir) {
	const cached = join(cacheDir, wheel.name);
	if (existsSync(cached)) {
		const buf = readFileSync(cached);
		if (sha256Of(buf) === wheel.sha256) {
			return buf;
		}
	}
	console.log(`Downloading ${wheel.name}...`);
	const response = await fetch(wheel.url);
	if (!response.ok) {
		throw new Error(`Failed to download ${wheel.url}: HTTP ${response.status}`);
	}
	const buf = Buffer.from(await response.arrayBuffer());
	const digest = sha256Of(buf);
	if (digest !== wheel.sha256) {
		throw new Error(`SHA-256 mismatch for ${wheel.name}: expected ${wheel.sha256}, got ${digest}`);
	}
	mkdirSync(cacheDir, { recursive: true });
	writeFileSync(cached, buf);
	return buf;
}

function runtimeAlreadyStaged(runtimeDir) {
	return WHEELS.every((wheel) =>
		wheel.files.every((file) => {
			const path = join(runtimeDir, file.out);
			if (!existsSync(path)) return false;
			if (!file.sha256) return true;
			return sha256Of(readFileSync(path)) === file.sha256;
		})
	);
}

// 1. Build whisper-npu.exe for Windows ARM64.
const targetDir = process.env.WHISPER_NPU_TARGET_DIR ?? join('src-tauri', 'target');
execFileSync('cargo', ['build', '--release', '--locked', '-p', 'whisper-npu', '--target', target], {
	cwd: 'src-tauri',
	stdio: 'inherit',
	env: { ...process.env, CARGO_TARGET_DIR: resolve(targetDir) }
});
mkdirSync('src-tauri/binaries', { recursive: true });
const sidecar = `src-tauri/binaries/whisper-npu-${target}.exe`;
copyFileSync(join(targetDir, target, 'release', 'whisper-npu.exe'), sidecar);
console.log(sidecar);

// 2. Stage the pinned ONNX Runtime + Qualcomm QNN runtime DLLs, HTP skel, and catalogue.
const runtimeDir = 'src-tauri/npu-runtime';
mkdirSync(runtimeDir, { recursive: true });
if (runtimeAlreadyStaged(runtimeDir)) {
	console.log(`${runtimeDir} already staged and verified.`);
} else {
	const cacheDir = join(process.env.RUNNER_TEMP ?? tmpdir(), 'live-translation-npu-wheels');
	for (const wheel of WHEELS) {
		const zip = await fetchWheel(wheel, cacheDir);
		const extracted = extractFromZip(
			zip,
			wheel.files.map((f) => f.entry)
		);
		for (const file of wheel.files) {
			const data = extracted.get(file.entry);
			if (!data) {
				throw new Error(`${wheel.name} is missing ${file.entry}`);
			}
			if (file.sha256) {
				const digest = sha256Of(data);
				if (digest !== file.sha256) {
					throw new Error(
						`SHA-256 mismatch for ${file.out}: expected ${file.sha256}, got ${digest}`
					);
				}
			}
			writeFileSync(join(runtimeDir, file.out), data);
		}
	}
	console.log(`Staged ${runtimeDir} (${WHEELS.reduce((n, w) => n + w.files.length, 0)} files).`);
}
