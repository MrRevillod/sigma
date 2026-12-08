<script lang="ts">
	import { BookOpen, CircleAlert, Loader } from "@lucide/svelte"

	import { useWorksByAcademicQuery } from "$works/queries"

	interface Props {
		academicId: string
		selectedWorkId?: string | null
		onSelect: (workId: string) => void
	}

	let { academicId, selectedWorkId = null, onSelect }: Props = $props()

	const worksQuery = useWorksByAcademicQuery(() => academicId)
</script>

<div class="flex flex-col border-y border-line">
	<div class="flex shrink-0 items-baseline justify-between gap-2 border-b border-line py-3">
		<span class="flex items-center gap-2 font-serif text-[17px] leading-none text-ink">
			<BookOpen class="size-3.5 shrink-0 text-muted" />
			Publicaciones
		</span>
		{#if worksQuery.data}
			<span class="text-[11px] text-muted tabular-nums">{worksQuery.data.length}</span>
		{/if}
	</div>

	<div>
		{#if worksQuery.isPending}
			<div class="flex justify-center py-10">
				<Loader class="size-5 animate-spin text-muted" />
			</div>
		{:else if worksQuery.isError}
			<div class="flex flex-col items-center px-4 py-10 text-center">
				<CircleAlert class="size-6 text-red-500" />
				<p class="mt-2 text-sm text-muted">Error al cargar las publicaciones.</p>
			</div>
		{:else if !worksQuery.data || worksQuery.data.length === 0}
			<div class="flex flex-col items-center px-4 py-10 text-center">
				<p class="text-sm text-muted">No se encontraron publicaciones para editar.</p>
			</div>
		{:else}
			<div>
				{#each worksQuery.data as work (work.id)}
					<button
						type="button"
						onclick={() => onSelect(work.id)}
						aria-pressed={selectedWorkId === work.id}
						class="w-full border-b border-line px-1 py-3 text-left transition-colors last:border-b-0 focus-visible:ring-2 focus-visible:ring-corp-blue/30 {selectedWorkId ===
						work.id
							? 'bg-paper-deep'
							: 'hover:bg-paper-deep/60'}"
					>
						<p class="line-clamp-2 text-[13px] leading-snug text-ink">
							{work.title}
						</p>
						{#if work.publicationYear}
							<p class="mt-1 text-[11px] text-muted tabular-nums">
								{work.publicationYear}
							</p>
						{/if}
					</button>
				{/each}
			</div>
		{/if}
	</div>
</div>
