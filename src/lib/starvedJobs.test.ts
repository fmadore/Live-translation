import { readdirSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { decide, follow, PAUSES, starved } from '../../scripts/rerun-starved-jobs.mjs';
import recorded from './testing/actionsRuns.json';

// The decision `.github/workflows/rerun.yml` takes when a run ends as failed: start its jobs
// again, or leave them. Held against runs of this repository from December 2026, as GitHub's API
// gave them: jobs that never got a machine, jobs that failed, and jobs someone cancelled, some of
// which had no machine yet either.

type Row = [name: string, conclusion: string, runner_name: string, steps: number];

const runs = recorded.map(({ is, jobs, ...run }) => ({
	is,
	run: { ...run, workflow_id: 1, status: 'completed' },
	jobs: (jobs as Row[]).map(([name, conclusion, runner_name, steps]) => ({
		name,
		conclusion,
		runner_name,
		steps: Array.from({ length: steps })
	}))
}));
const of = (kind: string) => runs.filter(({ is }) => is === kind);
const label = ({ run }: (typeof runs)[number]) =>
	`${run.name} ${run.id}, attempt ${run.run_attempt}`;

describe('which recorded runs are started again', () => {
	it.each(of('starved').map((r) => [label(r), r] as const))('%s: yes', (_, { run, jobs }) => {
		const { again, why } = decide(run, jobs);
		expect(again).toBe(true);
		expect(why).toMatch(/no machine to: (Disk image|rust \(macos|Build, start|Sign and upload)/);
	});

	it.each(
		[...of('failed'), ...of('cancelled'), ...of('passed')].map((r) => [label(r), r] as const)
	)('%s: no', (_, { run, jobs }) => expect(decide(run, jobs).again).toBe(false));

	it('has a run of each kind, and cancelled ones with jobs that had no machine', () => {
		expect(of('starved').length).toBeGreaterThan(3);
		expect(of('failed').length).toBeGreaterThan(2);
		// What the run's own conclusion is needed for: by their jobs alone these look the same.
		expect(of('cancelled').every(({ jobs }) => jobs.some(starved))).toBe(true);
	});

	it('leaves a run whose tries are used up', () => {
		const [{ run, jobs }] = of('starved');
		expect(decide({ ...run, run_attempt: PAUSES.length }, jobs).again).toBe(true);
		expect(decide({ ...run, run_attempt: PAUSES.length + 1 }, jobs).again).toBe(false);
	});
});

/** GitHub as `follow` sees it: each attempt of the run ends as the next entry says. */
function github(ends: ('starved' | 'passed' | 'failed')[], { newest = 0, byHand = 0 } = {}) {
	const release = of('starved')[0];
	const pauses: number[] = [];
	let attempt = 1;
	let reruns = 0;
	const current = () => ({
		...of(ends[attempt - 1])[0],
		run: { ...of(ends[attempt - 1])[0].run, ...pick(release.run), run_attempt: attempt }
	});
	return {
		pauses,
		reruns: () => reruns,
		run: () => Promise.resolve(current().run),
		jobs: () => Promise.resolve(current().jobs),
		newest: () => Promise.resolve(newest || release.run.run_number),
		rerun: () => {
			reruns += 1;
			attempt += 1;
			return Promise.resolve();
		},
		sleep: (minutes: number) => {
			pauses.push(minutes);
			// Someone presses *Re-run failed jobs* during the first pause.
			if (byHand === attempt) attempt += 1;
			return Promise.resolve();
		},
		log: () => {}
	};
}
const pick = ({ name, event, head_branch, run_number }: (typeof runs)[number]['run']) => ({
	name,
	event,
	head_branch,
	run_number
});

describe('following a run', () => {
	it('starts it again until it gets a machine, waiting longer each time', async () => {
		// What the 2.6.0 release went through, by hand.
		const run = github(['starved', 'starved', 'starved', 'starved', 'passed']);
		await follow(run);
		expect(run.reruns()).toBe(4);
		expect(run.pauses).toEqual(PAUSES.slice(0, 4));
	});

	it('gives up after the last try', async () => {
		const run = github(Array.from({ length: PAUSES.length + 1 }, () => 'starved' as const));
		await follow(run);
		expect(run.reruns()).toBe(PAUSES.length);
	});

	it('stops at a job that fails by itself', async () => {
		const run = github(['starved', 'failed']);
		await follow(run);
		expect(run.reruns()).toBe(1);
	});

	it('does not add a try of its own to one started by hand', async () => {
		const run = github(['starved', 'passed'], { byHand: 1 });
		await follow(run);
		expect(run.reruns()).toBe(0);
	});

	it('leaves a run that a newer one replaced', async () => {
		const run = github(['starved', 'passed'], { newest: 1_000 });
		await follow(run);
		expect(run.reruns()).toBe(0);
	});
});

describe('.github/workflows/rerun.yml', () => {
	const folder = new URL('../../.github/workflows/', import.meta.url);
	const read = (file: string) => readFileSync(new URL(file, folder), 'utf8');

	// `workflow_run` goes by the other workflow's name, and says nothing about one that no longer
	// exists: a workflow renamed, or a new one with a Mac job, would be left out in silence.
	it('watches every workflow that uses a macOS machine', () => {
		const withMac = readdirSync(folder)
			.map(read)
			.filter((source) => /^[^#\n]*\bmacos-\d+/m.test(source))
			.map((source) => /^name: (.+)$/m.exec(source)?.[1]);
		const watched = /^ {4}workflows: \[(.+)\]$/m.exec(read('rerun.yml'))?.[1].split(', ');
		expect(withMac.length).toBeGreaterThan(2);
		expect(watched?.sort()).toEqual(withMac.sort());
	});
});
