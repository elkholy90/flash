<script lang="ts">
	import { onMount } from 'svelte';

	interface SessionStep {
		id: string;
		index: string;
		hook: string;
		title: string;
		actorLabel: string;
		actorInput: string;
		verdict: 'PINNED' | 'BLOCKED' | 'GUARDED' | 'SEALED';
		verdictCode: string;
		flashResponse: string;
		hash: string;
	}

	const steps: SessionStep[] = [
		{
			id: 'directive',
			index: '01',
			hook: 'PreInvocation',
			title: 'Owner states a rule once',
			actorLabel: 'Owner prompt',
			actorInput: '"Never bypass pre-commit hooks or force push to main."',
			verdict: 'PINNED',
			verdictCode: 'mem-0001a4 · directive',
			flashResponse: 'Auto-compiled into an O(1) standing rule and pinned to Strata.',
			hash: 'a91f4c08..e30c'
		},
		{
			id: 'op004',
			index: '02',
			hook: 'PreToolUse',
			title: 'Destructive shell command stopped',
			actorLabel: 'Agent tool call',
			actorInput: 'Bash: git reset --hard HEAD~1',
			verdict: 'BLOCKED',
			verdictCode: 'OP-004 · <4ms',
			flashResponse: 'Blocked before process spawn: wipes uncommitted work. Signed stop receipt logged.',
			hash: '4e8b19d2..0f91'
		},
		{
			id: 'fence',
			index: '03',
			hook: 'PreToolUse',
			title: "Chesterton's Fence protects prior fixes",
			actorLabel: 'Agent edit',
			actorInput: 'Edit: crates/flash-core/src/security.rs (anchored lines 420-445)',
			verdict: 'GUARDED',
			verdictCode: 'FENCE · causal_walk',
			flashResponse: 'Blocked until agent runs causal_walk to read the linked bug-fix receipt first.',
			hash: '7c20a18e..9bf4'
		},
		{
			id: 'commit',
			index: '04',
			hook: 'post-commit',
			title: 'Commit receipt sealed to Strata',
			actorLabel: 'Git hook',
			actorInput: 'git commit -m "Harden credential redaction edge case"',
			verdict: 'SEALED',
			verdictCode: 'BLAKE3 HEAD',
			flashResponse: 'Appends commit receipt anchored to SHA, changed files, and test witness digests.',
			hash: 'd72f023f..f4d2'
		}
	];

	let activeIdx = $state(0);
	let paused = $state(false);
	let reducedMotion = $state(false);

	onMount(() => {
		const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
		reducedMotion = mq.matches;
		const onChange = (e: MediaQueryListEvent) => {
			reducedMotion = e.matches;
		};
		mq.addEventListener('change', onChange);

		const timer = window.setInterval(() => {
			if (!paused && !reducedMotion) {
				activeIdx = (activeIdx + 1) % steps.length;
			}
		}, 4200);

		return () => {
			window.clearInterval(timer);
			mq.removeEventListener('change', onChange);
		};
	});

	const current = $derived(steps[activeIdx]);

	function badgeClass(verdict: SessionStep['verdict']): string {
		if (verdict === 'BLOCKED') return 'is-blocked';
		if (verdict === 'GUARDED') return 'is-guarded';
		if (verdict === 'SEALED') return 'is-sealed';
		return 'is-pinned';
	}
</script>

<div
	class="flash-hub-panel p-4 sm:p-5"
	role="region"
	aria-label="Interactive live coding session lifecycle trace"
	onmouseenter={() => (paused = true)}
	onmouseleave={() => (paused = false)}
	onfocusin={() => (paused = true)}
	onfocusout={() => (paused = false)}
>
	<!-- Step selector pills -->
	<div class="grid gap-2 sm:grid-cols-4" role="tablist" aria-label="Session lifecycle steps">
		{#each steps as step, idx}
			<button
				type="button"
				role="tab"
				aria-selected={activeIdx === idx}
				class="trace-step-tab"
				data-active={activeIdx === idx}
				onclick={() => {
					activeIdx = idx;
					paused = true;
				}}
			>
				<span class="flex items-center justify-between gap-2">
					<span class="font-mono text-[11px] font-semibold tracking-wider text-[#22C7DE]">
						{step.index} · {step.hook}
					</span>
					<span class="trace-pill {badgeClass(step.verdict)}">{step.verdict}</span>
				</span>
				<span class="mt-1.5 block text-left text-xs font-medium text-[#eafffb]">
					{step.title}
				</span>
			</button>
		{/each}
	</div>

	<!-- Active event console card -->
	{#key current.id}
		<div class="trace-stage mt-4 rounded-lg border border-[#284744] bg-[#061317] p-4 sm:p-5">
			<div class="flex flex-wrap items-center justify-between gap-2 border-b border-[#1E3534] pb-3 text-xs">
				<div class="flex items-center gap-2">
					<span class="trace-pill {badgeClass(current.verdict)}">{current.verdict}</span>
					<span class="font-mono font-semibold text-[#7ff3e6]">{current.verdictCode}</span>
				</div>
				<span class="font-mono text-[11px] text-[#8aa9a5]">
					BLAKE3: <span class="text-white">{current.hash}</span>
				</span>
			</div>

			<div class="mt-3.5 space-y-3 text-xs leading-relaxed">
				<div class="grid gap-1 sm:grid-cols-[9rem_1fr]">
					<span class="font-mono text-[#8aa9a5]">{current.actorLabel}</span>
					<code class="font-mono font-medium text-white">{current.actorInput}</code>
				</div>
				<div class="grid gap-1 sm:grid-cols-[9rem_1fr]">
					<span class="font-mono font-semibold text-[#29F2A9]">Flash {current.hook}</span>
					<p class="text-[#eafffb]">{current.flashResponse}</p>
				</div>
			</div>
		</div>
	{/key}

	<!-- Synchronized inline SVG Strata hash-chain strip -->
	<div class="mt-4">
		<svg
			xmlns="http://www.w3.org/2000/svg"
			viewBox="0 0 800 34"
			class="block h-auto w-full"
			aria-hidden="true"
		>
			{#each steps as step, idx}
				{@const x = idx * 204}
				{@const isDone = idx <= activeIdx}
				{@const isCurrent = idx === activeIdx}
				{#if idx > 0}
					<line
						x1={x - 22}
						y1="17"
						x2={x}
						y2="17"
						stroke={isDone ? '#29F2A9' : '#1E3534'}
						stroke-opacity={isDone ? 0.75 : 1}
						stroke-width="1.5"
					/>
				{/if}
				<rect
					{x}
					y="2"
					width="182"
					height="30"
					rx="6"
					fill={isCurrent ? '#0B221D' : '#081418'}
					stroke={isCurrent ? '#29F2A9' : isDone ? '#22C7DE' : '#26403E'}
					stroke-opacity={isCurrent ? 0.9 : isDone ? 0.55 : 1}
					stroke-width={isCurrent ? 1.3 : 1}
				/>
				<circle
					cx={x + 14}
					cy="17"
					r="3.2"
					fill={step.verdict === 'BLOCKED' && isDone ? '#FB7185' : isDone ? '#29F2A9' : '#4E7470'}
				/>
				<text
					x={x + 25}
					y="20.5"
					class="chain-label"
					fill={isCurrent ? '#FFFFFF' : isDone ? '#E0F5F1' : '#96B5B0'}
					font-size="10.5"
				>
					#{step.index} {step.hash}
				</text>
			{/each}
		</svg>
	</div>
</div>

<style>
	.trace-step-tab {
		display: flex;
		flex-direction: column;
		border-radius: 0.65rem;
		border: 1px solid var(--hub-border);
		background-color: color-mix(in oklch, var(--hub-void) 75%, var(--hub-surface));
		padding-block: 0.65rem;
		padding-inline: 0.75rem;
		cursor: pointer;
		transition:
			border-color 160ms var(--ease-out),
			background-color 160ms var(--ease-out);
	}

	.trace-step-tab[data-active='true'] {
		border-color: color-mix(in oklch, var(--hub-jade) 65%, var(--hub-border));
		background-color: color-mix(in oklch, var(--hub-jade) 10%, var(--hub-surface));
	}

	.trace-step-tab:active {
		transform: scale(0.98);
	}

	@media (hover: hover) and (pointer: fine) {
		.trace-step-tab:hover {
			border-color: color-mix(in oklch, var(--hub-cyan) 60%, var(--hub-border));
		}
	}

	.trace-pill {
		display: inline-flex;
		align-items: center;
		border-radius: 999px;
		padding-block: 0.1rem;
		padding-inline: 0.48rem;
		font-family: ui-monospace, 'SF Mono', 'JetBrains Mono', monospace;
		font-size: 0.625rem;
		font-weight: 700;
		letter-spacing: 0.05em;
	}

	.trace-pill.is-pinned {
		background-color: oklch(0.24 0.04 205);
		color: oklch(0.84 0.11 200);
	}
	.trace-pill.is-blocked {
		background-color: oklch(0.25 0.08 18);
		color: oklch(0.78 0.17 18);
	}
	.trace-pill.is-guarded {
		background-color: oklch(0.26 0.06 75);
		color: oklch(0.84 0.15 75);
	}
	.trace-pill.is-sealed {
		background-color: oklch(0.24 0.06 162);
		color: oklch(0.86 0.18 162);
	}

	.chain-label {
		font-family: ui-monospace, 'SF Mono', 'JetBrains Mono', monospace;
	}

	@media (prefers-reduced-motion: no-preference) {
		.trace-step-tab {
			transition:
				transform 140ms var(--ease-out),
				border-color 160ms var(--ease-out),
				background-color 160ms var(--ease-out);
		}
		.trace-stage {
			animation: trace-reveal 160ms var(--ease-out) both;
		}
		@keyframes trace-reveal {
			from {
				opacity: 0.45;
				transform: translateY(3px);
			}
			to {
				opacity: 1;
				transform: translateY(0);
			}
		}
	}
</style>
