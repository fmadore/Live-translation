// "Test this computer": how fast each downloaded model is here, and which of them keeps up with
// live speech. The core times one model at a time on a recording that comes with the app
// (`src-tauri/src/whisper/speed.rs`); what the times mean for a session is worked out here. The
// results last until the app closes. Only the number of threads is kept, for every later session.

import { get, writable } from 'svelte/store';
import { asStatus } from './errors';
import { persistedWith, readStored, removeStored, writeStored } from './persisted';
import { options, statusMessage, whisperModels } from './stores';
import { api } from './tauri';
import { BEST_FIRST, WHISPER_MODELS, whisperModelKnows, whisperModelTranslates } from './types';
import type { ModelSpeed, StartOptions, Timed, WhisperModelId, WhisperModelInfo } from './types';
import { refreshWhisperModels } from './whisperDownload';

export type Speeds = Partial<Record<WhisperModelId, ModelSpeed>>;

/** The models tested since the app opened, each as the last test found it. */
export const modelSpeeds = writable<Speeds>({});

/** The model being tested, which one of how many it is, and whether the operator has stopped it: it
 *  can go on for a while, since a model cannot be stopped as it reads. Null while none is. */
export const modelTest = writable<{
	model: WhisperModelId;
	n: number;
	of: number;
	stopping: boolean;
} | null>(null);

/** Whether the last test was to try the graphics processor. */
export const graphicsTried = writable(false);

const THREADS_KEY = 'whisper.threads';

/** The most threads a local model decodes with, once a test has found the best number for this
 *  computer; null leaves it to the core. Not part of the setup, which profiles save. */
export const whisperThreads = persistedWith<number | null>(
	() => {
		const threads = Number(readStored(THREADS_KEY));
		return Number.isInteger(threads) && threads > 0 && threads < 256 ? threads : null;
	},
	(threads) => (threads ? writeStored(THREADS_KEY, String(threads)) : removeStored(THREADS_KEY))
);

/** Test every downloaded model, from the quickest to the slowest, until one is stopped: by
 *  {@link stopComputerTest}, or by the core because a session starts. */
export async function testComputer(): Promise<void> {
	if (get(modelTest)) return;
	const setup = get(options);
	const installed = WHISPER_MODELS.filter((id) =>
		get(whisperModels).some((m) => m.id === id && m.installed)
	);
	const graphics = setup.whisperGpu !== false;
	graphicsTried.set(graphics);
	statusMessage.set('');
	// Found with the first model that is quick enough to try several, and used for the others.
	let threads: number | null = null;
	try {
		for (const [i, model] of installed.entries()) {
			// Stopped just as the model before was done.
			if (get(modelTest)?.stopping) return;
			modelTest.set({ model, n: i + 1, of: installed.length, stopping: false });
			try {
				const speed = await api.testWhisperModel(model, graphics, !setup.spokenLanguage, threads);
				if (!speed) return;
				modelSpeeds.update((speeds) => ({ ...speeds, [model]: speed }));
				if (speed.threads && speed.threads !== threads) {
					threads = speed.threads;
					whisperThreads.set(threads);
				}
			} catch (error) {
				// One that does not load says nothing about the others.
				statusMessage.set(asStatus(error));
			}
		}
	} finally {
		modelTest.set(null);
		// The core counted each as in use while it was tested.
		void refreshWhisperModels();
	}
}

export async function stopComputerTest(): Promise<void> {
	modelTest.update((test) => test && { ...test, stopping: true });
	await api.stopWhisperTest();
}

/** The time a model takes for a second of audio, in seconds; endless for one that was not done
 *  with the first window. */
const pace = ({ audioMs, tookMs }: Timed): number => (audioMs ? tookMs / audioMs : Infinity);

/** How the graphics processor did with this model, and whether the model is best run `on` it: not
 *  when it is slower than the processor, or fails, or computes wrongly. Null when it was not tried. */
export const graphicsVerdict = ({ processor, graphics }: ModelSpeed) =>
	graphics && {
		outcome: graphics.outcome,
		npu: graphics.npu === true,
		/** How many times as fast as the processor: endless when only the processor was not done
		 *  with the first window in time, and not a number when neither was. */
		times: pace(processor) / pace(graphics.timed),
		on: graphics.outcome === 'right' && pace(graphics.timed) < pace(processor)
	};

/** The time this model takes for a second of audio with the better of the two processors. */
export const paceOf = (speed: ModelSpeed): number =>
	pace(graphicsVerdict(speed)?.on ? speed.graphics!.timed : speed.processor);

/** A model follows a speaker when it is done in half the time the words took. The other half is for
 *  someone who speaks faster and pauses more often than the recording, for the words shown before a
 *  sentence is over, and for the programs of the meeting. */
const KEEPS_UP = 0.5;
/** A recording is done by the time it would have been listened to. */
const WORTH_THE_WAIT = 1;

/** How many live sources at once this model follows: two, one or none. */
export const sourcesFollowed = (speed: ModelSpeed): 0 | 1 | 2 => {
	const pace = paceOf(speed);
	return 2 * pace <= KEEPS_UP ? 2 : pace <= KEEPS_UP ? 1 : 0;
};

/** The time each model takes on a processor, Tiny's being 1: as measured with this test on four
 *  x64 cores (`experiments/whisper-speed/README.md`). */
const RELATIVE_COST: Record<WhisperModelId, number> = {
	tiny: 1,
	base: 1.9,
	small: 7,
	turbo: 33,
	'cohere-nano': 0.8,
	cohere: 1.9
};
/** An estimate from another model's time can be this much too low. */
const MARGIN = 1.5;

export interface Advice {
	/** The most accurate tested model that keeps up with the setup's live sources, if one does. */
	live: WhisperModelId | null;
	/** The same for a recording, which can wait. */
	recordings: WhisperModelId | null;
	/** A more accurate one than `live` that is not downloaded, and would probably keep up too. */
	worthTrying: WhisperModelInfo | null;
}

/** Which model to use, by what the tests found, for the setup's task, language and sources. */
export function advise(
	speeds: Speeds,
	setup: StartOptions,
	models: readonly WhisperModelInfo[]
): Advice {
	const fits = (id: WhisperModelId) =>
		(setup.mode !== 'translate' || whisperModelTranslates(id)) &&
		whisperModelKnows(id, setup.spokenLanguage);
	const candidates = BEST_FIRST.filter(fits);
	const enough = KEEPS_UP / (setup.source === 'both' ? 2 : 1);
	const best = (limit: number) =>
		candidates.find((id) => speeds[id] && paceOf(speeds[id]) <= limit) ?? null;
	const live = best(enough);

	// From the time of each tested model on the processor, which every model can use.
	const unit = Math.min(
		...WHISPER_MODELS.flatMap((id) =>
			speeds[id] ? [pace(speeds[id].processor) / RELATIVE_COST[id]] : []
		)
	);
	const better = live ? candidates.slice(0, candidates.indexOf(live)) : candidates;
	const worthTrying = better
		.map((id) => models.find((m) => m.id === id && !m.installed))
		.find((m) => m && unit * RELATIVE_COST[m.id] * MARGIN <= enough);
	return { live, recordings: best(WORTH_THE_WAIT), worthTrying: worthTrying ?? null };
}
