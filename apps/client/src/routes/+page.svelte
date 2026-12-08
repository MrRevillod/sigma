<script lang="ts">
	import { page } from "$app/state"
	import { useWorkDetailQuery, useWorksQuery } from "$works/queries"
	import { countByResearchLine } from "$catalog/utils"
	import { CircleAlert, ExternalLink, Loader } from "@lucide/svelte"

	import FeaturedPublication from "$catalog/components/featured-publication.svelte"
	import CatalogLine from "$catalog/components/catalog-line.svelte"
	import PublicationLedger from "$catalog/components/publication-ledger.svelte"
	import ResearchLinesList from "$catalog/components/research-lines-list.svelte"
	import SiteFooter from "$catalog/components/site-footer.svelte"
	import SectionHeading from "$catalog/components/section-heading.svelte"

	const worksQuery = useWorksQuery(() => ({ size: 1000 }))

	const works = $derived(worksQuery.data ?? [])
	const sortedWorks = $derived(
		[...works].sort((a, b) => {
			const dateA = a.publicationDate ?? ""
			const dateB = b.publicationDate ?? ""
			if (dateA !== dateB) return dateB.localeCompare(dateA)
			return (b.publicationYear ?? 0) - (a.publicationYear ?? 0)
		}),
	)
	const featured = $derived(
		sortedWorks.find((work) => work.abstractText) ?? sortedWorks[0] ?? null,
	)
	const featuredQuery = useWorkDetailQuery(() => featured?.id ?? "")
	const featuredDetail = $derived(featuredQuery.data ?? null)

	const allLines = $derived(countByResearchLine(works))
	const lines = $derived(allLines.filter((line) => line.name.toLowerCase() !== "sin asignar"))
	const latest = $derived(sortedWorks.slice(0, 8))

	const stats = $derived({
		total: works.length,
		wos: works.filter((work) => work.journalKind.code === "wos").length,
		scopus: works.filter((work) => work.journalKind.code === "scopus").length,
		lines: lines.length,
	})

	$effect(() => {
		const hash = page.url.hash
		if (!hash || works.length === 0) return

		const id = decodeURIComponent(hash.slice(1))
		const scrollToTarget = () => {
			const main = document.querySelector("main")
			const target = document.getElementById(id)
			if (!main || !target) return

			const offset = target.getBoundingClientRect().top - main.getBoundingClientRect().top
			if (Math.abs(offset) < 4) return

			target.scrollIntoView({ block: "start" })
		}

		const timers = [0, 60, 180, 360].map((delay) => setTimeout(scrollToTarget, delay))

		return () => timers.forEach(clearTimeout)
	})
</script>

<svelte:head>
	<title>Publicaciones Académicas · Facultad de Ingeniería UCT</title>
</svelte:head>

<div class="bg-paper">
	<div class="mx-auto max-w-6xl px-6">
		{#if worksQuery.isPending}
			<div class="flex min-h-[60vh] items-center justify-center">
				<Loader class="size-6 animate-spin text-muted" />
			</div>
		{:else if worksQuery.isError}
			<div class="flex min-h-[60vh] flex-col items-center justify-center text-center">
				<CircleAlert class="size-8 text-red-500" />
				<p class="mt-3 text-sm text-muted">Error al cargar las publicaciones.</p>
			</div>
		{:else if works.length === 0}
			<div class="flex min-h-[60vh] flex-col items-center justify-center text-center">
				<p class="text-sm text-ink">Todavía no hay publicaciones registradas.</p>
				<p class="mt-1 text-xs text-muted">
					El catálogo se irá poblando a medida que se sincronicen los perfiles ORCID.
				</p>
			</div>
		{:else}
			{#if featured}
				<FeaturedPublication work={featured} detail={featuredDetail} />
			{/if}

			<CatalogLine
				total={stats.total}
				wos={stats.wos}
				scopus={stats.scopus}
				lines={stats.lines}
			/>

			<section class="py-12">
				<SectionHeading
					title="Últimas incorporaciones"
					href="/works"
					linkLabel="Todas las publicaciones"
				/>
				<PublicationLedger works={latest} />
			</section>

			<section id="lineas" class="pb-12">
				<h2 class="font-serif text-[22px] leading-none text-ink">
					Líneas de investigación
				</h2>
				<ResearchLinesList {lines} />
			</section>

			<section id="acerca" class="border-t border-line py-12">
				<div class="grid gap-8 lg:grid-cols-[minmax(0,1fr)_280px]">
					<div class="max-w-[55ch]">
						<h2 class="font-serif text-[28px] leading-tight text-ink">
							Acerca del sistema
						</h2>
						<p class="mt-4 font-serif text-[16px] leading-[1.75] text-ink/85">
							Publicaciones Académicas es el sistema de gestión y análisis de la
							producción científica de la Facultad de Ingeniería de la Universidad
							Católica de Temuco. Permite explorar publicaciones, perfiles académicos
							y líneas de investigación, y enlaza cada registro con su DOI o con la
							fuente original.
						</p>
						<p class="mt-3 text-[13px] leading-relaxed text-muted">
							Los metadatos provienen de OpenAlex y ORCID. Cada ficha indica la
							indexación de la publicación y, cuando está disponible, el enlace al
							texto completo.
						</p>
					</div>

					<aside
						class="border-t border-line pt-5 lg:border-t-0 lg:border-l lg:pt-0 lg:pl-8"
					>
						<p class="text-[11px] font-medium tracking-[0.18em] text-muted uppercase">
							Institucional
						</p>
						<dl class="mt-3 space-y-2 text-[13px]">
							<div>
								<dt class="text-muted">Institución</dt>
								<dd class="text-ink">Universidad Católica de Temuco</dd>
							</div>
							<div>
								<dt class="text-muted">Facultad</dt>
								<dd class="text-ink">Ingeniería</dd>
							</div>
							<div>
								<dt class="text-muted">Metadatos</dt>
								<dd class="text-ink">OpenAlex y ORCID</dd>
							</div>
						</dl>
						<a
							href="https://facultadingenieria.uct.cl"
							target="_blank"
							rel="noopener"
							class="mt-4 inline-flex items-center gap-1 text-[12px] text-corp-blue underline decoration-corp-blue/30 underline-offset-4 transition hover:decoration-corp-blue"
						>
							Sitio de la Facultad
							<ExternalLink class="size-3" />
						</a>
					</aside>
				</div>
			</section>
		{/if}
	</div>

	<SiteFooter />
</div>
