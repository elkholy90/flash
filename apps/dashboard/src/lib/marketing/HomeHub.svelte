<script lang="ts">
	import { base } from '$app/paths';
	import ArchitectureDiagram from './ArchitectureDiagram.svelte';
	import HubShell from './HubShell.svelte';
	import LiveSessionFlow from './LiveSessionFlow.svelte';
	import {
		ACTION_REPO_URL,
		FLASH_BENCHMARKS,
		REPO_URL,
		SITE_URL,
		baseSoftwareSchema
	} from './data';

	const installTabs = [
		{
			id: 'npx',
			label: 'npx @flash/init',
			command: 'npx @flash/init',
			note: 'Detects your installed editors, registers local stdio MCP, and wires native hooks.'
		},
		{
			id: 'shell',
			label: 'Shell Installer',
			command: 'curl -fsSL https://raw.githubusercontent.com/elkholy90/flash/main/scripts/install.sh | sh',
			note: 'Installs verified prebuilt Rust binaries (macOS & Linux) into ~/.local/bin.'
		},
		{
			id: 'source',
			label: 'Build from Source',
			command: 'git clone https://github.com/elkholy90/flash.git && cd flash && cargo build --release -p flash-mcp -p flash-hook',
			note: 'Requires Rust 1.100.1 (pinned in rust-toolchain.toml); compiles with zero cloud dependencies.'
		}
	] as const;

	let selectedInstall = $state<(typeof installTabs)[number]['id']>('npx');
	let copied = $state(false);
	let switchingCopy = $state(false);

	const activeInstall = $derived(
		installTabs.find((t) => t.id === selectedInstall) ?? installTabs[0]
	);

	async function copyInstallCommand() {
		try {
			await navigator.clipboard.writeText(activeInstall.command);
		} catch {
			// Clipboard API may be unavailable in restricted contexts; visual state still confirms selection.
		}
		switchingCopy = true;
		window.setTimeout(() => {
			copied = true;
			switchingCopy = false;
		}, 90);
		window.setTimeout(() => {
			copied = false;
		}, 1800);
	}

	const heroStats = [
		{ value: '97.6%', label: 'InMind Implicit R@1', detail: 'Zero embeddings' },
		{ value: '97.66%', label: 'LongMemEval-S Any@5', detail: '99.57% Any@10' },
		{ value: '<10 ms', label: 'Native Rust Hook Gate', detail: '102 block rules' },
		{ value: '$0.00', label: 'Runtime Cloud API Cost', detail: '100% local CPU' }
	];

	const editors = [
		'Claude Code',
		'Codex CLI',
		'Cursor',
		'Windsurf',
		'Pi',
		'OpenCode',
		'VS Code',
		'Antigravity'
	];

	const comparisons = [
		{
			href: '/vs/mem0/',
			tag: 'Zero Vectors',
			title: 'Flash vs Mem0',
			copy: 'Compare Keep It InMind (97.6% vs 6.4%), LongMemEval-S, vector-database removal, and $0 CPU cost.'
		},
		{
			href: '/vs/cognee/',
			tag: 'Native Rust',
			title: 'Flash vs Cognee MCP',
			copy: 'Compare a single native Rust ledger and exact handles against Python cognify LLM graph ETL stacks.'
		},
		{
			href: '/vs/claude-mem/',
			tag: 'PreToolUse Gate',
			title: 'Flash vs claude-mem',
			copy: 'Preserve exact code handles and block 102 destructive shell commands without Chroma vectors.'
		},
		{
			href: '/vs/zep/',
			tag: 'Zero Infra',
			title: 'Flash vs Zep and Graphiti',
			copy: 'Replace Neo4j, FalkorDB, and cloud credit tiers with a single local Rust binary and BLAKE3 ledger.'
		},
		{
			href: '/vs/supermemory/',
			tag: 'Local First',
			title: 'Flash vs Supermemory',
			copy: 'Keep repository context uncapped on local disk at zero runtime API cost with zero external egress.'
		},
		{
			href: '/vs/mcp-security/',
			tag: 'DSSE Proofs',
			title: 'Flash vs nono, Skylos & agent-scan',
			copy: 'Combine sub-10ms PreToolUse command blocking, O(1) owner directives, and offline DSSE PR proofs.'
		}
	];

	function primaryPercent(score: string): number {
		const m = score.match(/(\d+(?:\.\d+)?)%/);
		return m ? Math.min(100, Math.max(0, Number(m[1]))) : 0;
	}

	const jsonLd = {
		'@context': 'https://schema.org',
		'@graph': [
			baseSoftwareSchema(),
			{
				'@type': 'Organization',
				name: 'elkaix',
				url: SITE_URL,
				sameAs: [REPO_URL, ACTION_REPO_URL]
			},
			{
				'@type': 'FAQPage',
				mainEntity: [
					{
						'@type': 'Question',
						name: 'What does Flash do for AI coding agents?',
						acceptedAnswer: {
							'@type': 'Answer',
							text: 'Flash stops AI coding agents from running destructive shell commands, leaking secrets, or forgetting yesterday architectural decisions. It runs locally in Rust with 102 pre-execution block rules, a tamper-evident BLAKE3 audit log called Strata, and zero-vector cross-session memory.'
						}
					},
					{
						'@type': 'Question',
						name: 'Does Flash require OpenAI embeddings or a vector database?',
						acceptedAnswer: {
							'@type': 'Answer',
							text: 'No. Flash uses deterministic exact handles, exact-token BM25, and structured graph traversal on CPU at $0.00 runtime API cost while achieving 97.6% on InMind and 97.66% Session Any@5 on LongMemEval-S.'
						}
					},
					{
						'@type': 'Question',
						name: 'How does Flash capture rules and audit logs automatically?',
						acceptedAnswer: {
							'@type': 'Answer',
							text: 'Its native Rust hook binary intercepts PreInvocation, PreToolUse, git post-commit, and Stop events in under 10 milliseconds. Standing rules are saved to Strata automatically, dangerous commands are blocked before execution, and test runs can be signed offline as in-toto DSSE proof-carrying pull requests.'
						}
					}
				]
			}
		]
	};
</script>

<HubShell
	title="Flash | Local Rust Guardrails, Signed Audit Logs, and Deterministic Agent Memory"
	description="Stop AI coding agents from breaking your repository, leaking secrets, or forgetting architectural decisions. Runs locally in Rust with 102 pre-execution block rules, BLAKE3 audit logs, and proven zero-vector memory."
	path="/"
	{jsonLd}
>
	<!-- Hero -->
	<section class="space-y-7 border-b border-[#1E3534] pb-12">
		<div class="flash-hub-stagger-1">
			<span class="flash-hub-pill">
				<span class="flash-hub-live-dot" aria-hidden="true"></span>
				<span>Local Rust Safety Kernel · Zero Vectors · $0 API</span>
			</span>
		</div>

		<div class="flash-hub-stagger-2 space-y-4">
			<h1 class="flash-hub-hero-title font-bold text-white">
				Stop AI coding agents from breaking your repo or forgetting yesterday's fixes.
			</h1>
			<p class="max-w-3xl text-sm leading-relaxed text-[#c6deda] sm:text-base">
				Flash wires directly into Claude Code, Codex CLI, Cursor, Windsurf, Pi, OpenCode, and
				Antigravity to block destructive shell commands before execution, seal rules and commits
				into an append-only BLAKE3 Strata log, and restore exact project context across sessions on
				local CPU.
			</p>
		</div>

		<!-- Interactive copyable install widget -->
		<div class="flash-hub-stagger-3 flash-hub-panel p-4 sm:p-5">
			<div class="flex flex-wrap items-center justify-between gap-2 border-b border-[#182C2B] pb-3">
				<div class="flex flex-wrap gap-1.5" role="tablist" aria-label="Install methods">
					{#each installTabs as tab}
						<button
							type="button"
							role="tab"
							aria-selected={selectedInstall === tab.id}
							onclick={() => {
								selectedInstall = tab.id;
								copied = false;
							}}
							class="rounded-md border px-2.5 py-1 font-mono text-xs transition-colors {selectedInstall ===
							tab.id
								? 'border-[#29F2A9]/60 bg-[#0E241E] text-[#29F2A9]'
								: 'border-transparent text-[#8aa9a5] hover:text-white'}"
						>
							{tab.label}
						</button>
					{/each}
				</div>

				<button
					type="button"
					onclick={copyInstallCommand}
					class="flash-hub-btn flash-hub-btn-ghost !py-1 !px-2.5 font-mono text-[11px]"
					aria-label="Copy install command"
				>
					<span class="flash-hub-copy-label" data-switching={switchingCopy}>
						{#if copied}
							<svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="#29F2A9" stroke-width="2" aria-hidden="true">
								<path d="M3 8.5 L6.5 12 L13 4.5" stroke-linecap="round" stroke-linejoin="round" />
							</svg>
							<span class="text-[#29F2A9]">Copied</span>
						{:else}
							<svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true">
								<rect x="5" y="5" width="8.5" height="8.5" rx="1.5" />
								<path d="M11 5V3.5A1.5 1.5 0 0 0 9.5 2h-6A1.5 1.5 0 0 0 2 3.5v6A1.5 1.5 0 0 0 3.5 11H5" />
							</svg>
							<span>Copy</span>
						{/if}
					</span>
				</button>
			</div>

			<pre class="mt-3 overflow-x-auto font-mono text-xs text-[#29F2A9] sm:text-sm"><code>$ {activeInstall.command}</code></pre>
			<p class="mt-2.5 text-xs text-[#8aa9a5]">{activeInstall.note}</p>
		</div>

		<!-- Primary CTAs -->
		<div class="flash-hub-stagger-4 flex flex-wrap items-center gap-3 text-xs">
			<a href="{base}/playground/" class="flash-hub-btn flash-hub-btn-primary">
				<span>Try Interactive Playground</span>
				<svg viewBox="0 0 16 16" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
					<path d="M3 8h10M9 4l4 4-4 4" stroke-linecap="round" stroke-linejoin="round" />
				</svg>
			</a>
			<a href="{base}/benchmarks/" class="flash-hub-btn flash-hub-btn-secondary">
				View Benchmark Proofs
			</a>
			<a href="{base}/hooks/" class="flash-hub-btn flash-hub-btn-ghost">
				See Live Hook Blocks
			</a>
			<a href="{base}/audit-log/" class="flash-hub-btn flash-hub-btn-ghost">
				Strata Audit Log
			</a>
		</div>

		<!-- Proof metrics strip -->
		<div class="flash-hub-stagger-4 grid grid-cols-2 gap-3 pt-2 sm:grid-cols-4">
			{#each heroStats as stat}
				<div class="flash-hub-panel p-4">
					<p class="font-mono text-xl font-bold tabular-nums text-[#29F2A9] sm:text-2xl">
						{stat.value}
					</p>
					<p class="mt-1 text-xs font-semibold text-white">{stat.label}</p>
					<p class="mt-0.5 font-mono text-[11px] text-[#7c9f9a]">{stat.detail}</p>
				</div>
			{/each}
		</div>
	</section>

	<!-- Animated Architecture Diagram -->
	<section class="space-y-4 border-b border-[#1E3534] py-12">
		<div class="flex flex-wrap items-baseline justify-between gap-2">
			<h2 class="flash-hub-h2 font-bold text-white">Local-first architecture on your CPU</h2>
			<span class="font-mono text-xs text-[#7c9f9a]">20 Rust crates · 0 cloud calls</span>
		</div>
		<p class="max-w-3xl text-sm leading-relaxed text-[#c6deda]">
			Every editor event flows locally through <code class="text-[#7ff3e6]">flash-hook</code> and
			<code class="text-[#7ff3e6]">flash-mcp</code> into Strata — an append-only BLAKE3 ledger where
			rules, safety stops, and git receipts stay verifiable offline.
		</p>
		<ArchitectureDiagram />

		<!-- Supported Editors strip -->
		<div class="flex flex-wrap items-center gap-2 pt-2">
			<span class="font-mono text-[11px] uppercase tracking-wider text-[#6a8a86]">
				Works with:
			</span>
			{#each editors as editor}
				<span
					class="rounded-md border border-[#1E3534] bg-[#071113] px-2.5 py-1 font-mono text-[11px] text-[#c6deda]"
				>
					{editor}
				</span>
			{/each}
		</div>
	</section>

	<!-- Interactive Live Coding Session Trace -->
	<section class="space-y-4 border-b border-[#1E3534] py-12">
		<div class="flex flex-wrap items-baseline justify-between gap-2">
			<h2 class="flash-hub-h2 font-bold text-white">What happens during a live coding session</h2>
			<a href="{base}/hooks/" class="text-xs text-[#22C7DE] hover:underline">
				Explore all 102 hook rules
			</a>
		</div>
		<p class="max-w-3xl text-sm leading-relaxed text-[#c6deda]">
			Instead of relying on an LLM to remember rules or calling a remote judge after damage is done,
			Flash intercepts every lifecycle hook deterministically in native Rust. Click any step below
			to inspect its receipt.
		</p>
		<LiveSessionFlow />
	</section>

	<!-- Verified Benchmarks -->
	<section class="space-y-4 border-b border-[#1E3534] py-12">
		<div class="flex flex-wrap items-baseline justify-between gap-2">
			<h2 class="flash-hub-h2 font-bold text-white">Verified v0.1.0 benchmark results on local CPU</h2>
			<a href="{base}/benchmarks/" class="text-xs text-[#22C7DE] hover:underline">
				Full tables &amp; methodology
			</a>
		</div>
		<p class="max-w-3xl text-sm leading-relaxed text-[#c6deda]">
			Measured locally on CPU using deterministic exact-handle lookup, exact-token BM25, and
			structured causal traversal with zero vector databases or paid embedding APIs.
		</p>
		<div class="flash-hub-panel overflow-x-auto">
			<table class="w-full text-left text-xs">
				<thead class="bg-[#0B171B] text-[#7ff3e6]">
					<tr>
						<th class="px-4 py-3">Suite</th>
						<th class="px-4 py-3">Scope</th>
						<th class="px-4 py-3">Metric</th>
						<th class="px-4 py-3">Flash v0.1.0</th>
						<th class="hidden px-4 py-3 sm:table-cell">Recall Bar</th>
					</tr>
				</thead>
				<tbody class="divide-y divide-[#1A2D2C]">
					{#each FLASH_BENCHMARKS as row}
						{@const pct = primaryPercent(row.score)}
						<tr>
							<td class="px-4 py-3 font-semibold text-white">{row.suite}</td>
							<td class="px-4 py-3 font-mono text-[#8aa9a5]">{row.sampleSize}</td>
							<td class="px-4 py-3 text-[#c6deda]">{row.metric}</td>
							<td class="px-4 py-3 font-mono font-semibold tabular-nums text-[#29F2A9]">
								{row.score}
							</td>
							<td class="hidden w-40 px-4 py-3 sm:table-cell">
								<div class="flash-hub-bar-track" aria-hidden="true">
									<div class="flash-hub-bar-fill" style="width: {pct}%"></div>
								</div>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	</section>

	<!-- Comparisons Grid -->
	<section class="space-y-5 pt-12">
		<div class="flex flex-wrap items-baseline justify-between gap-2">
			<h2 class="flash-hub-h2 font-bold text-white">
				Compare Flash across the AI memory and MCP safety stack
			</h2>
			<a href="{base}/vs/" class="text-xs text-[#22C7DE] hover:underline">
				View full 7-tool comparison matrix
			</a>
		</div>
		<div class="grid gap-4 md:grid-cols-3">
			{#each comparisons as item}
				<a href="{base}{item.href}" class="flash-hub-card flex flex-col justify-between p-5">
					<div>
						<span
							class="inline-block rounded-full border border-[#243836] bg-[#0B171B] px-2 py-0.5 font-mono text-[10px] font-semibold text-[#7ff3e6]"
						>
							{item.tag}
						</span>
						<h3 class="mt-3 text-base font-semibold text-white">{item.title}</h3>
						<p class="mt-2 text-xs leading-relaxed text-[#8aa9a5]">{item.copy}</p>
					</div>
					<span class="mt-4 inline-flex items-center gap-1.5 font-mono text-[11px] text-[#22C7DE]">
						<span>Read breakdown</span>
						<svg
							class="flash-hub-arrow"
							viewBox="0 0 16 16"
							width="12"
							height="12"
							fill="none"
							stroke="currentColor"
							stroke-width="2"
							aria-hidden="true"
						>
							<path d="M3 8h10M9 4l4 4-4 4" stroke-linecap="round" stroke-linejoin="round" />
						</svg>
					</span>
				</a>
			{/each}
		</div>
	</section>
</HubShell>
