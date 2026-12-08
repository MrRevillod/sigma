<script lang="ts">
	import type { GetWorksParams } from "$works/dtos"

	import { CircleAlert, Loader } from "@lucide/svelte"
	import { useSearchParams } from "runed/kit"
	import { worksFilterDTOSchema } from "$works/dtos"
	import { useWorksQuery } from "$works/queries"

	import { availableYears, stripHtml } from "$catalog/utils"
	import ArchiveFilters from "$catalog/components/archive-filters.svelte"
	import PublicationLedger from "$catalog/components/publication-ledger.svelte"
	import SiteFooter from "$catalog/components/site-footer.svelte"

	const params = useSearchParams(worksFilterDTOSchema, {
		debounce: 300,
		pushHistory: false,
	})

	const filters = $derived<GetWorksParams>({
		size: 1000,
		...(params.departmentId && { departmentId: params.departmentId }),
		...(params.departmentId && params.careerId && { careerId: params.careerId }),
	})

	const worksQuery = useWorksQuery(() => filters)
	const works = $derived(worksQuery.data ?? [])
	const years = $derived(availableYears(works))

	const filtered = $derived.by(() => {
		const query = params.search.trim().toLowerCase()
		return works.filter((work) => {
			if (params.yearFrom && String(work.publicationYear ?? "") !== params.yearFrom) {
				return false
			}
			if (params.journalKind && work.journalKind.code !== params.journalKind) {
				return false
			}
			if (params.researchLineId && work.researchLineId !== params.researchLineId) {
				return false
			}
			if (query) {
				const haystack = [
					stripHtml(work.title),
					work.researchLineName ?? "",
					work.doi ?? "",
				]
					.join(" ")
					.toLowerCase()
				if (!haystack.includes(query)) return false
			}
			return true
		})
	})

	let shown = $state(30)
	let lastSignature = ""

	const signature = $derived(
		[
			params.search,
			params.yearFrom,
			params.journalKind,
			params.researchLineId,
			params.departmentId,
			params.careerId,
		].join("|"),
	)

	$effect(() => {
		if (lastSignature === signature) return
		lastSignature = signature
		shown = 30
	})

	const visible = $derived(filtered.slice(0, shown))
</script>

<svelte:head>
	<title>Publicaciones · Facultad de Ingeniería UCT</title>
</svelte:head>

<div class="bg-paper">
	<div class="mx-auto max-w-6xl px-6 py-10">
		<header class="pb-8">
			<h1 class="font-serif text-[32px] leading-tight tracking-[-0.01em] text-ink">
				Publicaciones
			</h1>
			<p class="mt-3 text-[14px] leading-relaxed text-muted">
				Producción científica de la Facultad de Ingeniería indexada en Web of Science y
				Scopus. Puedes filtrar por año, línea de investigación o indexación.
			</p>
		</header>

		<ArchiveFilters
			bind:search={params.search}
			bind:year={params.yearFrom}
			bind:journalKind={params.journalKind}
			bind:researchLineId={params.researchLineId}
			bind:departmentId={params.departmentId}
			bind:careerId={params.careerId}
			{years}
			onClear={() => params.reset()}
		/>

		{#if worksQuery.isPending}
			<div class="flex items-center justify-center py-16">
				<Loader class="size-6 animate-spin text-muted" />
			</div>
		{:else if worksQuery.isError}
			<div class="flex flex-col items-center justify-center py-16 text-center">
				<CircleAlert class="size-8 text-red-500" />
				<p class="mt-3 text-sm text-muted">Error al cargar las publicaciones.</p>
			</div>
		{:else}
			<PublicationLedger works={visible} />

			<div class="flex flex-col items-center gap-2 border-t border-line py-6">
				<p class="text-[11px] tracking-[0.14em] text-muted uppercase">
					Mostrando {visible.length} de {filtered.length}
				</p>
				{#if visible.length < filtered.length}
					<button
						type="button"
						class="text-[13px] text-corp-blue underline decoration-corp-blue/30 underline-offset-4 transition hover:decoration-corp-blue"
						onclick={() => (shown += 30)}
					>
						Cargar más publicaciones
					</button>
				{/if}
			</div>
		{/if}
	</div>

	<SiteFooter />
</div>
