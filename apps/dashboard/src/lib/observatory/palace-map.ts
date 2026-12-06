// Spatial Palace — the organ registry.
//
// The palace is the set of dashboard organs rendered as a navigable 3D
// constellation. Nine curated hero routes are particle organs; clicking one
// collapses the field into that destination. Rendering is owned by
// PalaceSwarmPass; this module declares WHAT the organs are and resolves a
// picked href back to its region. Formation anchors are deterministic, so the
// constellation remains capture-stable.

/** One organ region in the palace. `href` is the dashboard route it dives into. */
export interface OrganRegion {
	href: string;
	label: string;
	/** Cognitive-palette family — drives the region's base color via retention proxy. */
	family: 'reasoning' | 'immune' | 'memory' | 'temporal' | 'signal' | 'system';
	/** Whether this is the gravitational center of the palace (largest, at origin). */
	center?: boolean;
}

/** The nine navigable organs surfaced by the palace constellation. */
export const ORGAN_REGIONS: OrganRegion[] = [
	{ href: '/trace', label: 'TRACE', family: 'memory', center: true },
	{ href: '/field', label: 'FIELD', family: 'system' },
	{ href: '/ledger', label: 'LEDGER', family: 'temporal' },
	{ href: '/guard', label: 'GUARD', family: 'immune' },
	{ href: '/healing', label: 'HEALING', family: 'signal' },
	{ href: '/causal', label: 'CAUSAL', family: 'reasoning' },
	{ href: '/system', label: 'SYSTEM', family: 'system' },
	{ href: '/cinema', label: 'CINEMA', family: 'signal' },
	{ href: '/graph', label: 'WITNESS', family: 'reasoning' }
];

/** Resolve a picked palace node id (an href) back to its organ region. */
export function regionByHref(href: string): OrganRegion | undefined {
	return ORGAN_REGIONS.find((o) => o.href === href);
}
