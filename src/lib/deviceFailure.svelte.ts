// A capture device that failed mid-session, and the operator's ways back: start again on the
// same device, fall back to the Windows default, or pick the captured application again once
// its process has gone.

import { get } from 'svelte/store';
import { isAppError, type AppError } from './errors';
import { isRunning, options } from './stores';
import type { Origin, SettingsPage, StartOptions, StatusUpdate } from './types';

// Every id `source_failure` in `session/capture.rs` can report, with the source it belongs to
// when the status carries no origin, and the page of the system's settings its sentence sends
// the operator to. `deviceFailure.test.ts` reads the Rust to keep this whole.
const CAPTURE_FAILURES: Record<string, { origin: Origin; settings?: SettingsPage }> = {
	'error.micCapture': { origin: 'microphone', settings: 'microphone' },
	'error.micStream': { origin: 'microphone', settings: 'sound' },
	'error.micNone': { origin: 'microphone', settings: 'sound' },
	'error.systemCapture': { origin: 'system', settings: 'systemAudio' },
	'error.applicationClosed': { origin: 'system' },
	'error.outputDisconnected': { origin: 'system', settings: 'sound' }
};

function captureFailure(message: unknown) {
	return isAppError(message) && Object.hasOwn(CAPTURE_FAILURES, message.id)
		? CAPTURE_FAILURES[message.id]
		: undefined;
}

/** Where in the system's settings `message`'s failure is put right, if anywhere. */
export const captureSettings = (message: unknown) => captureFailure(message)?.settings;

/** The source a status reports as having lost its capture device, or null. A status without
 *  an origin is attributed by its error id. */
export function failedSource(status: StatusUpdate): Origin | null {
	const failure = status.state === 'error' ? captureFailure(status.message) : undefined;
	return failure ? (status.origin ?? failure.origin) : null;
}

export interface DeviceFailureDeps {
	stop: () => Promise<unknown>;
	start: (options: StartOptions) => Promise<unknown>;
	/** Re-list capturable applications after the chosen one has gone. */
	refreshApplications: () => Promise<unknown>;
}

export function createDeviceFailure({ stop, start, refreshApplications }: DeviceFailureDeps) {
	let failed = $state<Origin | null>(null);
	let reason = $state.raw<AppError | null>(null);
	let retrying = $state(false);

	function noteStatus(status: StatusUpdate) {
		const origin = failedSource(status);
		if (!origin) return;
		failed = origin;
		reason = status.message as AppError;
	}

	function clear() {
		failed = null;
		reason = null;
	}

	/** Start again, on the same device or (`fallback`) on the Windows default. */
	async function retry(fallback: boolean) {
		if (!failed || retrying) return;
		retrying = true;
		const affected = failed;
		// Snapshot before stopping: idle validation must not change an explicit Retry into an
		// implicit fallback if the chosen endpoint is still absent.
		const selected = { ...get(options) };
		try {
			await stop();
			if (get(isRunning)) return;
			if (fallback) {
				if (affected === 'microphone') {
					selected.micDeviceId = null;
					selected.micDeviceName = null;
				} else selected.systemDeviceId = null;
			}
			options.set(selected);
			clear();
			await start(selected);
		} finally {
			retrying = false;
		}
	}

	/** The captured application has exited: stop, keep capture scoped to an application, and
	 *  ask for it again rather than widening to the whole output device. */
	async function reselectApplication() {
		await stop();
		if (get(isRunning)) return;
		clear();
		options.update((current) => ({
			...current,
			systemCapture: { kind: 'application', process: null }
		}));
		await refreshApplications();
	}

	return {
		get failed() {
			return failed;
		},
		/** What the core said of it: what the status line shows too, until something else does. */
		get reason() {
			return reason;
		},
		get retrying() {
			return retrying;
		},
		noteStatus,
		clear,
		retry,
		reselectApplication
	};
}
