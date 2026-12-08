<script lang="ts">
	import type { Academic } from "$academics/entity"

	import { useWorksByAcademicQuery } from "$works/queries"
	import { useResearchLinesQuery } from "$research/classification/queries"
	import { CircleAlert, BookOpen, Loader } from "@lucide/svelte"

	import Label from "$shared/components/ui/label.svelte"
	import Select from "$shared/components/ui/select.svelte"
	import YearRange from "$shared/components/ui/year-range.svelte"
	import PublicationLedger from "$catalog/components/publication-ledger.svelte"
	import SyncWorksButton from "./sync-works-button.svelte"
	import type { JournalKind } from "../value-objects/journal-kind.value"

	interface Props {
		academic: Academic
		yearFrom?: string
		yearTo?: string
		researchLineId?: string
		journalKind?: JournalKind
		readonly?: boolean
	}

	let {
		academic,
		yearFrom = $bindable(""),
		yearTo = $bindable(""),
		researchLineId = $bindable(""),
		journalKind = $bindable("" as JournalKind),
		readonly = false,
	}: Props = $props()

	const researchLinesQuery = useResearchLinesQuery()

	const researchLineItems = $derived([
		{ value: "", label: "Todas las líneas" },
		...(researchLinesQuery.data?.map((rl) => ({ value: rl.id, label: rl.name })) ?? []),
	])

	const journalKindItems = $derived([
		{ value: "", label: "Todas las clasificaciones" },
		{ value: "wos", label: "WoS" },
		{ value: "scopus", label: "Scopus" },
	])

	function worksParams() {
		return {
			...(yearFrom && { yearFrom: Number(yearFrom) }),
			...(yearTo && { yearTo: Number(yearTo) }),
			...(researchLineId && { researchLineId }),
			...(journalKind && { journalKind }),
		}
	}

	const worksQuery = useWorksByAcademicQuery(() => academic.id, worksParams)

	const works = $derived(worksQuery.data ?? [])
	let shown = $state(10)
	const visibleWorks = $derived(works.slice(0, shown))

	$effect(() => {
		void yearFrom
		void yearTo
		void researchLineId
		void journalKind
		shown = 10
	})
</script>

<section class="border-t border-line pt-6">
	<div
		class="mb-5 grid grid-cols-1 gap-4 md:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_minmax(0,2fr)_auto] md:items-end"
	>
		<div class="space-y-1.5">
			<Label>Línea de investigación</Label>
			<Select
				items={researchLineItems}
				bind:value={researchLineId}
				ariaLabel="Línea de investigación"
				placeholder="Todas las líneas"
				class="w-full"
			/>
		</div>
		<div class="space-y-1.5">
			<Label>Indexación</Label>
			<Select
				items={journalKindItems}
				bind:value={journalKind}
				ariaLabel="Indexación"
				placeholder="Todas"
				class="w-full"
			/>
		</div>
		<YearRange
			bind:yearFrom
			bind:yearTo
			label="Rango anual de publicación"
			showLabels={false}
			placeholderFrom="DESDE"
			placeholderTo="HASTA"
			minYear={1900}
			class="w-full"
		/>
		{#if !readonly}
			<div class="flex md:justify-end">
				<SyncWorksButton academicId={academic.id} orcid={academic.orcid ?? null} />
			</div>
		{/if}
	</div>

	{#if worksQuery.isPending}
		<div class="flex items-center justify-center py-8">
			<Loader class="size-5 animate-spin text-muted" />
		</div>
	{:else if worksQuery.isError}
		<div class="flex flex-col items-center py-8 text-center">
			<CircleAlert class="size-6 text-red-500" />
			<p class="mt-2 text-sm text-muted">Error al cargar las publicaciones.</p>
		</div>
	{:else if works.length === 0}
		<div class="flex flex-col items-center py-10 text-center">
			<BookOpen class="mb-3 size-6 text-muted" />
			{#if readonly}
				<p class="text-sm text-ink">
					Este académico no tiene publicaciones disponibles para mostrar.
				</p>
			{:else}
				<p class="text-sm text-ink">No hay publicaciones sincronizadas.</p>
				<p class="mt-1 max-w-sm text-xs text-muted">
					{#if academic.orcid}
						Usa el botón "Sincronizar Publicaciones" para importar las publicaciones de
						este académico.
					{:else}
						Este académico no tiene ORCID asociado, por lo que no se pueden importar
						publicaciones automáticamente.
					{/if}
				</p>
			{/if}
		</div>
	{:else}
		<PublicationLedger works={visibleWorks} />
		{#if shown < works.length}
			<div class="flex justify-center border-t border-line py-6">
				<button
					type="button"
					class="text-[13px] text-corp-blue underline decoration-corp-blue/30 underline-offset-4 transition hover:decoration-corp-blue"
					onclick={() => (shown += 10)}
				>
					Mostrar más publicaciones
				</button>
			</div>
		{/if}
	{/if}
</section>
