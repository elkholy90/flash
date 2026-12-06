<script lang="ts">
	const uid = $props.id();
</script>

<figure class="flash-hub-panel p-2 sm:p-3">
	<svg
		xmlns="http://www.w3.org/2000/svg"
		viewBox="0 0 1040 324"
		class="block h-auto w-full"
		role="img"
		aria-labelledby="arch-title-{uid} arch-desc-{uid}"
	>
		<title id="arch-title-{uid}">Flash Local Rust Safety and Memory Architecture</title>
		<desc id="arch-desc-{uid}">
			Animated system diagram showing AI coding agents routing tool calls through the sub-10ms native
			Rust flash-hook gate and zero-vector flash-mcp engine into the append-only BLAKE3 Strata ledger.
		</desc>
		<defs>
			<linearGradient id="bg-{uid}" x1="0%" y1="0%" x2="100%" y2="100%">
				<stop offset="0%" stop-color="#03080B" />
				<stop offset="55%" stop-color="#061215" />
				<stop offset="100%" stop-color="#071614" />
			</linearGradient>
			<linearGradient id="pulse-c-{uid}" x1="0%" y1="0%" x2="100%" y2="0%">
				<stop offset="0%" stop-color="#22C7DE" stop-opacity="0" />
				<stop offset="65%" stop-color="#22C7DE" stop-opacity="0.95" />
				<stop offset="100%" stop-color="#7FF3E6" stop-opacity="1" />
			</linearGradient>
			<linearGradient id="pulse-j-{uid}" x1="0%" y1="0%" x2="100%" y2="0%">
				<stop offset="0%" stop-color="#22C7DE" stop-opacity="0" />
				<stop offset="60%" stop-color="#29F2A9" stop-opacity="0.95" />
				<stop offset="100%" stop-color="#A8FF5E" stop-opacity="1" />
			</linearGradient>
			<radialGradient id="glow-j-{uid}" cx="85%" cy="24%" r="44%">
				<stop offset="0%" stop-color="#29F2A9" stop-opacity="0.12" />
				<stop offset="100%" stop-color="#03080B" stop-opacity="0" />
			</radialGradient>
			<radialGradient id="glow-c-{uid}" cx="15%" cy="75%" r="38%">
				<stop offset="0%" stop-color="#22C7DE" stop-opacity="0.1" />
				<stop offset="100%" stop-color="#03080B" stop-opacity="0" />
			</radialGradient>
			<pattern id="grid-{uid}" width="28" height="28" patternUnits="userSpaceOnUse">
				<path d="M 28 0 L 0 0 0 28" fill="none" stroke="#7FF3E6" stroke-opacity="0.038" stroke-width="1" />
			</pattern>
			<clipPath id="clip-{uid}"><rect x="0" y="0" width="1040" height="324" rx="10" /></clipPath>
			<clipPath id="ra-{uid}"><rect x="232" y="96" width="76" height="12" /></clipPath>
			<clipPath id="rb-{uid}"><rect x="232" y="220" width="76" height="12" /></clipPath>
			<clipPath id="rc-{uid}"><rect x="680" y="96" width="76" height="12" /></clipPath>
			<clipPath id="rd-{uid}"><rect x="680" y="220" width="76" height="12" /></clipPath>
		</defs>

		<g clip-path="url(#clip-{uid})">
			<rect width="1040" height="324" fill="url(#bg-{uid})" />
			<rect width="1040" height="324" fill="url(#grid-{uid})" />
			<rect width="1040" height="324" fill="url(#glow-c-{uid})" />
			<rect width="1040" height="324" fill="url(#glow-j-{uid})" />
		</g>

		<text x="32" y="34" class="svg-mono" fill="#82A8A3" font-size="10" font-weight="600" letter-spacing="1.3">
			01 · CODING AGENTS
		</text>
		<text x="308" y="34" class="svg-mono" fill="#82A8A3" font-size="10" font-weight="600" letter-spacing="1.3">
			02 · LOCAL RUST KERNEL (CPU ONLY)
		</text>
		<text x="756" y="34" class="svg-mono" fill="#29F2A9" font-size="10" font-weight="600" letter-spacing="1.3">
			03 · STRATA AUDIT LOG
		</text>

		<!-- Connecting Rails -->
		<line x1="232" y1="102" x2="308" y2="102" stroke="#223B3A" stroke-width="1.5" />
		<path d="M298 98.5 L303.5 102 L298 105.5" fill="none" stroke="#3E6764" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round" />
		<line x1="232" y1="226" x2="308" y2="226" stroke="#223B3A" stroke-width="1.5" />
		<path d="M298 222.5 L303.5 226 L298 229.5" fill="none" stroke="#3E6764" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round" />

		<line x1="680" y1="102" x2="756" y2="102" stroke="#223B3A" stroke-width="1.5" />
		<path d="M746 98.5 L751.5 102 L746 105.5" fill="none" stroke="#29F2A9" stroke-opacity="0.65" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round" />
		<line x1="680" y1="226" x2="756" y2="226" stroke="#223B3A" stroke-width="1.5" />
		<path d="M746 222.5 L751.5 226 L746 229.5" fill="none" stroke="#29F2A9" stroke-opacity="0.65" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round" />

		<text x="270" y="88" class="svg-mono" fill="#82A8A3" font-size="9.5" text-anchor="middle">hooks</text>
		<text x="270" y="212" class="svg-mono" fill="#82A8A3" font-size="9.5" text-anchor="middle">stdio</text>
		<text x="718" y="88" class="svg-mono" fill="#82A8A3" font-size="9.5" text-anchor="middle">receipt</text>
		<text x="718" y="212" class="svg-mono" fill="#82A8A3" font-size="9.5" text-anchor="middle">append</text>

		<!-- GPU-composited signal packets -->
		<g clip-path="url(#ra-{uid})"><rect x="232" y="100.5" width="26" height="3" rx="1.5" fill="url(#pulse-c-{uid})" class="arch-pkt arch-pkt-1" /></g>
		<g clip-path="url(#rb-{uid})"><rect x="232" y="224.5" width="26" height="3" rx="1.5" fill="url(#pulse-c-{uid})" class="arch-pkt arch-pkt-2" /></g>
		<g clip-path="url(#rc-{uid})"><rect x="680" y="100.5" width="26" height="3" rx="1.5" fill="url(#pulse-j-{uid})" class="arch-pkt arch-pkt-3" /></g>
		<g clip-path="url(#rd-{uid})"><rect x="680" y="224.5" width="26" height="3" rx="1.5" fill="url(#pulse-j-{uid})" class="arch-pkt arch-pkt-4" /></g>

		<!-- Column 1: Editor Runtimes (x=32..232, w=200) -->
		<rect x="32" y="52" width="200" height="232" rx="12" fill="#081418" stroke="#1E3534" stroke-width="1.2" />
		<text x="48" y="78" class="svg-sans" fill="#FFFFFF" font-size="14" font-weight="600">Editor &amp; CLI Clients</text>
		<text x="48" y="96" class="svg-mono" fill="#82A8A3" font-size="10">25 native runtimes</text>
		<g transform="translate(48, 112)">
			<rect x="0" y="0" width="168" height="25" rx="6" fill="#0D1D20" stroke="#1E3534" stroke-width="1" />
			<circle cx="13" cy="12.5" r="3" fill="#22C7DE" />
			<text x="24" y="16" class="svg-mono" fill="#EAFFFB" font-size="10.5">Claude Code · Codex</text>

			<rect x="0" y="33" width="168" height="25" rx="6" fill="#0D1D20" stroke="#1E3534" stroke-width="1" />
			<circle cx="13" cy="45.5" r="3" fill="#29F2A9" />
			<text x="24" y="49" class="svg-mono" fill="#EAFFFB" font-size="10.5">Cursor · Windsurf</text>

			<rect x="0" y="66" width="168" height="25" rx="6" fill="#0D1D20" stroke="#1E3534" stroke-width="1" />
			<circle cx="13" cy="78.5" r="3" fill="#22C7DE" />
			<text x="24" y="82" class="svg-mono" fill="#EAFFFB" font-size="10.5">Pi · OpenCode · Zed</text>

			<rect x="0" y="99" width="168" height="25" rx="6" fill="#0D1D20" stroke="#1E3534" stroke-width="1" />
			<circle cx="13" cy="111.5" r="3" fill="#29F2A9" />
			<text x="24" y="115" class="svg-mono" fill="#EAFFFB" font-size="10.5">VS Code · Antigravity</text>
		</g>
		<text x="48" y="268" class="svg-mono" fill="#779995" font-size="9.5">Zero cloud proxy · loopback</text>

		<!-- Column 2 Top: flash-hook Safety Kernel (x=308..680, w=372) -->
		<rect x="308" y="52" width="372" height="104" rx="12" fill="#09161A" stroke="#1E3534" stroke-width="1.2" />
		<rect x="308" y="52" width="372" height="104" rx="12" fill="none" stroke="#22C7DE" stroke-width="1.25" class="arch-lit-hook" />
		<g transform="translate(326, 68)">
			<rect width="28" height="28" rx="7" fill="#0E2326" stroke="#22C7DE" stroke-opacity="0.45" stroke-width="1" />
			<path d="M14 6 L21 9 V14.2 C21 18.4 18 21.6 14 23 C10 21.6 7 18.4 7 14.2 V9 Z" fill="none" stroke="#22C7DE" stroke-width="1.5" stroke-linejoin="round" />
			<path d="M11 14.5 L13.2 16.7 L17.4 12.2" fill="none" stroke="#29F2A9" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
		</g>
		<text x="366" y="81" class="svg-sans" fill="#FFFFFF" font-size="14.5" font-weight="600">flash-hook Safety Kernel</text>
		<rect x="606" y="67" width="58" height="19" rx="9.5" fill="#0B221D" stroke="#29F2A9" stroke-opacity="0.45" stroke-width="1" />
		<text x="635" y="79.5" class="svg-mono" fill="#29F2A9" font-size="9.5" font-weight="600" text-anchor="middle">&lt;10 ms</text>
		<text x="366" y="100" class="svg-mono" fill="#A6C5C0" font-size="10.2">102 PreToolUse &amp; Call Coach rules</text>
		<text x="326" y="135" class="svg-mono" fill="#82A8A3" font-size="10">OP-001..OP-011 · secret leaks · Unicode shield</text>

		<!-- Column 2 Bottom: flash-mcp Memory Engine (x=308..680, w=372) -->
		<rect x="308" y="180" width="372" height="104" rx="12" fill="#09161A" stroke="#1E3534" stroke-width="1.2" />
		<rect x="308" y="180" width="372" height="104" rx="12" fill="none" stroke="#22C7DE" stroke-width="1.25" class="arch-lit-mcp" />
		<g transform="translate(326, 196)">
			<rect width="28" height="28" rx="7" fill="#0E2326" stroke="#22C7DE" stroke-opacity="0.45" stroke-width="1" />
			<path d="M15.5 6 L9.5 15 H14 L12.5 22 L18.5 13 H14 Z" fill="#29F2A9" />
		</g>
		<text x="366" y="209" class="svg-sans" fill="#FFFFFF" font-size="14.5" font-weight="600">flash-mcp Memory Engine</text>
		<rect x="596" y="195" width="68" height="19" rx="9.5" fill="#0C1E24" stroke="#22C7DE" stroke-opacity="0.45" stroke-width="1" />
		<text x="630" y="207.5" class="svg-mono" fill="#7FF3E6" font-size="9.5" font-weight="600" text-anchor="middle">0 vectors</text>
		<text x="366" y="228" class="svg-mono" fill="#A6C5C0" font-size="10.2">6 MCP tools · Exact Handles · BM25 · FSRS-7</text>
		<text x="326" y="263" class="svg-mono" fill="#82A8A3" font-size="10">97.6% InMind R@1 · 97.66% LongMemEval · $0 API</text>

		<!-- Column 3: Strata Append-Only Ledger (x=756..1008, w=252) -->
		<rect x="756" y="52" width="252" height="232" rx="12" fill="#091916" stroke="#21463B" stroke-width="1.2" />
		<rect x="756" y="52" width="252" height="232" rx="12" fill="none" stroke="#29F2A9" stroke-width="1.25" class="arch-lit-strata" />
		<text x="772" y="77" class="svg-sans" fill="#FFFFFF" font-size="14" font-weight="600">Strata BLAKE3 Ledger</text>
		<text x="772" y="94" class="svg-mono" fill="#8CC4B0" font-size="9.5">Append-only · non-erasure</text>

		<g transform="translate(772, 108)">
			<rect x="0" y="0" width="220" height="31" rx="6" fill="#0B1F1C" stroke="#1E3D35" stroke-width="1" />
			<text x="10" y="13" class="svg-mono" fill="#7FF3E6" font-size="8.5" font-weight="600">#01 PINNED</text>
			<text x="210" y="13" class="svg-mono" fill="#82A8A3" font-size="8.5" text-anchor="end">a91f..0c</text>
			<text x="10" y="25" class="svg-mono" fill="#D5EBE7" font-size="9.5">Owner directive saved</text>

			<line x1="110" y1="31" x2="110" y2="41" stroke="#2A5348" stroke-width="1.2" />

			<rect x="0" y="41" width="220" height="31" rx="6" fill="#181215" stroke="#5A2E34" stroke-width="1" />
			<text x="10" y="54" class="svg-mono" fill="#FB7185" font-size="8.5" font-weight="600">#02 BLOCKED · OP-004</text>
			<text x="210" y="54" class="svg-mono" fill="#B0878D" font-size="8.5" text-anchor="end">4e8b..91</text>
			<text x="10" y="66" class="svg-mono" fill="#F0D4D8" font-size="9.5">git reset --hard denied</text>

			<line x1="110" y1="72" x2="110" y2="82" stroke="#2A5348" stroke-width="1.2" />

			<rect x="0" y="82" width="220" height="31" rx="6" fill="#0B1F1C" stroke="#1E3D35" stroke-width="1" />
			<text x="10" y="95" class="svg-mono" fill="#22C7DE" font-size="8.5" font-weight="600">#03 CAUSAL EDGE</text>
			<text x="210" y="95" class="svg-mono" fill="#82A8A3" font-size="8.5" text-anchor="end">7c20..f4</text>
			<text x="10" y="107" class="svg-mono" fill="#D5EBE7" font-size="9.5">commit SHA + fix proof</text>

			<line x1="110" y1="113" x2="110" y2="123" stroke="#29F2A9" stroke-opacity="0.7" stroke-width="1.3" />

			<rect x="0" y="123" width="220" height="35" rx="6" fill="#0C261F" stroke="#29F2A9" stroke-opacity="0.65" stroke-width="1.1" />
			<circle cx="13" cy="135" r="3" fill="#29F2A9" class="arch-seal-dot" />
			<text x="22" y="138" class="svg-mono" fill="#29F2A9" font-size="8.5" font-weight="700">HEAD · ED25519 DSSE</text>
			<text x="10" y="151" class="svg-mono" fill="#EAFFFB" font-size="9.5">in-toto PR witness sealed</text>
		</g>
	</svg>
</figure>

<style>
	.svg-sans {
		font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Inter, Helvetica, Arial, sans-serif;
	}
	.svg-mono {
		font-family: ui-monospace, 'SF Mono', 'JetBrains Mono', Menlo, Consolas, monospace;
	}
	.arch-pkt {
		opacity: 0;
	}
	.arch-lit-hook,
	.arch-lit-mcp {
		opacity: 0.35;
	}
	.arch-lit-strata {
		opacity: 0.55;
	}
	.arch-seal-dot {
		opacity: 0.85;
	}

	@media (prefers-reduced-motion: no-preference) {
		.arch-pkt-1 {
			animation: arch-flow 4.6s var(--ease-in-out, cubic-bezier(0.77, 0, 0.175, 1)) infinite;
		}
		.arch-pkt-2 {
			animation: arch-flow 4.6s var(--ease-in-out, cubic-bezier(0.77, 0, 0.175, 1)) 0.45s infinite;
		}
		.arch-pkt-3 {
			animation: arch-flow 4.6s var(--ease-in-out, cubic-bezier(0.77, 0, 0.175, 1)) 1.45s infinite;
		}
		.arch-pkt-4 {
			animation: arch-flow 4.6s var(--ease-in-out, cubic-bezier(0.77, 0, 0.175, 1)) 1.9s infinite;
		}
		.arch-lit-hook {
			animation: arch-stage-a 4.6s var(--ease-out, cubic-bezier(0.23, 1, 0.32, 1)) infinite;
		}
		.arch-lit-mcp {
			animation: arch-stage-b 4.6s var(--ease-out, cubic-bezier(0.23, 1, 0.32, 1)) infinite;
		}
		.arch-lit-strata {
			animation: arch-stage-c 4.6s var(--ease-out, cubic-bezier(0.23, 1, 0.32, 1)) infinite;
		}
		.arch-seal-dot {
			animation: arch-seal 4.6s var(--ease-in-out, cubic-bezier(0.77, 0, 0.175, 1)) infinite;
		}

		@keyframes arch-flow {
			0%,
			6% {
				opacity: 0;
				transform: translateX(-28px);
			}
			14% {
				opacity: 1;
			}
			34% {
				opacity: 1;
				transform: translateX(80px);
			}
			40%,
			100% {
				opacity: 0;
				transform: translateX(80px);
			}
		}

		@keyframes arch-stage-a {
			0%,
			18% {
				opacity: 0.22;
			}
			28%,
			42% {
				opacity: 0.95;
			}
			55%,
			100% {
				opacity: 0.22;
			}
		}

		@keyframes arch-stage-b {
			0%,
			26% {
				opacity: 0.22;
			}
			36%,
			50% {
				opacity: 0.95;
			}
			62%,
			100% {
				opacity: 0.22;
			}
		}

		@keyframes arch-stage-c {
			0%,
			52% {
				opacity: 0.3;
			}
			64%,
			82% {
				opacity: 1;
			}
			95%,
			100% {
				opacity: 0.3;
			}
		}

		@keyframes arch-seal {
			0%,
			54% {
				opacity: 0.55;
			}
			68%,
			82% {
				opacity: 1;
			}
			95%,
			100% {
				opacity: 0.55;
			}
		}
	}
</style>
