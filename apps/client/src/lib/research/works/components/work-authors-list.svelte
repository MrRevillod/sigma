<script lang="ts">
	import { Building2, ChevronDown, ExternalLink } from "@lucide/svelte"

	import type { AuthorshipDTO } from "$works/dtos"
	import { FullName } from "$shared/value-objects/full-name.value"
	import { authStore } from "$lib/auth/store.svelte"
	import { AuthorshipPositionValue } from "$works/value-objects/position.value"

	import Badge from "$shared/components/ui/badge.svelte"

	interface Props {
		authors: AuthorshipDTO[]
	}

	let { authors }: Props = $props()

	let expandedAffiliationAuthor = $state<string | null>(null)

	function toggleAffiliations(orcid: string) {
		expandedAffiliationAuthor = expandedAffiliationAuthor === orcid ? null : orcid
	}
</script>

<ul class="border-y border-line">
	{#each authors as auth, index (auth.orcid)}
		<li
			class="flex flex-col gap-2 border-b border-line py-3 last:border-b-0 sm:flex-row sm:items-start sm:justify-between sm:gap-6"
		>
			<div class="min-w-0">
				<p class="flex flex-wrap items-center gap-2 text-[14px] leading-snug text-ink">
					<span class="min-w-0 truncate">
						{FullName.fromFullString(auth.name)}
					</span>
					{#if auth.isCorresponding}
						<Badge variant="base">Correspondiente</Badge>
					{/if}
					{#if auth.isExternal}
						<Badge variant="default">Externo</Badge>
					{/if}
				</p>
				<p class="mt-0.5 text-[11px] text-muted">
					{AuthorshipPositionValue.labelFor(index)}
				</p>

				{#if auth.affiliations.length > 0}
					<button
						type="button"
						class="mt-1.5 inline-flex items-center gap-1 text-[11px] tracking-[0.08em] text-muted uppercase transition-colors hover:text-ink"
						onclick={() => toggleAffiliations(auth.orcid)}
						aria-expanded={expandedAffiliationAuthor === auth.orcid}
					>
						Afiliaciones
						<ChevronDown
							class={`size-3.5 transition-transform ${
								expandedAffiliationAuthor === auth.orcid ? "rotate-180" : ""
							}`}
						/>
					</button>

					{#if expandedAffiliationAuthor === auth.orcid}
						<ul class="mt-2 space-y-1 border-l border-line pl-3">
							{#each auth.affiliations as aff, i (i)}
								<li class="flex items-start gap-1.5 text-xs text-muted">
									<Building2 class="mt-0.5 size-3 shrink-0" />
									<span class="min-w-0 flex-1 truncate" title={aff}>{aff}</span>
								</li>
							{/each}
						</ul>
					{/if}
				{/if}
			</div>

			<div class="flex shrink-0 flex-wrap items-center gap-x-4 gap-y-1 text-[11px]">
				{#if !auth.isExternal && auth.academicId}
					<a
						href={authStore.isAuthenticated
							? `/academics/${auth.academicId}`
							: `/public/academics/${auth.academicId}`}
						class="text-corp-blue underline decoration-corp-blue/30 underline-offset-2 transition hover:decoration-corp-blue"
						title="Ir al perfil académico"
					>
						Perfil
					</a>
				{/if}
				<a
					href={auth.orcid}
					target="_blank"
					rel="noopener"
					class="inline-flex items-center gap-1 text-muted underline decoration-line underline-offset-2 transition hover:text-ink hover:decoration-ink"
					title={auth.orcid}
				>
					{auth.orcid}
					<ExternalLink class="size-3" />
				</a>
			</div>
		</li>
	{/each}
</ul>
