#!/usr/bin/env node
// Starts again the jobs that GitHub never gave a machine. macOS machines run short on some days: a
// job then waits for about a quarter of an hour and ends as cancelled, with no step and no log,
// and its run as failed, though nothing in it was wrong. .github/workflows/rerun.yml runs this
// whenever a run that uses such machines ends as failed; release.yml asks with --check whether
// CI's run on the tagged commit is one of these, and then goes on waiting for it.
//
//   node scripts/rerun-starved-jobs.mjs <run id>          start them again, a few times at most
//   node scripts/rerun-starved-jobs.mjs --check <run id>  exit 0 if it runs again or will, 1 if not
//
// GITHUB_REPOSITORY names the repository and GH_TOKEN is the workflow's own token, with
// `actions: write` (`actions: read` for --check). Node's own modules only, and nothing imported
// from beside it: rerun.yml fetches this file alone.

import { pathToFileURL } from 'node:url';

/** @typedef {{ id: number, name: string, workflow_id: number, run_number: number, run_attempt: number, event: string, head_branch: string | null, status: string, conclusion: string | null }} Run */
/** @typedef {{ name: string, conclusion: string | null, runner_name: string | null, steps: unknown[] }} Job */
/** @typedef {{ run: () => Promise<Run>, jobs: () => Promise<Job[]>, newest: (run: Run) => Promise<number>, rerun: () => Promise<void>, sleep: (minutes: number) => Promise<void>, log: (line: string) => void }} GitHub */

/** Minutes to wait before each new try; a run is given up on when they are used up. A shortage
 *  lasts from minutes to hours, so the tries spread out: played against the 33 jobs left without a
 *  machine from 7 to 23 December 2026, five tries at once would have failed about twice as often.
 *  Eight, since a release's disk image and the store's upload each need two machines one after the
 *  other, and the run's tries serve both: it is what five are to a single job. */
export const PAUSES = [0, 5, 10, 20, 30, 30, 30, 30];

/** Whether a job ended without starting: cancelled, on no machine, before its first step.
 *  @param {Job} job */
export const starved = (job) =>
	job.conclusion === 'cancelled' && !job.runner_name && job.steps.length === 0;

/** Whether to start a finished run's failed jobs again, and why. Only if every one of them is
 *  starved: GitHub starts all the failed ones together, and a job that failed by itself is for
 *  someone to look at.
 *  @param {Pick<Run, 'conclusion' | 'run_attempt'>} run
 *  @param {Job[]} jobs the jobs of the run's latest attempt
 *  @returns {{ again: boolean, why: string }} */
export function decide(run, jobs) {
	// A run that someone cancelled, or that a newer push replaced, can hold jobs without a machine
	// too. GitHub ends it as cancelled; a run with starved jobs ends as failed.
	if (run.conclusion !== 'failure') return { again: false, why: `it ended as ${run.conclusion}` };

	const failed = jobs.filter((job) => job.conclusion !== 'success' && job.conclusion !== 'skipped');
	const others = failed.filter((job) => !starved(job));
	const names = (/** @type {Job[]} */ list) => list.map((job) => job.name).join(', ');
	if (others.length > 0) return { again: false, why: `these jobs failed: ${names(others)}` };
	if (failed.length === 0) return { again: false, why: 'no job in it failed' };

	const without = `GitHub gave no machine to: ${names(failed)}`;
	if (run.run_attempt > PAUSES.length) {
		return { again: false, why: `${without}. That was attempt ${run.run_attempt}, the last one` };
	}
	return { again: true, why: without };
}

/** Starts a run's starved jobs again until they ran, something else is wrong or the tries are used
 *  up. It stays with the run rather than counting on being called after each try: GitHub does not
 *  say whether a re-run started with a workflow's own token raises `workflow_run` when it ends.
 *  @param {GitHub} github */
export async function follow(github) {
	let asked = 0;
	for (;;) {
		const run = await github.run();
		// Just asked for: the new attempt can take a moment to show.
		if (run.status !== 'completed' || run.run_attempt <= asked) {
			await github.sleep(2);
			continue;
		}
		const { again, why } = decide(run, await github.jobs());
		const label = `${run.name} #${run.run_number}, attempt ${run.run_attempt}`;
		if (!again) {
			github.log(`${label}: left alone, ${why}.`);
			return;
		}
		const pause = PAUSES[run.run_attempt - 1];
		github.log(`${label}: ${why}. Started again in ${pause} minutes.`);
		await github.sleep(pause);

		// Someone may have started it by hand meanwhile: then watch that attempt.
		const now = await github.run();
		if (now.status !== 'completed' || now.run_attempt !== run.run_attempt) continue;
		// Nor an older commit's run, once a newer push has its own: most workflows here cancel the
		// run in progress for the same branch when another starts, which would be the newer one. On
		// main each commit keeps its own run, and a release waits for the one it tags.
		const main = run.event === 'push' && run.head_branch === 'main';
		if (!main && (await github.newest(run)) > run.run_number) {
			github.log(`${label}: left alone, a newer run has replaced it.`);
			return;
		}
		await github.rerun();
		asked = run.run_attempt;
	}
}

/** @param {string} repo @param {string} token @param {string} id @returns {GitHub} */
function connect(repo, token, id) {
	const sleep = (/** @type {number} */ minutes) =>
		new Promise((resolve) => setTimeout(resolve, minutes * 60_000)).then(() => undefined);

	/** @param {string} path @param {string} [method] @returns {Promise<any>} */
	async function api(path, method = 'GET') {
		for (let failures = 0; ; failures++) {
			/** @type {string} */
			let problem;
			try {
				const response = await fetch(`https://api.github.com/repos/${repo}/actions${path}`, {
					method,
					headers: {
						Accept: 'application/vnd.github+json',
						Authorization: `Bearer ${token}`,
						'X-GitHub-Api-Version': '2022-11-28',
						'User-Agent': 'rerun-starved-jobs'
					},
					signal: AbortSignal.timeout(30_000)
				});
				if (response.ok) return method === 'GET' ? response.json() : undefined;
				problem = `${response.status} ${await response.text()}`;
				if (response.status < 500) throw new Error(`${method} ${path}: ${problem}`);
			} catch (error) {
				// GitHub answered, and no: asking again would get the same.
				if (error instanceof Error && error.message.startsWith(`${method} ${path}`)) throw error;
				problem = String(error);
			}
			// This runs for hours: a moment without GitHub must not end it.
			if (failures === 4) throw new Error(`${method} ${path}: ${problem}`);
			await sleep(0.5);
		}
	}

	return {
		run: () => api(`/runs/${id}`),
		jobs: async () => (await api(`/runs/${id}/jobs?filter=latest&per_page=100`)).jobs,
		newest: async (run) => {
			const query = new URLSearchParams({ event: run.event, per_page: '1' });
			if (run.head_branch) query.set('branch', run.head_branch);
			const { workflow_runs } = await api(`/workflows/${run.workflow_id}/runs?${query}`);
			return workflow_runs[0]?.run_number ?? 0;
		},
		rerun: () => api(`/runs/${id}/rerun-failed-jobs`, 'POST'),
		sleep,
		log: console.log
	};
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
	const args = process.argv.slice(2);
	const check = args[0] === '--check';
	const id = args[check ? 1 : 0];
	const { GITHUB_REPOSITORY: repo, GH_TOKEN: token } = process.env;
	if (!/^\d+$/.test(id ?? '') || !repo || !token) {
		console.error(
			'Usage: GITHUB_REPOSITORY=owner/name GH_TOKEN=… node scripts/rerun-starved-jobs.mjs [--check] <run id>'
		);
		process.exit(2);
	}
	const github = connect(repo, token, id);
	if (check) {
		const run = await github.run();
		// Started again since the caller looked.
		if (run.status !== 'completed') process.exit(0);
		const { again, why } = decide(run, await github.jobs());
		console.log(`Run ${id}: ${why}.`);
		process.exit(again ? 0 : 1);
	}
	await follow(github);
}
