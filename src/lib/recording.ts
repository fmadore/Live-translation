// Pure helpers for transcribing a recording: the options its run starts with, and how long what
// is left will take.

import { spokenLanguageFor } from './providers';
import { WHISPER_MODELS, whisperModelTranslates } from './types';
import type { Recording, StartOptions, WhisperModelId, WhisperModelInfo } from './types';

/** What the operator chooses for a recording. It is transcribed on this computer whatever engine
 *  the setup names, so it has a model and a language of its own and leaves the setup alone. */
export interface RecordingChoice {
	model: WhisperModelId;
	/** Null to detect it. */
	spokenLanguage: string | null;
	/** Into English, by the models that can. */
	translate: boolean;
}

/** What the dialog first proposes: the setup's model where it is downloaded, else the most
 *  accurate one that is, as nobody is waiting to read this; and the setup's language. */
export function proposedChoice(
	setup: StartOptions,
	models: readonly WhisperModelInfo[]
): RecordingChoice {
	const chosen = setup.whisperModel ?? 'base';
	const ready = WHISPER_MODELS.filter((id) => models.some((m) => m.id === id && m.installed));
	return {
		model: ready.includes(chosen) ? chosen : (ready.at(-1) ?? chosen),
		spokenLanguage: setup.spokenLanguage ?? null,
		translate: setup.provider === 'whisper-translate'
	};
}

/** The options for `recording`'s run. The setup's names and terms go with it. */
export function buildRecordingOptions(
	setup: StartOptions,
	recording: Recording,
	choice: RecordingChoice
): StartOptions {
	const { rehearsal: _rehearsal, ...rest } = setup;
	void _rehearsal;
	const translate = choice.translate && whisperModelTranslates(choice.model);
	return {
		...rest,
		source: 'system',
		mode: translate ? 'translate' : 'transcribe',
		provider: translate ? 'whisper-translate' : 'whisper',
		targetLanguage: translate ? 'en' : setup.targetLanguage,
		secondTargetLanguage: null,
		whisperModel: choice.model,
		spokenLanguage: spokenLanguageFor('whisper', choice.spokenLanguage, choice.model),
		dropMicEcho: false,
		recording
	};
}

/** Where the transcript had got to in the recording, in milliseconds, and when. */
interface Mark {
	reachedMs: number;
	at: number;
}

/** Works out how long the rest of a recording will take from how fast it has gone so far. The model
 *  loads first and a pause stops it, so it counts from the first report after either. */
export function createEstimate(durationMs: number) {
	let from: Mark | null = null;
	let latest: Mark | null = null;
	return {
		/** The transcript has got to `reachedMs`, at `at`. */
		note(reachedMs: number, at: number) {
			if (reachedMs <= (latest?.reachedMs ?? 0)) return;
			latest = { reachedMs, at };
			from ??= latest;
		},
		/** The run was paused. */
		interrupt() {
			from = null;
		},
		/** The rest, in milliseconds as of the latest mark, or null while it is too soon to say. */
		get leftMs(): number | null {
			if (!from || !latest || latest.at <= from.at) return null;
			const speed = (latest.reachedMs - from.reachedMs) / (latest.at - from.at);
			return Math.max(0, durationMs - latest.reachedMs) / speed;
		}
	};
}
