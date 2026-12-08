import type { ScopeSeries } from "$stats/dtos"

export const SCOPE_PALETTE = ["#0075B4", "#8A6D00", "#5F5D57", "#1A1A1A"]

export type ColoredScopeSeries = ScopeSeries & { color: string }

export function colorForIndex(index: number): string {
	return SCOPE_PALETTE[index % SCOPE_PALETTE.length]
}

export function withScopeColors(items: ScopeSeries[]): ColoredScopeSeries[] {
	return items.map((s, i) => ({ ...s, color: colorForIndex(i) }))
}
