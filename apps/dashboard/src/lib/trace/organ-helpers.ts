import { edgeColor, typeColor } from './trace-pass';
import type { WalkResult } from './trace-data';

export function formatWhen(iso?: string, sameDayShort = false): string {
	if (!iso) return '';
	const d = new Date(iso);
	if (!Number.isFinite(d.getTime())) return '';
	if (sameDayShort && new Date().toDateString() === d.toDateString()) {
		return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
	}
	return d.toLocaleString([], { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' });
}

export function lastEdge(n: WalkResult['nodes'][number]): string {
	return n.path[n.path.length - 1]?.link_type ?? 'edge';
}

const TENSION_EDGES = new Set(['closed_by', 'corrects', 'supersedes', 'contradicts', 'evidence_of']);

export function toneRgb(tone: string, preferEdge = false): string {
	const [r, g, b] = preferEdge && TENSION_EDGES.has(tone) ? edgeColor(tone) : typeColor(tone);
	return `rgb(${Math.round(r * 255)} ${Math.round(g * 255)} ${Math.round(b * 255)})`;
}
