<script lang="ts">
	import { statsParamsDTOSchema, type ResearchLineStatsQuery } from "$stats/dtos"

	import { page } from "$app/state"
	import { useSearchParams } from "runed/kit"
	import { useResearchLineStatsQuery } from "$stats/queries"
	import { CircleAlert, Loader, RotateCcw } from "@lucide/svelte"

	import Button from "$shared/components/ui/button.svelte"
	import YearRange from "$shared/components/ui/year-range.svelte"
	import ResearchLineStats from "$stats/components/research-line-stats.svelte"

	const lineId = $derived(page.params.id ?? "")

	const params = useSearchParams(statsParamsDTOSchema, {
		debounce: 300,
		pushHistory: false,
	})

	const queryParams = $derived<ResearchLineStatsQuery>({
		yearFrom: Number(params.yearFrom),
		yearTo: Number(params.yearTo),
		limit: Number(params.limit),
	})

	const statsQuery = useResearchLineStatsQuery(
		() => lineId,
		() => queryParams,
	)
</script>

<div class="flex flex-col">
	{#if statsQuery.isPending}
		<div class="flex items-center justify-center py-16">
			<Loader class="size-6 animate-spin text-muted" />
		</div>
	{:else if statsQuery.isError || !statsQuery.data}
		<div class="flex flex-col items-center justify-center py-16 text-center">
			<CircleAlert class="size-8 text-red-500" />
			<p class="mt-3 text-sm text-muted">Error al cargar los datos de la línea.</p>
		</div>
	{:else}
		<div class="mb-6 flex flex-wrap items-start justify-between gap-4">
			<div>
				<h1 class="font-serif text-[26px] leading-tight text-ink sm:text-[30px]">
					Línea: {statsQuery.data.name}
				</h1>
				<p class="mt-1 text-sm text-muted">Detalle de publicaciones por línea</p>
			</div>
			<div class="flex items-end gap-3">
				<YearRange
					bind:yearFrom={params.yearFrom}
					bind:yearTo={params.yearTo}
					label="Rango anual de publicación"
					showLabels={false}
					placeholderFrom="DESDE"
					placeholderTo="HASTA"
				/>
				<Button variant="secondary" onclick={() => params.reset()}>
					<RotateCcw class="size-3.5" />
					Limpiar
				</Button>
			</div>
		</div>

		<ResearchLineStats
			data={statsQuery.data}
			bind:limit={params.limit}
			productivity={{
				denominator: "de la línea dominante",
				degree: "doctor",
				scope: "researchLine",
				researchLineId: lineId,
				yearFrom: Number(params.yearFrom),
				yearTo: Number(params.yearTo),
			}}
		/>
	{/if}
</div>
