import { fromStore, type Readable } from 'svelte/store';
import { locale, t } from './i18n';
import { captionLanguageError, type DemoLanguage } from './languages';
import { aiConsent, grantAiConsent, needsAiConsent } from './aiConsent';
import { buildDictationOptions } from './dictation';
import { spokenLanguageFor } from './providers';
import { isRunning, options, sessionStartedAt, statusMessage } from './stores';
import type { Provider, StartOptions } from './types';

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
	/** The chosen engine could start: a key, an installed model, or the demo's readiness. */
	engineReady: () => boolean;
	/** The chosen application to capture is running, when the setup names one. */
	applicationReady: (options: StartOptions) => boolean;
	/** Called as a launch goes ahead, before the start: the capture-failure banner goes. */
	launching: () => void;
	/** Called when a quick dictation run begins (before start) and if starting fails. */
	onDictateBegin?: () => void;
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

	/** Whether the last launch was a rehearsal — a session fed by the bundled sample recording
	 *  instead of live audio. It only ever reaches the backend as one extra field on the start
	 *  call: writing it into the options store would persist it, and the next launch would
	 *  silently rehearse instead of captioning the room.
	 *
	 *  Set by every launch and never reset, so it is read only together with a running
	 *  session (`rehearsalRunning`): nothing about how a run ends, or about the Idle a start
	 *  receives from the session it replaces, can take the rehearsal's rail from it while it
	 *  runs (review U1). */
	rehearsing = $state(false);
	/** Whether the last launch was a quick dictation to clipboard (`buildDictationOptions`). */
	dictating = $state(false);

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
		return this.#startedAt.current !== null && !this.#running.current;
	}

	get rehearsalRunning(): boolean {
		return this.rehearsing && this.#running.current;
	}

	get dictationRunning(): boolean {
		return this.dictating && this.#running.current;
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
			engine: !this.#port.engineReady(),
			// Only a live start opens the chosen application; a rehearsal plays the bundled
			// sample.
			application: !this.#port.applicationReady(this.#options.current)
		};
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
		// A rehearsal sends the sample recording to the same provider, so it asks too.
		if (!(await this.#consent(this.#options.current.provider))) return;
		this.rehearsing = rehearsal !== undefined;
		this.dictating = false;
		this.#port.launching();
		const setup = this.#options.current;
		await this.#port.start(rehearsal === undefined ? setup : { ...setup, rehearsal });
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
		if (!(await this.#consent(this.#options.current.provider))) return;
		this.rehearsing = false;
		this.dictating = true;
		this.#port.launching();
		this.#port.onDictateBegin?.();
		const started = await this.#port.start(buildDictationOptions(this.#options.current));
		if (!started) {
			this.dictating = false;
			this.#port.onDictateAbort?.();
		}
	};

	start = (): Promise<void> => this.launch();
	rehearse = (): Promise<void> => this.launch(this.fixtureLanguage);
}

export function createLaunchController(port: LaunchPort): LaunchController {
	return new LaunchController(port);
}
