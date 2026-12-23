<script lang="ts">
	import ModeStep from './setup/ModeStep.svelte';
	import SourceStep from './setup/SourceStep.svelte';
	import EngineStep from './setup/EngineStep.svelte';
	import LanguageStep from './setup/LanguageStep.svelte';
	import type { RecordingController } from './recordingController.svelte';
	import type { SetupActions } from './setupActions';

	/** The idle rail: the numbered setup sheet — what to show, where from, with which engine
	 *  and in which language, one component per step under `setup/`. The source and engine
	 *  steps read the pre-flight controller from the page's context. */
	let {
		actions,
		recording,
		locked,
		browserMode,
		usesMic,
		usesSystem,
		languageError
	}: {
		actions: SetupActions;
		recording: RecordingController;
		/** A session, a start or a profile load is under way. */
		locked: boolean;
		browserMode: boolean;
		usesMic: boolean;
		usesSystem: boolean;
		/** Why the chosen caption language cannot start, or empty. */
		languageError: string;
	} = $props();
</script>

<ModeStep {actions} {locked} />

<div class="divider"></div>

<SourceStep {actions} {recording} {locked} {browserMode} {usesMic} {usesSystem} />

<div class="divider"></div>

<EngineStep {actions} {locked} {browserMode} />

<div class="divider"></div>

<LanguageStep {actions} {locked} {languageError} />
