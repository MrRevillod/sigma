<script lang="ts">
	import { ExternalLink } from "@lucide/svelte"

	import type { AuthorshipDTO } from "$works/dtos"

	import { authStore } from "$auth/store.svelte"
	import { displayName } from "$catalog/utils"
	import { AuthorshipPositionValue } from "$works/value-objects/position.value"

	interface Props {
		authors: AuthorshipDTO[]
	}

	let { authors }: Props = $props()
</script>

<ul class="border-y border-line">
	{#each authors as author, index (author.orcid)}
		<li
			class="flex flex-col gap-2 border-b border-line py-3 last:border-b-0 sm:flex-row sm:items-start sm:justify-between sm:gap-6"
		>
			<div class="min-w-0">
				<p class="text-[14px] leading-snug text-ink">
					{displayName(author.name)}
					{#if author.isCorresponding}
						<span
							class="ml-2 align-middle text-[11px] font-medium tracking-wide text-corp-blue uppercase"
						>
							Correspondiente
						</span>
					{/if}
				</p>
				<p class="mt-0.5 truncate text-[12px] text-muted">
					{AuthorshipPositionValue.labelFor(index)}
					{#if author.affiliations.length > 0}
						· {author.affiliations[0]}
					{/if}
				</p>
			</div>

			<div class="flex shrink-0 flex-wrap items-center gap-x-4 gap-y-1 text-[12px]">
				{#if author.isExternal}
					<span class="tracking-[0.08em] text-muted uppercase">Externo</span>
				{/if}
				{#if !author.isExternal && author.academicId}
					<a
						href={authStore.isAuthenticated
							? `/academics/${author.academicId}`
							: `/public/academics/${author.academicId}`}
						class="inline-flex min-h-6 items-center text-corp-blue underline decoration-corp-blue/30 underline-offset-2 transition hover:decoration-corp-blue"
					>
						Perfil
					</a>
				{/if}
				<a
					href={author.orcid}
					target="_blank"
					rel="noopener"
					class="inline-flex min-h-6 items-center gap-1 text-muted underline decoration-line underline-offset-2 transition hover:text-ink hover:decoration-ink"
				>
					ORCID
					<ExternalLink class="size-3" />
				</a>
			</div>
		</li>
	{/each}
</ul>
