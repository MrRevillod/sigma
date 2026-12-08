<script lang="ts">
	import { toast } from "svelte-sonner"
	import { queryClient } from "$shared/http/tanstack"
	import { Loader, Trash2, GripVertical, Info } from "@lucide/svelte"

	import { classificationService } from "$research/classification/service"
	import { useAllSubfieldsQuery, useResearchLinesQuery } from "$research/classification/queries"
	import ResearchLinesInfoDialog from "$research/classification/components/research-lines-info-dialog.svelte"

	const subfieldsQuery = useAllSubfieldsQuery()
	const researchLinesQuery = useResearchLinesQuery()

	let draggingId = $state<string | null>(null)
	let showInfo = $state(false)

	interface AdminLine {
		id: string
		name: string
		slug: string
		subfields: { subfieldOpenalexId: string; subfieldName: string }[]
	}

	const lines = $derived.by<AdminLine[]>(() => {
		const subfields = subfieldsQuery.data ?? []
		const researchLines = researchLinesQuery.data ?? []
		const unassigned = researchLines.find((l) => l.slug === "sin-asignar")

		const byId: Record<string, AdminLine> = {}
		for (const line of researchLines) byId[line.id] = { ...line, subfields: [] }

		for (const sf of subfields) {
			const target =
				byId[sf.researchLineId ?? ""] ?? (unassigned ? byId[unassigned.id] : undefined)
			if (target)
				target.subfields.push({ subfieldOpenalexId: sf.openalexId, subfieldName: sf.name })
		}

		return Object.values(byId).map((line) => ({
			...line,
			subfields: [...line.subfields].sort((a, b) =>
				a.subfieldName.localeCompare(b.subfieldName),
			),
		}))
	})

	function invalidateAdmin() {
		void queryClient.invalidateQueries({ queryKey: ["research-lines"] })
		void queryClient.invalidateQueries({ queryKey: ["research-subfields"] })
	}

	function handleDragStart(e: DragEvent, subfieldOpenalexId: string) {
		if (!e.dataTransfer) return
		e.dataTransfer.setData("text/plain", subfieldOpenalexId)
		e.dataTransfer.effectAllowed = "move"
		draggingId = subfieldOpenalexId
	}

	function handleDragEnd() {
		draggingId = null
	}

	function handleDragOver(e: DragEvent) {
		if (!e.dataTransfer) return
		e.preventDefault()
		e.dataTransfer.dropEffect = "move"
	}

	async function handleDrop(e: DragEvent, targetLineId: string) {
		e.preventDefault()
		if (!e.dataTransfer) return
		const subfieldId = e.dataTransfer.getData("text/plain")
		if (!subfieldId || subfieldId === "unknown") return

		try {
			await classificationService.updateMapping(subfieldId, targetLineId)
			toast.success("Subfield movido correctamente")
			invalidateAdmin()
		} catch {
			toast.error("Error al mover el subfield")
		}

		draggingId = null
	}

	async function handleDelete(lineId: string, subfieldOpenalexId: string) {
		const sinAsignar = researchLinesQuery.data?.find((l) => l.slug === "sin-asignar")
		if (!sinAsignar) return
		if (lineId === sinAsignar.id) return

		try {
			await classificationService.updateMapping(subfieldOpenalexId, sinAsignar.id)
			toast.success("Subfield movido a Sin Asignar")
			invalidateAdmin()
		} catch {
			toast.error("Error al eliminar el subfield")
		}
	}
</script>

<div class="mx-auto flex max-w-[1200px] flex-col">
	<div class="mb-5 flex items-start justify-between gap-4 border-b border-line pb-4">
		<div>
			<h1 class="font-serif text-[26px] leading-tight text-ink sm:text-[30px]">
				Líneas de Investigación
			</h1>
			<p class="mt-1 text-sm text-muted">
				Arrastra subfields entre líneas para reasignarlos.
			</p>
		</div>
		<button
			type="button"
			class="flex size-9 shrink-0 items-center justify-center rounded-sm text-muted transition-colors hover:bg-paper-deep hover:text-ink"
			title="Cómo funciona la clasificación"
			aria-label="Cómo funciona la clasificación"
			onclick={() => (showInfo = true)}
		>
			<Info class="size-5" />
		</button>
	</div>

	{#if researchLinesQuery.isPending || subfieldsQuery.isPending}
		<div class="flex min-h-[40vh] items-center justify-center">
			<Loader class="size-6 animate-spin text-muted" />
		</div>
	{:else if researchLinesQuery.isError || subfieldsQuery.isError}
		<p class="min-h-[40vh] text-center text-sm text-red-500">
			Error al cargar las líneas de investigación.
		</p>
	{:else}
		<div
			class="flex h-[calc(100dvh/var(--ui-scale)-18rem)] min-h-[20rem] gap-4 overflow-x-auto pb-4"
			style="scrollbar-width: thin; scrollbar-color: oklch(0.87 0.01 258.34) transparent;"
		>
			{#each lines as line (line.id)}
				<div
					class="group/col flex w-72 shrink-0 flex-col border-t-2 border-corp-blue bg-paper"
				>
					<div class="border-b border-line px-3 py-2.5">
						<div class="flex items-center justify-between gap-2">
							<h2 class="truncate text-sm font-medium text-ink">
								{line.name}
							</h2>
							<span class="shrink-0 text-[11px] text-muted tabular-nums">
								{line.subfields.length}
							</span>
						</div>
					</div>

					<div
						role="region"
						class="min-h-0 flex-1 space-y-px overflow-y-auto p-2 {draggingId
							? 'bg-paper-deep'
							: ''}"
						ondragover={handleDragOver}
						ondrop={(e) => handleDrop(e, line.id)}
					>
						{#each line.subfields as sf (sf.subfieldOpenalexId)}
							{@const isDragging = draggingId === sf.subfieldOpenalexId}
							<div
								role="listitem"
								tabindex="-1"
								class="group relative cursor-grab border-b border-line bg-transparent px-2 py-2 text-sm transition-colors hover:bg-paper-deep {isDragging
									? 'opacity-40'
									: ''}"
								draggable={sf.subfieldOpenalexId !== "unknown"}
								ondragstart={(e) => handleDragStart(e, sf.subfieldOpenalexId)}
								ondragend={handleDragEnd}
							>
								<div class="flex items-start gap-1.5">
									<GripVertical
										class="mt-0.5 size-3 shrink-0 text-muted/40 group-hover:text-muted"
									/>
									<div class="min-w-0 flex-1">
										<p class="truncate text-[13px] font-medium text-ink">
											{sf.subfieldName}
										</p>
									</div>
									{#if sf.subfieldOpenalexId !== "unknown" && line.slug !== "sin-asignar"}
										<button
											type="button"
											title="Mover a Sin Asignar"
											class="shrink-0 p-0.5 text-muted/40 opacity-0 transition-colors hover:text-red-600 group-hover:opacity-100"
											onclick={() =>
												handleDelete(line.id, sf.subfieldOpenalexId)}
										>
											<Trash2 class="size-3.5" />
										</button>
									{/if}
								</div>
							</div>
						{/each}

						{#if line.subfields.length === 0}
							<p class="pt-4 text-center text-xs text-muted">Sin subfields</p>
						{/if}
					</div>
				</div>
			{/each}
		</div>
	{/if}
</div>

<ResearchLinesInfoDialog bind:open={showInfo} />
