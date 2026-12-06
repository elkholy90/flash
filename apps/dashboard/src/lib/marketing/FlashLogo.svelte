<script lang="ts">
	interface Props {
		size?: number;
		decorative?: boolean;
	}

	let { size = 28, decorative = true }: Props = $props();
	const uid = $props.id();
</script>

<svg
	xmlns="http://www.w3.org/2000/svg"
	viewBox="0 0 64 64"
	width={size}
	height={size}
	class="flash-logo-mark shrink-0"
	aria-hidden={decorative ? 'true' : undefined}
	role={decorative ? undefined : 'img'}
	aria-label={decorative ? undefined : 'Flash logo'}
>
	<defs>
		<linearGradient id="bg-{uid}" x1="0%" y1="0%" x2="100%" y2="100%">
			<stop offset="0%" stop-color="#071318" />
			<stop offset="100%" stop-color="#0B1C1A" />
		</linearGradient>
		<linearGradient id="bolt-{uid}" x1="15%" y1="5%" x2="85%" y2="95%">
			<stop offset="0%" stop-color="#7FF3E6" />
			<stop offset="48%" stop-color="#29F2A9" />
			<stop offset="100%" stop-color="#22C7DE" />
		</linearGradient>
		<linearGradient id="ring-{uid}" x1="0%" y1="0%" x2="100%" y2="100%">
			<stop offset="0%" stop-color="#22C7DE" stop-opacity="0.58" />
			<stop offset="100%" stop-color="#29F2A9" stop-opacity="0.5" />
		</linearGradient>
	</defs>
	<rect
		x="2"
		y="2"
		width="60"
		height="60"
		rx="14"
		fill="url(#bg-{uid})"
		stroke="url(#ring-{uid})"
		stroke-width="1.5"
	/>
	<path d="M14 19 H29.5 L26.2 24 H14 Z" fill="#22C7DE" fill-opacity="0.45" />
	<path d="M14 29.5 H24.2 L21 34.5 H14 Z" fill="#22C7DE" fill-opacity="0.8" />
	<path d="M40 29.5 H50 V34.5 H36.8 Z" fill="#29F2A9" fill-opacity="0.8" />
	<path d="M35.2 40 H50 V45 H32 Z" fill="#29F2A9" fill-opacity="0.45" />
	<path
		class="flash-logo-bolt"
		d="M36 12.5 L20.5 33.5 H31.2 L28 51.5 L43.5 29.5 H32.8 Z"
		fill="url(#bolt-{uid})"
	/>
</svg>

<style>
	.flash-logo-mark {
		display: block;
	}

	@media (prefers-reduced-motion: no-preference) {
		.flash-logo-mark {
			transition: transform 200ms var(--ease-out, cubic-bezier(0.23, 1, 0.32, 1));
		}
	}

	@media (hover: hover) and (pointer: fine) {
		:global(.flash-hub-brand:hover) .flash-logo-mark {
			transform: scale(1.04);
		}
	}
</style>
