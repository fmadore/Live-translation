import { fromStore, type Readable } from 'svelte/store';
import { locale, t } from './i18n';
import { captionLanguageError, type DemoLanguage } from './languages';
import { aiConsent, grantAiConsent, needsAiConsent } from './aiConsent';
import { buildDictationOptions } from './dictation';
import type { EngineBlocker } from './preflightController.svelte';
import { spokenLanguageFor } from './providers';
import { isRunning, options, sessionStartedAt, statusMessage } from './stores';
import type { Provider, StartOptions } from './types';

/** What a run is for: captions from the room, the bundled sample recording instead of live
 *  audio, or a quick dictation to the clipboard. */
export type RunKind = 'live' | 'rehearsal' | 'dictation';

/** What a launch reads from the rest of the page: the session it starts, and the readiness
 *  answers other controllers own. */
export interface LaunchPort {
	/** A browser preview has no core to start. */
	browserMode: boolean;
	/** The session controller's start and its busy flag. */
	start: (options: StartOptions) => Promise<boolean>;
	sessionBusy: Readable<boolean>;
	/** A meeting profile is being loaded into the setup. */
	profileBusy: () => boolean;
	/** What the chosen engine still needs — a key, a model — or null once it could start. */
	engineBlocker: () => EngineBlocker | null;
	/** The chosen application to capture is running, when the setup names one. */
	applicationReady: (options: StartOptions) => boolean;
	/** Called as a launch goes ahead, before the start: the capture-failure banner goes. */
	launching: () => void;
	/** Called when a quick dictation run begins (before start) and if starting fails.
	 *  `continued` when it picks up a dictation whose microphone was lost. */
	onDictateBegin?: (continued: boolean) => void;
	onDictateAbort?: () => void;
}

/** Start, Rehearse and the start shortcut: what keeps a session from starting, and the one
 *  launch path they share.
 *
 *  Everything it answers is a getter over stores and the port rather than a `$derived`, so it
 *  is always current when read — from the page's template, where reading it tracks the stores
 *  behind it, and from a plain test, where nothing is tracked.
 *
 *  Every public method is an arrow-function field, so a call site can hand one on bare
 *  (`onStart={launch.start}`) without losing `this`. */
export class LaunchController {
	readonly #port: LaunchPort;
	readonly #options = fromStore(options);
	readonly #running = fromStore(isRunning);
	readonly #startedAt = fromStore(sessionStartedAt);
	readonly #messages = fromStore(t);
	readonly #locale = fromStore(locale);
	readonly #agreed = fromStore(aiConsent);
	readonly #sessionBusy;
	#consentAnswer: ((send: boolean) => void) | null = null;

	constructor(port: LaunchPort) {
		this.#port = port;
		this.#sessionBusy = fromStore(port.sessionBusy);
	}

	/** What the last launch was for. It only ever reaches the backend as extra fields on the
	 *  start call: writing them into the options store would persist them, and the next launch
	 *  would silently rehearse instead of captioning the room.
	 *
	 *  Set by every launch and never reset, so what it shows is read only together with a
	 *  running session (`rehearsalRunning`, `dictationRunning`): nothing about how a run ends,
	 *  or about the Idle a start receives from the session it replaces, can take the
	 *  rehearsal's rail from it while it runs (review U1). */
	kind = $state<RunKind>('live');
	/** From a launch going ahead until its start call is settled, a failed one's cleanup
	 *  included, so nothing takes that moment for a run that ended by itself. */
	#starting = $state(false);

	/** The provider the operator is being asked about before audio first goes to it (App Review
	 *  Guideline 5.1.2(i); `aiConsent.ts`), or null. The page shows the question while it is
	 *  set; the launch waits on `answerConsent`, and nothing starts on Cancel or Escape. */
	consentAsk = $state<Provider | null>(null);

	/** The operator's answer to `consentAsk`. Yes is recorded for the provider's company. */
	answerConsent = (send: boolean): void => {
		const provider = this.consentAsk;
		const answer = this.#consentAnswer;
		this.consentAsk = null;
		this.#consentAnswer = null;
		if (send && provider) grantAiConsent(provider);
		answer?.(send);
	};

	/** Whether audio may go to `provider`: at once for an offline engine or a provider already
	 *  agreed to, otherwise the operator's answer. */
	#consent(provider: Provider): Promise<boolean> {
		if (!needsAiConsent(provider, this.#agreed.current)) return Promise.resolve(true);
		// A question already open is answered no: only one launch waits on the prompt.
		this.#consentAnswer?.(false);
		this.consentAsk = provider;
		return new Promise((resolve) => (this.#consentAnswer = resolve));
	}

	/** A run has begun but no source has reported yet (review U7). `start_session` can answer
	 *  before the first status, and until one arrives the run is open but not yet running: a
	 *  second press, or the shortcut, would restart it. Start stays busy for that moment, as it
	 *  is while the start call is in flight, so it also keeps the focus it holds until Stop
	 *  takes its place. */
	get opening(): boolean {
		return this.#starting || (this.#startedAt.current !== null && !this.#running.current);
	}

	get rehearsalRunning(): boolean {
		return this.kind === 'rehearsal' && this.#running.current;
	}

	get dictationRunning(): boolean {
		return this.kind === 'dictation' && this.#running.current;
	}

	/** Which language the sample recording should be spoken in. Translation rehearses on the
	 *  language the room is *not* reading, so the operator sees real translation rather than a
	 *  passthrough. Subtitles rehearse in the spoken language the engine is told to expect, as
	 *  the rail's "Room reads" shows it: French when that is French, English otherwise,
	 *  automatic detection included. The built-in demonstration (`ondevice`) speaks its caption
	 *  language and already owns a sample timeline, so it has no rehearsal. */
	get fixtureLanguage(): DemoLanguage {
		const setup = this.#options.current;
		if (setup.mode === 'translate') return setup.targetLanguage === 'en' ? 'fr' : 'en';
		if (setup.provider === 'ondevice') return setup.targetLanguage === 'fr' ? 'fr' : 'en';
		return spokenLanguageFor(setup.provider, setup.spokenLanguage, setup.whisperModel) === 'fr'
			? 'fr'
			: 'en';
	}

	/** Why a caption language of the setup blocks Start, or empty. Either caption language can
	 *  be one the engine does not offer — the second one too, after an engine change. */
	get languageError(): string {
		return captionLanguageError(
			this.#options.current,
			this.#messages.current,
			this.#locale.current
		);
	}

	/** Everything that keeps a session from starting, in one place. Start, Rehearse and the
	 *  Ctrl+Shift+Space shortcut all read it, so they cannot drift apart again — Rehearse once
	 *  stayed enabled while a profile was loading. */
	get blockers() {
		return {
			busy:
				this.#port.browserMode ||
				this.#port.profileBusy() ||
				this.#sessionBusy.current ||
				this.#running.current ||
				this.opening,
			language: this.languageError,
			engine: this.#port.engineBlocker(),
			// Only a live start opens the chosen application; a rehearsal plays the bundled
			// sample.
			application: !this.#port.applicationReady(this.#options.current)
		};
	}

	/** What Start is waiting for, said in a few words beside it, or empty. The button itself is
	 *  disabled and cannot say, and the row that does may be scrolled out of view. Silent while
	 *  an answer is on its way and in a browser preview, where nothing the operator does helps. */
	get startReason(): string {
		const { busy, language, engine, application } = this.blockers;
		const words = this.#messages.current.preflight.blocked;
		if (busy || engine === 'checking') return '';
		if (engine) return words[engine];
		if (language) return words.language;
		return application ? words.application : '';
	}

	get canStart(): boolean {
		const b = this.blockers;
		return !b.busy && !b.language && !b.engine && !b.application;
	}

	get canRehearse(): boolean {
		const b = this.blockers;
		return !b.busy && !b.language && !b.engine && this.#options.current.provider !== 'ondevice';
	}

	/** Quick dictation uses the microphone directly (never an application), so an unstarted
	 *  capture application does not block it. Needs a real speech engine, not the demo. */
	get canDictate(): boolean {
		const b = this.blockers;
		return !b.busy && !b.language && !b.engine && this.#options.current.provider !== 'ondevice';
	}

	/** Start and Rehearse share one launch path; a rehearsal differs only by the extra field.
	 *  The buttons are already disabled for every blocker. The shortcut is not, so the two
	 *  blockers an operator can act on from here say why rather than doing nothing — worded
	 *  where the status line shows them, so a change of interface language re-words them too. */
	launch = async (rehearsal?: DemoLanguage): Promise<void> => {
		const blockers = this.blockers;
		if (rehearsal === undefined ? !this.canStart : !this.canRehearse) {
			if (blockers.busy || blockers.engine) return;
			const setup = this.#options.current;
			if (blockers.language) statusMessage.set((m, tag) => captionLanguageError(setup, m, tag));
			else if (rehearsal === undefined) statusMessage.set((m) => m.applications.missing);
			return;
		}
		await this.#run(rehearsal === undefined ? 'live' : 'rehearsal', (setup) =>
			rehearsal === undefined ? setup : { ...setup, rehearsal }
		);
	};

	/** Start a microphone-only quick dictation that copies to the clipboard on Stop. */
	dictate = async (): Promise<void> => {
		const blockers = this.blockers;
		if (!this.canDictate) {
			if (blockers.busy || blockers.engine) return;
			const setup = this.#options.current;
			if (blockers.language) statusMessage.set((m, tag) => captionLanguageError(setup, m, tag));
			return;
		}
		await this.#run('dictation', buildDictationOptions);
	};

	/** Start the last run again with `setup`, after a capture device was lost: a dictation
	 *  comes back as a dictation. A rehearsal has no device to lose. */
	relaunch = (setup: StartOptions): Promise<void> =>
		this.kind === 'dictation'
			? this.#run('dictation', () => buildDictationOptions(setup), true)
			: this.#run('live', () => setup);

	/** The one way a run starts. `build` is given the setup once the operator has agreed to the
	 *  provider: a rehearsal and a dictation send audio to it too, so they ask as well. */
	async #run(kind: RunKind, build: (setup: StartOptions) => StartOptions, continued = false) {
		if (!(await this.#consent(this.#options.current.provider))) return;
		this.#starting = true;
		try {
			this.kind = kind;
			this.#port.launching();
			if (kind === 'dictation') this.#port.onDictateBegin?.(continued);
			const started = await this.#port.start(build(this.#options.current));
			if (!started && kind === 'dictation') this.#port.onDictateAbort?.();
		} finally {
			this.#starting = false;
		}
	}

	start = (): Promise<void> => this.launch();
	rehearse = (): Promise<void> => this.launch(this.fixtureLanguage);
}

export function createLaunchController(port: LaunchPort): LaunchController {
	return new LaunchController(port);
}
