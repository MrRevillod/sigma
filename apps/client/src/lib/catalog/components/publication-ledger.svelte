<script lang="ts">
	import { ExternalLink } from "@lucide/svelte"

	import type { Work } from "$works/entity"

	import { doiLabel } from "$catalog/utils"
	import HtmlRenderer from "$shared/components/ui/html-renderer.svelte"
	import IndexationBadge from "./indexation-badge.svelte"

	interface Props {
		works: Work[]
		emptyLabel?: string
	}

	let { works, emptyLabel = "No hay publicaciones para mostrar." }: Props = $props()
</script>

{#if works.length === 0}
	<p class="border-t border-line py-8 text-center text-sm text-muted">{emptyLabel}</p>
{:else}
	<table class="hidden w-full text-left md:table">
		<thead>
			<tr class="text-[11px] tracking-[0.14em] text-muted uppercase">
				<th class="w-16 py-3 font-normal">Año</th>
				<th class="py-3 font-normal">Título</th>
				<th class="w-56 py-3 font-normal">Línea de investigación</th>
				<th class="w-32 py-3 text-right font-normal">Indexación</th>
			</tr>
		</thead>
		<tbody>
			{#each works as work (work.id)}
				<tr class="border-t border-line transition-colors hover:bg-paper-deep/60">
					<td class="py-3 align-top text-[12px] text-muted tabular-nums">
						{work.publicationYear ?? "—"}
					</td>
					<td class="py-3 pr-6 align-top">
						<a
							href={`/works/${work.id}`}
							class="block min-h-6 font-medium text-[15px] leading-snug text-ink underline decoration-transparent underline-offset-2 transition hover:decoration-ink"
						>
							<HtmlRenderer tag="span" html={work.title} />
						</a>
						{#if work.doi}
							<a
								href={work.doi}
								target="_blank"
								rel="noopener"
								class="mt-1 block min-h-6 truncate text-[12px] text-muted underline decoration-line underline-offset-2 transition hover:text-ink hover:decoration-ink"
							>
								{doiLabel(work.doi)}
							</a>
						{/if}
					</td>
					<td class="hidden py-3 pr-4 align-top text-[12px] text-muted md:table-cell">
						{work.researchLineName ?? "—"}
					</td>
					<td class="py-3 text-right align-top">
						<IndexationBadge code={work.journalKind.code} />
					</td>
				</tr>
			{/each}
		</tbody>
	</table>

	<div class="md:hidden">
		{#each works as work (work.id)}
			<article class="border-t border-line py-4">
				<div class="flex items-baseline gap-2 text-[11px] text-muted">
					<span class="tabular-nums">{work.publicationYear ?? "—"}</span>
					<span class="text-line">/</span>
					<span class="truncate">{work.researchLineName ?? "Sin línea"}</span>
				</div>
				<a
					href={`/works/${work.id}`}
					class="mt-1.5 block min-h-6 font-medium text-[16px] leading-snug text-ink"
				>
					<HtmlRenderer tag="span" html={work.title} />
				</a>
				<div class="mt-2 flex items-center justify-between gap-3">
					<IndexationBadge code={work.journalKind.code} />
					{#if work.doi}
						<a
							href={work.doi}
							target="_blank"
							rel="noopener"
							class="inline-flex min-h-6 items-center gap-1 text-[12px] text-muted underline decoration-line underline-offset-2"
						>
							DOI
							<ExternalLink class="size-3" />
						</a>
					{/if}
				</div>
			</article>
		{/each}
	</div>
{/if}
