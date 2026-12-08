<script lang="ts">
	import {
		Check,
		ChevronDown,
		CircleAlert,
		ExternalLink,
		FileText,
		Folder,
		FolderOpen,
		Loader,
		Network,
		Pencil,
		RotateCcw,
		Tag,
		TriangleAlert,
		X,
	} from "@lucide/svelte"

	import { page } from "$app/state"
	import { authStore } from "$auth/store.svelte"
	import { WORK_TYPE_LABELS } from "$works/dtos"
	import { useWorkDetailQuery, useWorksQuery } from "$works/queries"

	import { citationOf, displayName, formatLongDate, langLabel } from "$catalog/utils"
	import AuthorList from "$catalog/components/author-list.svelte"
	import CitationBlock from "$catalog/components/citation-block.svelte"
	import IndexationBadge from "$catalog/components/indexation-badge.svelte"
	import PublicationLedger from "$catalog/components/publication-ledger.svelte"
	import SiteFooter from "$catalog/components/site-footer.svelte"
	import SectionHeading from "$catalog/components/section-heading.svelte"

	import Dialog from "$shared/components/ui/dialog.svelte"
	import HtmlRenderer from "$shared/components/ui/html-renderer.svelte"
	import WorkEditForm from "$works/components/work-edit-form.svelte"

	const id = $derived(page.params.id ?? "")

	const query = useWorkDetailQuery(() => id)

	const relatedQuery = useWorksQuery(() => ({
		size: 4,
		...(query.data?.researchLineId ? { researchLineId: query.data.researchLineId } : {}),
	}))

	const related = $derived((relatedQuery.data ?? []).filter((work) => work.id !== id).slice(0, 3))

	const citation = $derived(
		query.data
			? citationOf({
					authors: query.data.authorships.map((author) => displayName(author.name)),
					year: query.data.publicationYear,
					title: query.data.title,
					source: query.data.source?.name,
					doi: query.data.doi,
				})
			: "",
	)

	let editing = $state(false)
	let editSubmit = $state<(() => Promise<void>) | null>(null)
	let editRestore = $state<(() => Promise<void>) | null>(null)
	let showRestoreConfirm = $state(false)
	let isSaving = $state(false)
	let expandedTopicId = $state<string | null>(null)

	function toggleTopic(topicId: string) {
		expandedTopicId = expandedTopicId === topicId ? null : topicId
	}

	async function confirmRestore() {
		showRestoreConfirm = false
		await editRestore?.()
	}
</script>

<svelte:head>
	<title
		>{query.data?.title
			? `${query.data.title} · Publicaciones Académicas`
			: "Publicación · Publicaciones Académicas"}</title
	>
</svelte:head>

<div class="bg-paper">
	<div class="mx-auto max-w-6xl px-6 pt-4 pb-8">
		{#if query.isPending}
			<div class="flex justify-center py-16">
				<Loader class="size-6 animate-spin text-muted" />
			</div>
		{:else if query.isError || !query.data}
			<div class="flex flex-col items-center py-16 text-center">
				<CircleAlert class="size-8 text-red-500" />
				<p class="mt-3 text-sm text-muted">Error al cargar la obra.</p>
			</div>
		{:else}
			{@const work = query.data}
			<div class="flex flex-wrap items-center justify-between gap-3 border-line pt-6">
				<div class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1">
					<nav class="flex items-center gap-2 text-[11px] text-muted">
						<a
							href="/works"
							class="underline decoration-line underline-offset-2 transition hover:text-ink"
						>
							Publicaciones
						</a>
						<span class="text-line">/</span>
						<span>Publicación</span>
					</nav>

					{#if work.researchLineName}
						<span class="text-line" aria-hidden="true">·</span>
						<span
							class="text-[11px] font-medium tracking-[0.14em] text-corp-blue uppercase"
						>
							{work.researchLineName}
						</span>
					{/if}
				</div>

				{#if editing}
					<div class="flex flex-wrap items-center gap-2">
						<button
							type="button"
							onclick={() => (showRestoreConfirm = true)}
							disabled={isSaving}
							class="inline-flex items-center gap-1.5 rounded-sm border border-red-200 px-3 py-1.5 text-[12px] font-medium text-red-600 transition-colors hover:border-red-300 hover:bg-red-50 disabled:pointer-events-none disabled:opacity-50"
						>
							<RotateCcw class="size-3.5" />
							Restaurar
						</button>
						<button
							type="button"
							onclick={() => (editing = false)}
							disabled={isSaving}
							class="inline-flex items-center gap-1.5 rounded-sm border border-line px-3 py-1.5 text-[12px] font-medium text-muted transition-colors hover:border-ink/30 hover:text-ink disabled:pointer-events-none disabled:opacity-50"
						>
							<X class="size-3.5" />
							Cancelar
						</button>
						<button
							type="button"
							onclick={() => editSubmit?.()}
							disabled={isSaving}
							class="inline-flex items-center gap-1.5 rounded-sm bg-corp-blue px-3 py-1.5 text-[12px] font-medium text-white transition-colors hover:bg-corp-blue/90 disabled:pointer-events-none disabled:opacity-60"
						>
							<Check class="size-3.5" />
							{isSaving ? "Guardando…" : "Guardar"}
						</button>
					</div>
				{:else if authStore.isAuthenticated}
					<button
						type="button"
						onclick={() => (editing = true)}
						class="inline-flex items-center gap-1.5 rounded-sm border border-line px-3 py-1.5 text-[12px] font-medium text-muted transition-colors hover:border-corp-blue/30 hover:text-corp-blue"
					>
						<Pencil class="size-3.5" />
						Editar
					</button>
				{/if}
			</div>

			{#if editing}
				<WorkEditForm
					{work}
					bind:submit={editSubmit}
					bind:restore={editRestore}
					bind:isSaving
					onSaved={() => (editing = false)}
				/>
			{:else}
				<article>
					<header class="pt-8">
						<h1
							class="mt-3 font-serif text-[30px] leading-[1.18] tracking-[-0.01em] text-ink sm:text-[38px]"
						>
							<HtmlRenderer tag="span" html={work.title} />
						</h1>

						<div
							class="mt-4 flex flex-wrap items-center gap-x-4 gap-y-2 text-[12px] text-muted"
						>
							{#if work.source}
								<span>{work.source.name}</span>
								<span class="text-line">·</span>
							{/if}
							{#if work.publicationYear}
								<span class="tabular-nums">{work.publicationYear}</span>
								<span class="text-line">·</span>
							{/if}
							{#if work.publicationDate}
								<span>{formatLongDate(work.publicationDate)}</span>
								<span class="text-line">·</span>
							{/if}
							<IndexationBadge code={work.journalKind.code} />
							{#if work.isPublished}
								<span class="tracking-[0.08em] text-corp-blue uppercase"
									>Publicado</span
								>
							{:else if work.isAccepted}
								<span class="tracking-[0.08em] uppercase">Aceptado</span>
							{/if}
						</div>
					</header>

					<div class="mt-10 grid gap-12 lg:grid-cols-[minmax(0,1fr)_300px]">
						<div class="min-w-0 space-y-10">
							<section>
								<h2
									class="mb-3 flex items-baseline gap-2 text-[11px] font-medium tracking-[0.18em] text-muted uppercase"
								>
									Resumen
									{#if work.isFieldOverridden("abstractText")}
										<span class="text-[11px] font-normal italic text-corp-blue">
											(editado)
										</span>
									{/if}
								</h2>
								{#if work.abstractText}
									<HtmlRenderer
										tag="p"
										html={work.abstractText}
										class="max-w-[68ch] text-pretty font-serif text-[17px] leading-[1.75] text-ink/90"
									/>
								{:else}
									<p class="text-sm italic text-muted">
										No se encuentra disponible. Puedes añadirlo manualmente
										editando esta publicación.
									</p>
								{/if}
							</section>

							{#if work.authorships.length > 0}
								<section>
									<h2
										class="mb-3 flex items-baseline gap-2 text-[11px] font-medium tracking-[0.18em] text-muted uppercase"
									>
										Autores
										<span class="text-[11px] font-normal text-muted">
											{work.authorships.length}
										</span>
									</h2>
									<AuthorList authors={work.authorships} />
								</section>
							{/if}

							{#if work.topics.length > 0}
								<section>
									<h2
										class="mb-3 flex items-baseline gap-1.5 text-[11px] font-medium tracking-[0.18em] text-muted uppercase"
									>
										<Network class="size-3" />
										Topics
									</h2>
									<div class="space-y-1">
										{#each work.topics as topic (topic.topicId)}
											<div>
												<button
													type="button"
													class="flex w-full items-center gap-2 py-1 text-left transition-colors hover:bg-paper-deep/60"
													onclick={() => toggleTopic(topic.topicId)}
													aria-expanded={expandedTopicId ===
														topic.topicId}
												>
													<span
														class="min-w-0 flex-1 truncate text-[13px] text-ink"
													>
														{topic.name}
													</span>
													<span
														class="shrink-0 text-[11px] text-muted tabular-nums"
													>
														{(topic.score * 100).toFixed(1)}%
													</span>
													<ChevronDown
														class={`size-3.5 shrink-0 text-muted transition-transform ${
															expandedTopicId === topic.topicId
																? "rotate-180"
																: ""
														}`}
													/>
												</button>

												{#if expandedTopicId === topic.topicId}
													<div
														class="mb-2 border-l border-line pl-3 text-[11px]"
													>
														<div
															class="flex items-center gap-1.5 py-0.5"
														>
															<FolderOpen
																class="size-3 shrink-0 text-muted"
															/>
															<span class="truncate text-muted">
																{topic.domainName}
															</span>
														</div>
														<div
															class="ml-1.5 border-l border-line pl-3"
														>
															<div
																class="flex items-center gap-1.5 py-0.5"
															>
																<Folder
																	class="size-3 shrink-0 text-muted"
																/>
																<span class="truncate text-muted">
																	{topic.fieldName}
																</span>
															</div>
															<div
																class="flex items-center gap-1.5 py-0.5"
															>
																<Folder
																	class="size-3 shrink-0 text-muted"
																/>
																<span class="truncate text-muted">
																	{topic.subfieldName}
																</span>
															</div>
															<div
																class="flex items-center gap-1.5 py-0.5"
															>
																<FileText
																	class="size-3 shrink-0 text-corp-blue/70"
																/>
																<span class="truncate text-ink">
																	{topic.name}
																</span>
															</div>
														</div>
													</div>
												{/if}
											</div>
										{/each}
									</div>
								</section>
							{/if}

							{#if work.keywords.length > 0}
								<section>
									<h2
										class="mb-3 flex items-baseline gap-1.5 text-[11px] font-medium tracking-[0.18em] text-muted uppercase"
									>
										<Tag class="size-3" />
										Palabras clave
									</h2>
									<div
										class="flex flex-wrap gap-x-4 gap-y-1.5 text-[12px] text-muted"
									>
										{#each work.keywords as keyword (keyword.keywordId)}
											<span>
												{keyword.name}
												<span class="text-[11px] text-muted tabular-nums">
													{(keyword.score * 100).toFixed(0)}%
												</span>
											</span>
										{/each}
									</div>
								</section>
							{/if}
						</div>

						<aside
							class="space-y-6 lg:sticky lg:top-6 lg:self-start lg:border-l lg:border-line lg:pl-8"
						>
							<section>
								<h2
									class="text-[11px] font-medium tracking-[0.18em] text-muted uppercase"
								>
									Ficha
								</h2>
								<dl class="mt-3 text-[12px]">
									<div
										class="grid grid-cols-[72px_1fr] gap-3 border-b border-line py-2"
									>
										<dt class="text-muted">Fuente</dt>
										<dd class="text-ink">{work.source?.name ?? "—"}</dd>
									</div>
									<div
										class="grid grid-cols-[72px_1fr] gap-3 border-b border-line py-2"
									>
										<dt class="text-muted">ISSN</dt>
										<dd class="text-ink">{work.source?.issn ?? "—"}</dd>
									</div>
									<div
										class="grid grid-cols-[72px_1fr] gap-3 border-b border-line py-2"
									>
										<dt class="text-muted">Año</dt>
										<dd class="text-ink tabular-nums">
											{work.publicationYear ?? "—"}
										</dd>
									</div>
									<div
										class="grid grid-cols-[72px_1fr] gap-3 border-b border-line py-2"
									>
										<dt class="text-muted">Indexación</dt>
										<dd>
											<IndexationBadge code={work.journalKind.code} />
											{#if work.isFieldOverridden("journalKind")}
												<span
													class="ml-1 text-[11px] italic text-corp-blue"
												>
													(editado)
												</span>
											{/if}
										</dd>
									</div>
									<div
										class="grid grid-cols-[72px_1fr] gap-3 border-b border-line py-2"
									>
										<dt class="text-muted">Línea</dt>
										<dd class="text-ink">{work.researchLineName ?? "—"}</dd>
									</div>
									<div
										class="grid grid-cols-[72px_1fr] gap-3 border-b border-line py-2"
									>
										<dt class="text-muted">Tipo</dt>
										<dd class="text-ink">
											{WORK_TYPE_LABELS[work.ty] ?? work.ty}
										</dd>
									</div>
									<div class="grid grid-cols-[72px_1fr] gap-3 py-2">
										<dt class="text-muted">Idioma</dt>
										<dd class="text-ink">{langLabel(work.lang)}</dd>
									</div>
								</dl>
							</section>

							<div class="space-y-2">
								{#if work.doi}
									<a
										href={work.doi}
										target="_blank"
										rel="noopener"
										class="flex w-full items-center justify-center gap-1.5 rounded-sm bg-corp-blue px-4 py-2.5 text-[12px] font-medium tracking-wide text-white transition-colors hover:bg-corp-blue/90"
									>
										Abrir DOI
										<ExternalLink class="size-3.5" />
									</a>
								{/if}
								<a
									href={work.openalexId}
									target="_blank"
									rel="noopener"
									class="flex w-full items-center justify-center gap-1.5 rounded-sm border border-line px-4 py-2.5 text-[12px] tracking-wide text-muted transition-colors hover:border-ink hover:text-ink"
								>
									Ver en OpenAlex
									<ExternalLink class="size-3.5" />
								</a>
							</div>

							<CitationBlock {citation} />
						</aside>
					</div>

					{#if related.length > 0 && work.researchLineId}
						<section class="mt-14">
							<SectionHeading
								title="También en esta línea"
								href={`/works?researchLineId=${work.researchLineId}`}
								linkLabel="Ver todas"
							/>
							<PublicationLedger works={related} />
						</section>
					{/if}
				</article>
			{/if}
		{/if}
	</div>

	<SiteFooter />
</div>

<Dialog
	bind:open={showRestoreConfirm}
	title="Restaurar valores originales"
	description="Esta acción no se puede deshacer."
	class="max-w-md"
>
	<div class="flex items-start gap-3">
		<div class="flex size-9 shrink-0 items-center justify-center rounded-full bg-red-50">
			<TriangleAlert class="size-4.5 text-red-600" />
		</div>
		<div>
			<p class="text-sm text-ink">
				Se descartarán todos los cambios manuales y la obra volverá a mostrar sus valores
				originales.
			</p>
			<p class="mt-1 text-xs text-muted">
				Si luego quieres volver a editar, podrás hacerlo desde el botón "Editar".
			</p>
		</div>
	</div>
	<div class="mt-5 flex justify-end gap-2">
		<button
			type="button"
			onclick={() => (showRestoreConfirm = false)}
			class="inline-flex items-center rounded-sm border border-line px-3 py-1.5 text-sm font-medium text-muted transition-colors hover:border-ink/30 hover:text-ink"
		>
			Cancelar
		</button>
		<button
			type="button"
			onclick={confirmRestore}
			class="inline-flex items-center gap-1.5 rounded-sm bg-red-600 px-3 py-1.5 text-sm font-medium text-white transition-colors hover:bg-red-700"
		>
			<RotateCcw class="size-4" />
			Restaurar
		</button>
	</div>
</Dialog>
