<script lang="ts">
	import type { CollaborationWorkRefDTO } from "$collaborations/dtos"

	import { FileText } from "@lucide/svelte"
	import { goto } from "$app/navigation"

	import Dialog from "$shared/components/ui/dialog.svelte"
	import HtmlRenderer from "$shared/components/ui/html-renderer.svelte"
	import { authStore } from "$lib/auth/store.svelte"

	interface Props {
		open: boolean
		works: CollaborationWorkRefDTO[] | null
		coauthor: string | null
		coauthorId: string | null
	}

	let { open = $bindable(false), works, coauthor, coauthorId }: Props = $props()

	const profileHref = $derived(
		coauthorId
			? `${authStore.isAuthenticated ? "/academics" : "/public/academics"}/${coauthorId}`
			: "#",
	)
</script>

<Dialog
	bind:open
	title="Publicaciones compartidas"
	description={coauthor ? `Colaboración con ${coauthor}` : undefined}
	class="max-w-xl"
>
	{#if !works || works.length === 0}
		<p class="py-8 text-center text-sm text-muted">No hay publicaciones para mostrar.</p>
	{:else}
		<ul class="divide-y divide-line">
			{#each works as work (work.id)}
				<li>
					<button
						type="button"
						class="group flex w-full items-start gap-3 px-1 py-3 text-left transition-colors"
						onclick={() => goto(`/works/${work.id}`)}
					>
						<span
							class="mt-0.5 flex size-8 shrink-0 items-center justify-center rounded-sm border border-line text-muted"
						>
							<FileText class="size-4" />
						</span>
						<span class="min-w-0 flex-1">
							<span
								class="block font-serif text-[14px] leading-snug text-ink group-hover:text-corp-blue"
							>
								<HtmlRenderer html={work.title} />
							</span>
							{#if work.publicationYear}
								<span class="mt-0.5 block text-xs text-muted tabular-nums">
									{work.publicationYear}
								</span>
							{/if}
						</span>
					</button>
				</li>
			{/each}
		</ul>
	{/if}

	{#if coauthor && coauthorId}
		<div class="mt-2 flex items-center justify-end border-t border-line pt-3">
			<a
				href={profileHref}
				class="text-xs text-muted underline decoration-line underline-offset-4 transition hover:text-ink hover:decoration-ink"
			>
				Ir al perfil académico de {coauthor}
			</a>
		</div>
	{/if}
</Dialog>
