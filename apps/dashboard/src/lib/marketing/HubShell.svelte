<script lang="ts">
	import type { Snippet } from 'svelte';
	import { base } from '$app/paths';
	import FlashLogo from './FlashLogo.svelte';
	import { RELEASE_VERSION, REPO_URL, SITE_URL, canonicalUrl, jsonLdTag } from './data';
	import './marketing.css';

	interface Props {
		title: string;
		description: string;
		path: string;
		jsonLd?: Record<string, unknown>;
		children: Snippet;
	}

	let { title, description, path, jsonLd, children }: Props = $props();

	const navLinks = [
		{ label: 'Overview', href: '/' },
		{ label: 'Playground', href: '/playground/' },
		{ label: 'Benchmarks', href: '/benchmarks/' },
		{ label: 'Hooks', href: '/hooks/' },
		{ label: 'Audit Logs', href: '/audit-log/' },
		{ label: 'Proof-Carrying PRs', href: '/proof-carrying-pr/' },
		{ label: 'Comparisons', href: '/vs/' }
	];

	const ogImageUrl = `${SITE_URL}/og-card.png`;

	function isCurrent(href: string): boolean {
		if (href === '/') return path === '/';
		return path === href || path.startsWith(href);
	}
</script>

<svelte:head>
	<title>{title}</title>
	<meta name="description" content={description} />
	<link rel="canonical" href={canonicalUrl(path)} />
	<meta property="og:type" content={path === '/' ? 'website' : 'article'} />
	<meta property="og:title" content={title} />
	<meta property="og:description" content={description} />
	<meta property="og:url" content={canonicalUrl(path)} />
	<meta property="og:site_name" content="Flash" />
	<meta property="og:image" content={ogImageUrl} />
	<meta property="og:image:width" content="1200" />
	<meta property="og:image:height" content="630" />
	<meta
		property="og:image:alt"
		content="Flash v0.1.0 local Rust safety guardrails, BLAKE3 audit logs, and deterministic agent memory benchmarks"
	/>
	<meta name="twitter:card" content="summary_large_image" />
	<meta name="twitter:title" content={title} />
	<meta name="twitter:description" content={description} />
	<meta name="twitter:image" content={ogImageUrl} />
	{#if jsonLd}
		{@html jsonLdTag(jsonLd)}
	{/if}
</svelte:head>

<div class="flash-hub min-h-screen">
	<header class="flash-hub-header">
		<div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-4 px-5 py-3.5">
			<a href="{base}/" class="flash-hub-brand">
				<FlashLogo size={30} />
				<span class="flex items-center gap-2">
					<span class="text-sm font-bold tracking-tight text-white">Flash</span>
					<span
						class="rounded-full border border-[#243836] bg-[#0B171B] px-2 py-0.5 font-mono text-[10px] font-semibold text-[#29F2A9]"
					>
						v{RELEASE_VERSION}
					</span>
				</span>
			</a>

			<nav aria-label="Primary site navigation" class="flex flex-wrap items-center gap-1.5 text-xs">
				{#each navLinks as link}
					<a
						href="{base}{link.href}"
						aria-current={isCurrent(link.href) ? 'page' : undefined}
						class="flash-hub-nav-link"
					>
						{link.label}
					</a>
				{/each}
				<a
					href={REPO_URL}
					class="flash-hub-btn flash-hub-btn-secondary !py-1.5 !px-3 text-xs"
					rel="noopener noreferrer"
				>
					<svg
						xmlns="http://www.w3.org/2000/svg"
						viewBox="0 0 16 16"
						width="14"
						height="14"
						fill="currentColor"
						aria-hidden="true"
					>
						<path
							d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8Z"
						/>
					</svg>
					<span>GitHub</span>
				</a>
			</nav>
		</div>
	</header>

	<main class="mx-auto max-w-5xl px-5 py-10 md:py-14">
		{@render children()}
	</main>

	<footer class="border-t border-[#1E3534] bg-[#040B0D]/85">
		<div
			class="mx-auto flex max-w-6xl flex-col gap-5 px-5 py-8 text-xs text-[#8aa9a5] md:flex-row md:items-center md:justify-between"
		>
			<div class="flex items-center gap-3">
				<FlashLogo size={22} />
				<p>Flash runs locally on CPU under the MIT license. © 2026 elkaix.</p>
			</div>
			<div class="flex flex-wrap items-center gap-4">
				<a href={REPO_URL} class="transition-colors hover:text-white">GitHub</a>
				<a href="{REPO_URL}/discussions" class="transition-colors hover:text-white">Discussions</a>
				<a href="{SITE_URL}/llms.txt" class="transition-colors hover:text-white">llms.txt</a>
				<a href="{SITE_URL}/rss.xml" class="transition-colors hover:text-white">RSS Feed</a>
				<a href="{SITE_URL}/sitemap.xml" class="transition-colors hover:text-white">Sitemap</a>
			</div>
		</div>
	</footer>
</div>
