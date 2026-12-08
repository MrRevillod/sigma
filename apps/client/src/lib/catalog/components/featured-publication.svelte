<script lang="ts">
	import { ExternalLink } from "@lucide/svelte"

	import type { Work, WorkDetail } from "$works/entity"

	import { authorLine, kindLabel, truncate } from "$catalog/utils"
	import HtmlRenderer from "$shared/components/ui/html-renderer.svelte"

	interface Props {
		work: Work
		detail?: WorkDetail | null
	}

	let { work, detail = null }: Props = $props()

	const doi = $derived(detail?.doi ?? work.doi)
	const authors = $derived(detail?.authorships ?? [])
	const abstract = $derived(truncate(detail?.abstractText ?? work.abstractText, 520))
	const keywords = $derived(detail?.keywords.slice(0, 5).map((keyword) => keyword.name) ?? [])
	const abstractLabel = $derived(
		work.lang?.toLowerCase().startsWith("en") ? "Abstract" : "Resumen",
	)
	const meta = $derived(
		[
			detail?.source?.name,
			work.publicationYear,
			kindLabel(work.journalKind.code),
			work.researchLineName,
		]
			.filter(Boolean)
			.join("  ·  "),
	)
</script>

<section class="py-10 sm:py-12">
	<div class="grid gap-x-12 gap-y-8 lg:grid-cols-[minmax(0,1.55fr)_minmax(0,1fr)]">
		<div>
			<h1
				class="font-serif text-[30px] leading-[1.16] tracking-[-0.01em] text-ink sm:text-[38px]"
			>
				<HtmlRenderer tag="span" html={work.title} />
			</h1>

			{#if authors.length > 0}
				<p class="mt-5 text-[13px] leading-relaxed text-ink/80">
					{authorLine(authors, 5)}
				</p>
			{/if}

			<p class="mt-2 text-[12px] text-muted">{meta}</p>

			<div class="mt-6 flex flex-wrap items-center gap-x-6 gap-y-3 text-[13px]">
				<a
					href={`/works/${work.id}`}
					class="inline-flex h-9 items-center rounded-sm bg-corp-blue px-4 text-[13px] font-medium text-white transition-colors hover:bg-[#00679e] focus-visible:ring-2 focus-visible:ring-corp-blue/30 focus-visible:outline-none"
				>
					Ver publicación
				</a>
				{#if doi}
					<a
						href={doi}
						target="_blank"
						rel="noopener"
						class="inline-flex min-h-6 items-center gap-1 text-muted underline decoration-line underline-offset-4 transition hover:text-ink hover:decoration-ink"
					>
						Ver DOI
						<ExternalLink class="size-3" />
					</a>
				{/if}
				<a
					href={work.openalexId}
					target="_blank"
					rel="noopener"
					class="inline-flex min-h-6 items-center gap-1 text-muted underline decoration-line underline-offset-4 transition hover:text-ink hover:decoration-ink"
				>
					OpenAlex
					<ExternalLink class="size-3" />
				</a>
			</div>
		</div>

		<aside class="border-t border-line pt-5 lg:border-t-0 lg:border-l lg:pt-0 lg:pl-10">
			<h2 class="text-[11px] font-medium tracking-[0.18em] text-muted uppercase">
				{abstractLabel}
			</h2>
			<p class="mt-3 max-w-[62ch] font-serif text-[15px] leading-[1.7] text-ink/85">
				{abstract || "Resumen no disponible."}
			</p>

			{#if keywords.length > 0}
				<p class="mt-5 text-[11px] font-medium tracking-[0.18em] text-muted uppercase">
					Temas
				</p>
				<div class="mt-2 flex flex-wrap gap-x-3 gap-y-1 text-[12px] text-muted">
					{#each keywords as keyword (keyword)}
						<span>{keyword}</span>
					{/each}
				</div>
			{/if}
		</aside>
	</div>
</section>
