<script lang="ts">
	import type { TimeSeriesStat } from "$stats/dtos"
	import { LineChart } from "layerchart"

	interface Props {
		journalKind: TimeSeriesStat[]
	}

	let { journalKind }: Props = $props()

	const scopusVals = $derived(journalKind.find((s) => s.key === "scopus")?.values ?? [])
	const wosVals = $derived(journalKind.find((s) => s.key === "wos")?.values ?? [])

	const allYears = $derived(
		[...new Set([...scopusVals, ...wosVals].map((v) => v.year))].sort((a, b) => a - b),
	)

	const wideData = $derived(
		allYears.map((year) => ({
			year,
			scopus: scopusVals.find((v) => v.year === year)?.value ?? 0,
			wos: wosVals.find((v) => v.year === year)?.value ?? 0,
		})),
	)

	const minYear = $derived(allYears[0] ?? 0)
	const maxYear = $derived(allYears[allYears.length - 1] ?? 0)

	const maxVal = $derived(Math.max(0, ...wideData.flatMap((d) => [d.scopus, d.wos])))

	const yTicks = $derived.by(() => {
		const max = Math.max(maxVal, 1)
		const step = Math.max(1, Math.ceil(max / 5))
		const top = Math.ceil(max / step) * step
		const ticks: number[] = []
		for (let v = 0; v <= top; v += step) ticks.push(v)
		return ticks
	})

	const yMax = $derived(yTicks[yTicks.length - 1] ?? 1)
</script>

{#if allYears.length === 0}
	<p class="py-8 text-center text-sm text-muted">Sin datos para mostrar.</p>
{:else}
	<LineChart
		data={wideData}
		x="year"
		series={[
			{ key: "wos", color: "#0075B4", label: "WoS" },
			{ key: "scopus", color: "#8A6D00", label: "Scopus" },
		]}
		height={320}
		padding={{ left: 50, right: 20, bottom: 50, top: 10 }}
		xDomain={[minYear, maxYear]}
		xNice={false}
		yDomain={[0, yMax]}
		yNice={false}
		legend={true}
		points={true}
		props={{
			tooltip: { header: { format: "none" } },
			xAxis: {
				ticks: allYears.length,
				format: (d: number) => String(d),
				stroke: "#E7E5E0",
				fill: "#5F5D57",
			},
			yAxis: {
				ticks: yTicks,
				format: (d: number) => String(d),
				stroke: "#E7E5E0",
				fill: "#5F5D57",
				grid: { stroke: "#E7E5E0", strokeWidth: 1 },
			},
		}}
	/>
{/if}
