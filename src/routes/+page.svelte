<script lang="ts">
	import WhisperActivity from '#lib/WhisperActivity.svelte';
	import { whisperModels } from '#lib/stores.js';
	import {
		noteWhisperProgress,
		whisperEngine,
		whisperPendingSeconds
	} from '#lib/whisperProgress.js';
	import { refreshWhisperModels } from '#lib/whisperDownload.js';
	import { isLocalWhisper } from '#lib/providers.js';
	import { ledgerCost, runStreams } from '#lib/billing.js';
	import { onDestroy, onMount, untrack } from 'svelte';
	import { fromStore } from 'svelte/store';
	import MeetingProfiles from '#lib/MeetingProfiles.svelte';
	import OperatorToolbar from '#lib/OperatorToolbar.svelte';
	import SessionControls from '#lib/SessionControls.svelte';
	import DeviceRecoveryBanner from '#lib/DeviceRecoveryBanner.svelte';
	import DictationPanel from '#lib/DictationPanel.svelte';
	import RecordingDialog from '#lib/RecordingDialog.svelte';
	import RecordingPanel from '#lib/RecordingPanel.svelte';
	import SourceFallbackBanner from '#lib/SourceFallbackBanner.svelte';
	import RunningStage from '#lib/RunningStage.svelte';
	import IdleStage from '#lib/IdleStage.svelte';
	import LaunchNotes from '#lib/LaunchNotes.svelte';
	import AppCredit from '#lib/AppCredit.svelte';
	import LiveRail from '#lib/LiveRail.svelte';
	import SetupSheet from '#lib/SetupSheet.svelte';
	import TranscriptMonitor from '#lib/TranscriptMonitor.svelte';
	import SettingsDialog, { type SettingsTab } from '#lib/SettingsDialog.svelte';
	import ActiveSessionPrompt from '#lib/ActiveSessionPrompt.svelte';
	import RecoveryPrompt from '#lib/RecoveryPrompt.svelte';
	import TrayHidePrompt from '#lib/TrayHidePrompt.svelte';
	import ProviderConsentPrompt from '#lib/ProviderConsentPrompt.svelte';
	import UnsavedPrompt from '#lib/UnsavedPrompt.svelte';
	import ZoomCaptionsDialog from '#lib/ZoomCaptionsDialog.svelte';
	import { createPreflightController } from '#lib/preflightController.svelte.js';
	import { createQuitController } from '#lib/quitController.svelte.js';
	import { createOverlayController } from '#lib/overlayController.svelte.js';
	import { createSessionClock } from '#lib/sessionClock.svelte.js';
	import { createSessionController } from '#lib/sessionController.js';
	import { createSetupActions } from '#lib/setupActions.js';
	import { createDeviceFailure } from '#lib/deviceFailure.svelte.js';
	import { createDictationController } from '#lib/dictationController.svelte.js';
	import { createDictationRun } from '#lib/dictationRun.svelte.js';
	import { createRecordingController } from '#lib/recordingController.svelte.js';
	import { createSourceFallback } from '#lib/sourceFallback.svelte.js';
	import { createRecoveryOffer } from '#lib/recoveryOffer.svelte.js';
	import { createZoomCaptions } from '#lib/zoomCaptions.svelte.js';
	import { createUpdateCheck } from '#lib/updateCheck.svelte.js';
	import { createTipJar } from '#lib/tipJarController.svelte.js';
	import UpdateNotice from '#lib/UpdateNotice.svelte';
	import { syncNative } from '#lib/nativeSync.svelte.js';
	import { createSpendingGuard } from '#lib/spendingGuard.svelte.js';
	import GuardNotice from '#lib/GuardNotice.svelte';
	import { captionLanguageOf } from '#lib/types.js';
	import { noticeLocale } from '#lib/overlayNotice.js';
	import { provideOperatorContext } from '#lib/operatorContext.js';
	import { createLaunchController } from '#lib/launchController.svelte.js';
	import { shortcut } from '#lib/shortcuts.js';
	import { api, on, isTauri } from '#lib/tauri.js';
	import { listenAll } from '#lib/coreEvents.js';
	import { describeError } from '#lib/errors.js';
	import { exportFormat, leavesMarkersOut, savableFormat } from '#lib/exportFormat.js';
	import {
		sessionState,
		stateWord,
		isRunning,
		isPrivate,
		run,
		runSetup,
		holdEvents,
		inThisRun,
		resumeRun,
		statusMessage,
		applyStatus,
		applyUsage,
		options,
		transcript,
		markers,
		linesAtRisk,
		overlayFontSize,
		noteActivity,
		describeStatus,
		pauseRequested,
		pushCaption,
		stageView,
		billingChanges,
		reportedUsage,
		trackEngines
	} from '#lib/stores.js';
	import Tabs from '#lib/ui/Tabs.svelte';
	import { followTextScale } from '#lib/textScale.js';
	import { followTheme } from '#lib/theme.js';
	import type { SessionState } from '#lib/types.js';
	import { de, en, formatDateTime, fr, localeTag, locale, t } from '#lib/i18n/index.js';

	// Resolved at component init, not in `onMount`. `isTauri()` is a synchronous property
	// check and this app never server-renders (`ssr = false` in +layout.ts), so the answer is
	// available on the very first render — which is what keeps a child like ApiKeyPanel from
	// mounting and firing a Tauri-only command during `npm run dev`.
	const browserMode = !isTauri();
	// Light, dark or Windows' app mode. `app.html` sets it before the first frame; this keeps it
	// in step with the setting and with Windows from here on. The overlay keeps the dark tokens.
	onDestroy(followTheme());
	const session = createSessionController();
	const dictation = createDictationController();
	onDestroy(() => dictation.dispose());
	const overlay = createOverlayController();
	const stop = () => {
		recording.noteStop();
		return dictation.active ? dictationRun.stop() : session.stop();
	};
	const settle = () => (dictation.active ? dictationRun.settle() : session.settle());
	// Done once the core has said whether a run goes on, which outlives a reload of this window,
	// and the window has taken it up. Asked as the page mounts.
	let asked = Promise.resolve();
	const quit = createQuitController({
		stop,
		settleDictation: dictation.settleForQuit,
		toggleOverlayVisible: () => overlay.toggleOverlayVisible(),
		// The system-wide Pause key, under the same conditions as the window's own.
		togglePause: async () => {
			if ($isRunning && !$sessionBusy) await session.pause(!$pauseRequested);
		},
		openSettings: () => (settingsOpen = true)
	});
	const sessionBusy = session.busy;
	let profileBusy = $state(false);
	const controlsLocked = $derived($isRunning || $sessionBusy || profileBusy);
	// Test audio follows `controlsLocked`, as its button does. A capture failure holds only the
	// automatic device fallback, which would otherwise turn the banner's Retry into a fallback.
	const preflight = createPreflightController(!browserMode, {
		locked: () => controlsLocked,
		holdSelection: () => device.failed !== null || device.retrying,
		rehearsing: () => launch.rehearsalRunning
	});
	const device = createDeviceFailure({
		stop,
		start: (selected) => launch.relaunch(selected),
		refreshApplications: () => preflight.refreshApplications()
	});
	// The components under the page read these two from context rather than through props.
	provideOperatorContext({ overlay, preflight });
	$effect(() => {
		if (!controlsLocked && !preflight.audioTesting && !preflight.audioTestBusy)
			preflight.validateSelection();
	});

	// What keeps the selected engine from starting, until there is a key the panel has confirmed for this engine,
	// an installed Whisper model on a processor that runs it, or the demonstration's readiness.
	// Derived rather than mirrored into a store, so nothing can leave it holding the previous
	// engine's answer.
	const engineBlocker = $derived(preflight.engineBlocker($options, $whisperModels));

	// Ticks only while a session is open.
	const clock = createSessionClock();

	// Captions in Zoom: independent of the session, so it lives here rather than under it, and
	// the caption link it holds survives the dialog closing (but not the window reloading).
	const zoom = createZoomCaptions();
	let zoomOpen = $state(false);

	// The new-version notice, for copies installed from GitHub only; the core decides that and
	// whether a request goes out (issue #217). Shows nothing in a browser preview.
	const updates = createUpdateCheck();
	onDestroy(() => updates.dispose());

	// Optional Mac App Store tip jar (issue #203); stays hidden outside the Mac App Store build
	// or whenever StoreKit is unavailable.
	const tipJar = createTipJar();
	onDestroy(() => tipJar.dispose());
	let settingsFocusTips = $state(false);
	function openTipJar() {
		settingsTab = 'app';
		settingsFocusTips = true;
		settingsOpen = true;
	}

	// Start, Rehearse and the start shortcut: what blocks them, and the launch they share.
	// Created before the meter gates below, which depend on whether a rehearsal is running.
	// It also asks before audio first goes to a cloud provider (`launch.consentAsk`).
	const launch = createLaunchController({
		browserMode,
		start: (selected) => session.start(selected),
		sessionBusy,
		profileBusy: () => profileBusy,
		engineBlocker: () => engineBlocker,
		applicationReady: (selected) => preflight.applicationReady(selected),
		asked: () => asked,
		settle,
		launching: () => device.clear(),
		onDictateBegin: dictation.begin,
		onDictateAbort: dictation.abort
	});
	const rehearsalRunning = $derived(launch.rehearsalRunning);
	const dictationRunning = $derived(launch.dictationRunning);
	const recordingRunning = $derived(launch.recordingRunning);
	// Captions for people to read. The runs that are for this window alone have their own stage.
	const captioning = $derived($isRunning && !isPrivate($run.kind));
	/** The setup in force: the run's own while one is on. */
	const setup = $derived($isRunning ? $runSetup : $options);

	// A recording transcribed instead of anything heard.
	const recording = createRecordingController({ launch: launch.transcribe });
	/** The panel of the last recording is up, running or not. Another run takes its place. */
	const recordingShown = $derived($run.kind === 'recording' && recording.current !== null);

	// Stop & copy, Cancel, and a dictation that ends by itself.
	const dictationRun = createDictationRun({
		dictation,
		session,
		launch,
		whisperRuns: () => whisperRuns
	});

	// A cloud source that ended mid-session, continued with offline Whisper in the same run
	// (#248). Offered from what the window already knows, and asked of the core through the
	// session controller's queue.
	const fallback = createSourceFallback({
		switchEngine: (request) => session.switchSource(request),
		context: () => ({
			setup,
			models: $whisperModels,
			cpuSupported: preflight.whisperCpu?.supported === true,
			rehearsal: rehearsalRunning || !captioning
		})
	});
	onDestroy(() => fallback.dispose());
	// The core goes on holding a run whose sources have all ended by themselves, so it is stopped
	// here, which also brings the words they still had to say. A dictation sees to its own, and one
	// source may be on its way to Whisper as the other ends.
	$effect(() => {
		if ($run.phase === 'ending' && !dictation.active && !$sessionBusy && !fallback.switching)
			void untrack(session.settle);
	});
	// Whisper runs in this session, from the start or since a source was continued with it.
	const whisperRuns = $derived(
		isLocalWhisper(setup.provider) ||
			Object.values($trackEngines).some((engine) => engine && isLocalWhisper(engine))
	);

	// What the run streams, or a live start would: the meters, the cost and its tags follow it.
	const {
		usesMic,
		usesSystem,
		tracks,
		tags: costTags
	} = $derived(runStreams($isRunning ? $run.kind : 'live', setup));
	// The estimate so far, worked out once: the rail shows it and the spending guard warns by it.
	const costUsd = $derived(
		ledgerCost(tracks, setup.provider, $billingChanges, clock.elapsedMs, $reportedUsage)
	);

	// The spending guard for cloud engines: pause a session nothing has been captioned in for a
	// while, and say once when it passes an amount or a length (Settings › App, all off by
	// default). It reads the cost the live rail shows and pauses as the Pause button does.
	const guard = createSpendingGuard({
		clock,
		cost: () => costUsd,
		pause: () => session.pause(true)
	});

	// The suggestion the guard's notice offers to put on the overlay, in the room's language.
	const pausedNotice = $derived(
		{ en, fr, de }[noticeLocale(captionLanguageOf($options), $locale)].overlayNotice.presets.paused
	);

	// The shortcuts for a marker and for find ask the transcript panel, which owns both.
	let markerRequest = $state(0);
	let findRequest = $state(0);

	onMount(() => {
		if (browserMode) return;

		void preflight.refresh();
		void preflight.refreshLocalReadiness();
		const whisperKnown = Promise.all([preflight.refreshWhisperCpu(), refreshWhisperModels()]);
		// A few seconds after launch, and not while a session runs.
		void updates.load().then(() => updates.schedule(() => $isRunning));
		overlay.initialize();
		// Where the overlay was last placed on these displays. It paints nothing until there are
		// captions or move mode, so moving it now shows no jump from where it was created.
		void overlay.restorePlacement();

		// Sharing with Zoom may have outlived the last load of this window. Asked once the
		// listener is in place, so nothing the core reports in between is missed.
		const zoomEvents = listenAll([on.zoomCaptions(zoom.apply)]);
		void zoomEvents.ready.then((listening) => {
			if (listening) void zoom.resync();
		});

		const noteStatus = (s: Parameters<typeof applyStatus>[0]) => {
			applyStatus(s);
			device.noteStatus(s);
			fallback.noteStatus(s);
		};
		const events = listenAll([
			// Windows' accessibility text size, which WebView2 does not pass on by itself.
			// This window honours it; the overlay deliberately does not — see
			// `docs/accessibility-checks.md`.
			followTextScale(),
			on.caption(
				inThisRun((c) => {
					if (dictationRun.noteCaption(c)) return;
					pushCaption(c);
					// A notice on the overlay waits for this after a break; free while there is none.
					overlay.noteCaption();
				})
			),
			on.usage(inThisRun(applyUsage)),
			on.level((l) => {
				preflight.noteLevel(l);
				if (l.rms > 0.02 && $isRunning) noteActivity(l.source, 'audio');
				if (l.silenced && $isRunning) noteActivity(l.source, 'silenced');
			}),
			on.status(inThisRun(noteStatus)),
			// Here rather than in `WhisperActivity`, which is mounted only once a run uses Whisper:
			// the engine is reported as the model loads, before the first status.
			on.whisperProgress((progress) => {
				noteWhisperProgress(progress);
				recording.noteProgress(progress);
			}),
			on.whisperEngine((update) => whisperEngine.set(update)),
			on.tipCompleted((tier) => tipJar.noteCompleted(tier)),
			on.devicesChanged(() => void preflight.refresh()),
			// A test is not a session, so it reports on its own channel and never touches the
			// session state machine. Rust is authoritative: it also ends the test when a
			// session starts, and says so here.
			// Closing with unsaved captions, or mid-session, is held by the core until this
			// answers it — see `lifecycle::CloseGuard`.
			on.closeRequested(() => void quit.onCloseRequested()),
			// Tray entries that need session or transcript state to carry out.
			on.trayCommand((command) => void quit.onTrayCommand(command)),
			// Named `audioTest` rather than `t`, which is now the message catalog.
			on.audioTest(preflight.applyAudioTest),
			// The overlay can be locked, placed and resized from its own toolbar; mirror that
			// back so the rail and the pre-flight check don't drift out of sync.
			on.overlayState(overlay.applyState),
			// A projector unplugged or plugged back in mid-event: put the overlay where this
			// layout last had it, once the core has made sure it is on a display at all.
			on.displaysChanged((layout) => void overlay.handleDisplaysChanged(layout))
		]);
		// Once `tip-completed` is heard: asking for the tips also has the core finish a tip an
		// earlier run left behind, and announce it.
		void events.ready.then(() => tipJar.load());

		asked = holdEvents(async () => {
			await events.ready;
			const current = await api.currentRun().catch(() => null);
			if (!current) {
				void recoveryOffer.load();
				return;
			}
			// The recovery copy is of this run, so its lines come back without asking.
			await recoveryOffer.load(true);
			// Whether offline Whisper can continue it is asked as its sources are found ended.
			await whisperKnown;
			resumeRun(current);
			if (current.options.dictate) dictation.begin();
			if (current.options.recording) recording.follow(current.options.recording);
			// Before the statuses, so that why a source has ended stands in its place.
			statusMessage.set((m) => m.window.reloaded);
			for (const status of current.statuses)
				noteStatus({ ...status, elapsedMs: current.elapsedMs });
		});

		return () => {
			preflight.dispose();
			zoomEvents.stop();
			events.stop();
		};
	});

	// ---- Quit and crash safety (issue #25) --------------------------------------
	// The transcript is a document with a saved state, not a scrolling side effect: it is
	// never truncated, closing the window with unsaved lines asks first, and — only if the
	// operator opts in — a local spool covers the crash the prompt cannot.
	const recoveryOffer = createRecoveryOffer();

	// The close guard, tray state, recovery spool and the overlay's languages follow this
	// window's state.
	syncNative({ desktop: !browserMode, overlay, clock, dictation });

	const cancelDictation = () => void dictationRun.cancel();
	const togglePause = () => void session.pause(!$pauseRequested);

	const actions = createSetupActions({
		locked: () => controlsLocked,
		invalidateAudioTest: () => preflight.invalidateAudioTest(),
		refreshDevices: () => void preflight.refresh(),
		whisperRefused: () => preflight.whisperRefused
	});

	// Whisper is the first-launch engine, but a processor without the instruction sets it was
	// built for cannot run it. Whichever way it got selected — a fresh install, saved options, a
	// profile — the keyless demo takes over, so the app always opens on something that starts.
	$effect(() => {
		if (preflight.whisperRefused && $options.provider === 'whisper' && !controlsLocked)
			actions.avoidUnsupportedWhisper();
	});

	let settingsOpen = $state(false);
	let settingsTab = $state<SettingsTab>('captions');

	// The status line: plain text as it stands, a core failure as the sentence for its id plus
	// the technical detail, a message of the window's own as the catalog words it. Derived
	// rather than stored, so switching language re-words a message that is already on screen.
	const statusText = $derived($statusMessage ? describeStatus($statusMessage, $t, $locale) : '');
	// What the stage prints of it: nothing a banner above is already saying.
	const stageStatus = $derived(
		$statusMessage === device.reason ||
			(fallback.offer && fallback.origins.some((o) => fallback.reason(o) === $statusMessage))
			? ''
			: statusText
	);
	// The quit prompt's failed save, likewise.
	const closeErrorText = $derived(quit.closeError ? describeError(quit.closeError, $t) : '');
	// Counted only while the prompt is there to read it, and not with every line of a session.
	const unsavedLines = fromStore(linesAtRisk);

	// ---- Display labels ---------------------------------------------------------
	//
	// Every word below comes from the catalog, so a change of interface language re-renders
	// the rail and the stage without touching the session.

	// What a screen reader hears when the session changes state. Deliberately separate from the
	// pill: the pill carries a clock that reprints every second, and a live region wrapped
	// around a ticking clock announces the whole session state every second with it.
	const stateAnnouncement = $derived<Record<SessionState, string>>($t.announce);

	// The running stage is reading the whole transcript rather than the turns on screen: a
	// recording's has nothing else to show.
	const reading = $derived(recordingRunning || (captioning && $stageView === 'transcript'));
</script>

<svelte:window
	onkeydown={(e) => {
		const command = shortcut(
			e,
			settingsOpen ||
				quit.hidePrompt ||
				quit.sessionPrompt ||
				quit.closePrompt ||
				!!document.querySelector('[role="dialog"]')
		);
		if (!command) return;
		e.preventDefault();
		if (command === 'direction') actions.flipDirection();
		if (command === 'addMarker' && captioning) markerRequest++;
		if (command === 'find' && reading) findRequest++;
		if (command === 'larger') overlay.setFont($overlayFontSize + 2);
		if (command === 'smaller') overlay.setFont($overlayFontSize - 2);
		if (command === 'toggleOverlay' && !browserMode) void overlay.toggleOverlayVisible();
		if (command === 'togglePause' && !browserMode && $isRunning && !$sessionBusy) togglePause();
		if (command === 'toggleDictate' && !browserMode && !profileBusy && !$sessionBusy) {
			if (dictation.active) void dictationRun.stop();
			else if (!$isRunning) void launch.dictate();
		}
		if (command === 'toggleSession' && !browserMode && !profileBusy && !$sessionBusy) {
			// Start answers to the same blockers as its button; see `LaunchController.launch`.
			if ($isRunning) void stop();
			else void launch.start();
		}
	}}
/>

<div
	class={[
		'app',
		device.failed !== null && 'device-error',
		fallback.offer !== null && $isRunning && 'fallback'
	]}
>
	<OperatorToolbar
		elapsed={clock.elapsed}
		{settingsOpen}
		onOpenSettings={() => (settingsOpen = true)}
		zoomState={zoom.status.state}
		{zoomOpen}
		onOpenZoom={() => (zoomOpen = true)}
	>
		{#snippet actions()}
			<SessionControls
				busy={$sessionBusy || launch.opening}
				startDisabled={!launch.canStart}
				startReason={launch.startReason}
				rehearseDisabled={!launch.canRehearse}
				dictateDisabled={!launch.canDictate}
				paused={$pauseRequested}
				onStart={launch.start}
				onRehearse={launch.rehearse}
				onDictate={launch.dictate}
				onStop={stop}
				onCancelDictate={cancelDictation}
				onPause={togglePause}
			/>
		{/snippet}
	</OperatorToolbar>

	<!-- The two regions that speak for the session. Neither holds anything that changes on a
	     timer, so they announce on real changes only, and both are in the DOM from the first
	     render — a live region inserted at the same moment as its text is often missed. The
	     visible copies of this text below are `aria-hidden`, so nothing is announced twice. -->
	<p class="sr-only" role="status">
		{recordingRunning ? $t.state[$stateWord] : stateAnnouncement[$sessionState]}
	</p>
	<p class="sr-only" role="status">{statusText}</p>
	{#if device.failed}
		<DeviceRecoveryBanner
			failed={device.failed}
			reason={device.reason}
			busy={$sessionBusy || device.retrying}
			onRetry={() => device.retry(false)}
			onFallback={() => device.retry(true)}
			onReselect={device.reselectApplication}
		/>
	{/if}
	{#if fallback.offer && $isRunning}
		<SourceFallbackBanner
			offer={fallback.offer}
			origins={fallback.origins}
			from={(origin) => $trackEngines[origin] ?? $options.provider}
			reconnecting={fallback.reconnecting}
			reason={(origin) => {
				const why = fallback.reason(origin);
				return why ? describeStatus(why, $t, $locale) : '';
			}}
			switching={fallback.switching}
			onContinue={() => void fallback.proceed()}
			onDismiss={fallback.dismiss}
		/>
	{/if}

	<div class={['body', $isRunning && 'running']}>
		<aside class="rail">
			{#if !$isRunning}
				<MeetingProfiles
					locked={controlsLocked || preflight.audioTesting || preflight.audioTestBusy}
					onBusy={(value) => (profileBusy = value)}
					onLoaded={async () => {
						preflight.invalidateAudioTest();
						await preflight.refresh();
						await preflight.refreshLocalReadiness();
					}}
				/>
			{/if}
			{#if $isRunning}
				<LiveRail {clock} {usesMic} {usesSystem} {costUsd} {costTags} />
			{:else}
				<SetupSheet
					{actions}
					{recording}
					locked={controlsLocked || launch.opening}
					{browserMode}
					{usesMic}
					{usesSystem}
					languageError={launch.languageError}
				/>
			{/if}
		</aside>

		<!-- Focusable from code only: where the keyboard goes when a banner in it is dismissed. -->
		<main class="stage" tabindex="-1">
			{#if whisperRuns}
				<WhisperActivity backlog={!recordingRunning || recording.stopped} />
			{/if}
			{#if browserMode}
				<div class="banner">
					{$t.stage.browserBanner.before}
					<code>{$t.stage.browserBanner.command}</code>
					{$t.stage.browserBanner.after}
				</div>
			{/if}

			{#if $isRunning}
				<GuardNotice
					{guard}
					overlayNoticeShown={!!overlay.notice}
					onResume={() => void session.pause(false)}
					{pausedNotice}
					onShowNotice={captioning ? () => overlay.setNotice(pausedNotice) : undefined}
				/>
			{/if}
			{#if captioning}
				<!-- Issue #124: the turns on screen, or the whole transcript to read back and copy
				     from while the meeting goes on. -->
				<Tabs
					tabs={[
						{ id: 'live', label: $t.stage.view.live },
						{ id: 'transcript', label: $t.stage.view.transcript }
					]}
					bind:selected={$stageView}
					label={$t.stage.view.label}
					idPrefix="stage-view"
					panelId="stage-panel"
				/>
			{/if}
			<!-- One column for both states, so the transcript below is mounted once and kept through
			     Start and Stop (review S5): its copy window, whether it is following, and a save
			     under way all carry over. While a session runs it is the view tabs' panel. -->
			<div
				class={['stage-panel', captioning && 'running', reading && 'reading']}
				id="stage-panel"
				role={captioning ? 'tabpanel' : undefined}
				aria-labelledby={captioning ? `stage-view-${$stageView}` : undefined}
			>
				{#if dictationRunning}
					{#if stageStatus}
						<p class="status-msg" aria-hidden="true">{stageStatus}</p>
					{/if}
					<DictationPanel {dictation} />
				{:else if recordingShown}
					<!-- Kept once it is over, with its transcript right under it: saving that is what comes
					     next, rather than checking the setup for a session. -->
					{#if stageStatus}
						<p class="status-msg" aria-hidden="true">{stageStatus}</p>
					{/if}
					<RecordingPanel {recording} />
				{:else if $isRunning}
					<RunningStage statusText={stageStatus} />
				{:else}
					<DictationPanel {dictation} />
					<IdleStage
						{browserMode}
						locked={controlsLocked}
						{usesMic}
						{usesSystem}
						ready={launch.canStart}
						languageError={launch.languageError}
						statusText={stageStatus}
					/>
				{/if}

				<!-- Idle, the saved transcript follows the pre-flight check, once there is one. -->
				{#if !dictationRunning && ($isRunning || $transcript.length > 0 || $markers.length > 0)}
					<TranscriptMonitor
						mode={setup.mode}
						transcript={$transcript}
						onError={(message) => statusMessage.set(message)}
						live={$isRunning}
						reader={reading}
						{markerRequest}
						{findRequest}
					/>
				{/if}

				{#if !$isRunning}
					<LaunchNotes />
					<UpdateNotice {updates} />
					<AppCredit {tipJar} onOpenTips={openTipJar} />
				{/if}
			</div>
		</main>
	</div>
</div>

{#if settingsOpen}
	<SettingsDialog
		{browserMode}
		bind:tab={settingsTab}
		onHideWindow={quit.hideWindow}
		onClose={() => {
			settingsOpen = false;
			settingsFocusTips = false;
		}}
		{updates}
		{tipJar}
		sessionRunning={$isRunning}
		focusTips={settingsFocusTips}
	/>
{/if}

{#if zoomOpen}
	<ZoomCaptionsDialog
		{zoom}
		onClose={() => (zoomOpen = false)}
		showOnScreen={overlay.overlayVisible}
		onShowOnScreen={(show) => {
			if (show !== overlay.overlayVisible) void overlay.toggleOverlayVisible();
		}}
	/>
{/if}

<!-- Both are modal on purpose: each is the last moment at which an event's record can still
     be kept, and each has to be answered before the log underneath it changes again. -->
{#if recoveryOffer.offer}
	<RecoveryPrompt
		lines={recoveryOffer.offer.snapshot.lines.length}
		savedAt={formatDateTime(recoveryOffer.offer.snapshot.savedAt, $localeTag)}
		path={recoveryOffer.offer.path}
		onRestore={() => void recoveryOffer.answer(true)}
		onDelete={() => void recoveryOffer.answer(false)}
	/>
{/if}

{#if recording.asked}
	<RecordingDialog
		{recording}
		cpuUnsupported={preflight.whisperRefused
			? $t.whisper.cpuUnsupported(preflight.whisperCpuMissing)
			: ''}
	/>
{/if}

{#if launch.consentAsk}
	<ProviderConsentPrompt provider={launch.consentAsk} onChoice={launch.answerConsent} />
{/if}

{#if quit.hidePrompt}
	<TrayHidePrompt running={$isRunning} onChoice={(choice) => void quit.onHideChoice(choice)} />
{/if}

{#if quit.sessionPrompt}
	<ActiveSessionPrompt
		elapsed={clock.elapsed}
		fromTray={quit.sessionPromptFromTray}
		pendingSeconds={whisperRuns && !recordingRunning ? $whisperPendingSeconds : 0}
		onChoice={(stopIt) => void quit.onSessionChoice(stopIt)}
	/>
{/if}

{#if quit.closePrompt}
	<UnsavedPrompt
		lines={unsavedLines.current}
		endedSession={quit.closeEndedSession}
		pendingSeconds={$isRunning && whisperRuns ? $whisperPendingSeconds : 0}
		dropsMarkers={leavesMarkersOut(
			savableFormat($exportFormat, $transcript, $markers.length),
			$markers.length
		)}
		answering={quit.closeAnswering}
		error={closeErrorText}
		onChoice={(choice) => void quit.onCloseChoice(choice)}
	/>
{/if}

<style>
	.app {
		height: 100vh;
		display: grid;
		/* The bar sizes to its own content rather than to a slot: at 225% its buttons are twice
		   as tall, and a narrow window wraps it onto a second line. */
		grid-template-rows: auto minmax(0, 1fr);
		background: var(--surface-0);
		/* The query container for the column rule below. Its `em` is the scaled root, which
		   is what lets a text-size change move the breakpoint. */
		container: window / inline-size;
	}
	.app.device-error,
	.app.fallback {
		grid-template-rows: auto auto minmax(0, 1fr);
	}
	.app.device-error.fallback {
		grid-template-rows: auto auto auto minmax(0, 1fr);
	}

	/* ---- Layout ------------------------------------------------------------- */

	/* One column is the safe shape, so it is the default: the rail above the stage, the whole
	   thing scrolling as a page. The two-column layout is an enhancement that only applies
	   while the window can hold 23.75em of rail and 30em of stage — measured in `em`, so the
	   threshold rises with the operator's text size instead of leaving a 225% rail squeezed
	   into 380 physical pixels. At 100% that is 860px, comfortably inside the 980px minimum
	   window, so nothing about the normal layout changes. */
	.body {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		min-height: 0;
		overflow-y: auto;
	}
	.rail {
		/* rem, not px: at 225% the type doubles, and a fixed 20px gap leaves a section
		   heading touching the paragraph above it. Same numbers at 100%. */
		padding: var(--space-5) var(--space-5) var(--space-5);
		display: flex;
		flex-direction: column;
		gap: var(--space-4);
		background: var(--surface-1);
		border-bottom: 1px solid var(--line);
	}
	/* The same measure the rail has as a column, so a stacked rail keeps the proportions the
	   cards were drawn at instead of stretching a two-line description across the window.
	   Never binds in the two-column layout, where the rail is exactly this wide. Global, so
	   that a child component's root element (MeetingProfiles) is capped too, and in rem, so
	   a child that sets a smaller font size is not capped narrower than its siblings. */
	.rail > :global(*) {
		max-width: 23.75rem;
	}
	/* Stacked, a running session puts its captions first: the setup above them is locked, and
	   at a large text size it filled the window and more. */
	.body.running .stage {
		order: -1;
		border-bottom: 1px solid var(--line);
	}
	.body.running .rail {
		border-bottom: 0;
	}
	.stage:focus-visible {
		outline: none;
	}
	.stage {
		padding: var(--space-6) var(--space-6) var(--space-6);
		display: flex;
		flex-direction: column;
	}
	@container window (min-width: 53.75em) {
		.body {
			grid-template-columns: 23.75em minmax(0, 1fr);
			overflow-y: hidden;
		}
		/* Side by side, each column carries its own scrollbar again, so the pre-flight
		   checklist and the transcript scroll independently. */
		.body.running .stage {
			order: 0;
			border-bottom: 0;
		}
		.rail {
			border-bottom: 0;
			border-right: 1px solid var(--line);
			overflow-y: auto;
		}
		.stage {
			overflow-y: auto;
		}
	}
	/* Both columns scroll rather than compress: a flex column shrinks its children before the
	   scrollbar appears, which would clip text on a short window. */
	.banner {
		flex: 0 0 auto;
	}

	/* ---- Stage -------------------------------------------------------------- */

	/* The stage's column, idle or running; running, it sits under its tabs. Idle or live, it is
	   the scrolling column it always was: its blocks keep their height and the transcript sits
	   at the foot. Reading, it gives the transcript the stage's height, which the reader passes
	   on to its log. */
	.stage-panel {
		display: flex;
		flex-direction: column;
		flex: 1 0 auto;
	}
	.stage-panel.running {
		margin-top: var(--space-4);
	}
	.stage-panel.reading {
		flex: 1 1 auto;
		min-height: 0;
	}

	.banner {
		background: var(--surface-1);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-card);
		padding: var(--space-3);
		margin-bottom: var(--space-5);
		font-size: var(--type-body);
		line-height: var(--leading-body);
		color: var(--text-muted);
	}
	.banner code {
		font-family: var(--font-mono);
		font-size: var(--type-small);
		color: var(--text-secondary);
	}
	.status-msg {
		flex: 0 0 auto;
		margin: 0 0 var(--space-3);
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--warn-soft);
	}
	/* Near the window's minimum height, tighten the vertical rhythm so the pre-flight checklist
	   and the Start button still land above the fold. */
	@media (max-height: 740px) {
		.rail {
			padding: var(--space-4) var(--space-5) var(--space-5);
			gap: var(--space-4);
		}
		.stage {
			padding-top: var(--space-5);
			padding-bottom: var(--space-5);
		}
	}

	/* Windows contrast themes. A contrast theme replaces every colour this window chose, so
	   anything it says in colour alone has to be said again in a way the theme keeps.
	   Everything else is deliberately left to the system palette. */
</style>
