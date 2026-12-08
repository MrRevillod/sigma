<script lang="ts">
	import {
		ArrowLeft,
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

	import { useQueryClient } from "$shared/http/tanstack"
	import { useWorkDetailQuery } from "$works/queries"
	import { WORK_TYPE_LABELS } from "$works/dtos"
	import { DateValue } from "$shared/value-objects/date.value"

	import Badge from "$shared/components/ui/badge.svelte"
	import Button from "$shared/components/ui/button.svelte"
	import Dialog from "$shared/components/ui/dialog.svelte"
	import HtmlRenderer from "$shared/components/ui/html-renderer.svelte"
	import WorkAuthorsList from "./work-authors-list.svelte"
	import WorkEditForm from "./work-edit-form.svelte"

	interface Props {
		workId: string
		token?: string
		onBack?: () => void
	}

	let { workId, token, onBack }: Props = $props()

	const query = useWorkDetailQuery(() => workId)

	const qc = useQueryClient()

	let viewing = $state(true)
	let editSubmit = $state<(() => Promise<void>) | null>(null)
	let editRestore = $state<(() => Promise<void>) | null>(null)
	let isSaving = $state(false)
	let showRestoreConfirm = $state(false)
	let expandedTopicId = $state<string | null>(null)

	function handleSaved() {
		void qc.invalidateQueries({ queryKey: ["works"] })
		showRestoreConfirm = false

		if (onBack) {
			onBack()
		} else {
			viewing = true
		}
	}

	async function confirmRestore() {
		showRestoreConfirm = false
		await editRestore?.()
	}

	function toggleTopic(id: string) {
		expandedTopicId = expandedTopicId === id ? null : id
	}
</script>

<div class="flex flex-col border-y border-line">
	<div>
		{#if query.isPending}
			<div class="flex h-full items-center justify-center">
				<Loader class="size-6 animate-spin text-muted" />
			</div>
		{:else if query.isError || !query.data}
			<div class="flex h-full flex-col items-center justify-center px-6 text-center">
				<CircleAlert class="size-8 text-red-500" />
				<p class="mt-3 text-sm text-muted">Error al cargar la obra.</p>
			</div>
		{:else}
			{@const work = query.data}
			{#if viewing}
				<div class="px-6 py-6">
					<article>
						<header>
							<div class="flex flex-wrap items-center gap-2">
								{#if onBack}
									<!-- svelte-ignore a11y_invalid_attribute -->
									<a
										href="#"
										onclick={(e) => {
											e.preventDefault()
											onBack()
										}}
										class="inline-flex items-center gap-1 text-sm font-medium text-corp-blue transition-colors hover:text-corp-blue/80"
									>
										<ArrowLeft class="size-3.5" />
										Volver
									</a>
									<span class="h-3 w-px bg-line"></span>
								{/if}
								<Badge variant="base">{WORK_TYPE_LABELS[work.ty] ?? work.ty}</Badge>
								{#if work.isAccepted}
									<Badge variant="default">Aceptado</Badge>
								{/if}
								{#if work.isPublished}
									<Badge variant="base">Publicado</Badge>
								{/if}
								{#if work.publicationDate}
									<span class="text-sm text-muted tabular-nums">
										{DateValue.formatDate(work.publicationDate)}
									</span>
								{:else if work.publicationYear}
									<span class="text-sm text-muted tabular-nums">
										{work.publicationYear}
									</span>
								{/if}
							</div>
							<div class="mt-3 flex items-start justify-between gap-3">
								<h1
									class="min-w-0 flex-1 font-serif text-[26px] leading-tight text-balance text-ink sm:text-[30px]"
								>
									<HtmlRenderer html={work.title} />
								</h1>
								<Button
									variant="secondary"
									size="sm"
									type="button"
									class="mt-0.5 shrink-0"
									onclick={() => (viewing = false)}
								>
									<Pencil class="size-4" />
									Editar
								</Button>
							</div>
							<div
								class="mt-3 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted"
							>
								{#if work.doi}
									<a
										href={work.doi}
										target="_blank"
										rel="noopener"
										class="inline-flex items-center gap-1 text-corp-blue hover:underline"
									>
										<span>Ver DOI</span>
										<ExternalLink class="size-3" />
									</a>
								{/if}
								<a
									href={work.openalexId}
									target="_blank"
									rel="noopener"
									class="inline-flex items-center gap-1 text-corp-blue hover:underline"
								>
									<span>Ver en OpenAlex</span>
									<ExternalLink class="size-3" />
								</a>
								<span>Idioma: {work.lang}</span>
							</div>
						</header>

						<div
							class="mt-8 lg:grid lg:grid-cols-[minmax(0,1fr)_20rem] lg:items-start lg:gap-10"
						>
							<div class="min-w-0 space-y-8">
								<section>
									<h2
										class="mb-3 flex items-baseline gap-1.5 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
									>
										Abstract
										{#if work.isFieldOverridden("abstractText")}
											<span
												class="text-[11px] italic font-normal normal-case tracking-normal text-muted"
												>(editado)</span
											>
										{/if}
									</h2>
									{#if work.abstractText}
										<HtmlRenderer
											tag="p"
											html={work.abstractText}
											class="text-pretty text-sm leading-relaxed text-ink"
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
											class="mb-3 flex items-center gap-1.5 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
										>
											Autores
											<span class="text-[11px] font-normal tabular-nums">
												{work.authorships.length}
											</span>
										</h2>
										<WorkAuthorsList authors={work.authorships} />
									</section>
								{/if}
							</div>

							<aside class="mt-8 space-y-5 lg:mt-0">
								{#if work.source}
									<section class="border-t border-line pt-4">
										<h2
											class="mb-2 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
										>
											Publicado en
										</h2>
										<p class="text-sm font-medium text-ink">
											{work.source.name}
										</p>
										<hr class="my-3 border-line" />
										<div class="flex items-center gap-2">
											<span
												class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
												>Indexación:</span
											>
											{#if work.journalKind.code}
												<Badge
													variant={work.journalKind.code === "scopus"
														? "advanced"
														: "base"}
												>
													{work.journalKind.toDisplay()}
												</Badge>
											{:else}
												<Badge variant="default">Sin indexar</Badge>
											{/if}
											{#if work.isFieldOverridden("journalKind")}
												<span class="text-[11px] italic text-muted">
													(editado)
												</span>
											{/if}
										</div>
									</section>
								{:else if work.journalKind.code || work.isFieldOverridden("journalKind")}
									<section class="border-t border-line pt-4">
										<h2
											class="mb-2 flex items-center gap-1.5 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
										>
											<Tag class="size-3" />
											Indexación
										</h2>
										<div class="flex items-center gap-2">
											{#if work.journalKind.code}
												<Badge
													variant={work.journalKind.code === "scopus"
														? "advanced"
														: "base"}
												>
													{work.journalKind.toDisplay()}
												</Badge>
											{:else}
												<Badge variant="default">Sin indexar</Badge>
											{/if}
											{#if work.isFieldOverridden("journalKind")}
												<span class="text-[11px] italic text-muted">
													(editado)
												</span>
											{/if}
										</div>
									</section>
								{/if}

								{#if work.researchLineName}
									<section class="border-t border-line pt-4">
										<h2
											class="mb-2 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
										>
											Línea de Investigación
											{#if work.isFieldOverridden("researchLineId")}
												<span
													class="ml-1 text-[11px] italic font-normal normal-case tracking-normal"
													>(editado)</span
												>
											{/if}
										</h2>
										<p class="text-sm font-medium text-ink">
											{work.researchLineName}
										</p>
									</section>
								{/if}

								{#if work.topics.length > 0}
									<section class="border-t border-line pt-4">
										<h2
											class="mb-2 flex items-center gap-1.5 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
										>
											<Network class="size-3" />
											Topics
										</h2>
										<div class="space-y-1">
											{#each work.topics as t (t.topicId)}
												<div>
													<button
														type="button"
														class="flex w-full items-center gap-2 py-0.5 text-left transition-colors hover:text-corp-blue focus-visible:ring-2 focus-visible:ring-corp-blue/30"
														onclick={() => toggleTopic(t.topicId)}
														aria-expanded={expandedTopicId ===
															t.topicId}
													>
														<span
															class="min-w-0 flex-1 truncate text-sm text-ink"
														>
															{t.name}
														</span>
														<span
															class="shrink-0 text-xs text-muted tabular-nums"
														>
															{(t.score * 100).toFixed(1)}%
														</span>
														<ChevronDown
															class={`size-4 shrink-0 text-muted transition-transform ${
																expandedTopicId === t.topicId
																	? "rotate-180"
																	: ""
															}`}
														/>
													</button>

													{#if expandedTopicId === t.topicId}
														<div class="mt-1 text-xs">
															<div class="flex items-center gap-1.5">
																<FolderOpen
																	class="size-3.5 shrink-0 text-muted"
																/>
																<span class="truncate text-muted">
																	{t.domainName}
																</span>
															</div>
															<div
																class="ml-1.5 mt-1 space-y-1 border-l border-line pl-3"
															>
																<div
																	class="flex items-center gap-1.5"
																>
																	<Folder
																		class="size-3.5 shrink-0 text-muted"
																	/>
																	<span
																		class="truncate text-muted"
																	>
																		{t.fieldName}
																	</span>
																</div>
																<div
																	class="flex items-center gap-1.5"
																>
																	<Folder
																		class="size-3.5 shrink-0 text-muted"
																	/>
																	<span
																		class="truncate text-muted"
																	>
																		{t.subfieldName}
																	</span>
																</div>
																<div
																	class="flex items-center gap-1.5"
																>
																	<FileText
																		class="size-3.5 shrink-0 text-corp-blue/70"
																	/>
																	<span
																		class="truncate font-medium text-ink"
																	>
																		{t.name}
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
									<section class="border-t border-line pt-4">
										<h2
											class="mb-2 flex items-center gap-1.5 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
										>
											<Tag class="size-3" />
											Keywords
										</h2>
										<div class="flex flex-wrap gap-1.5">
											{#each work.keywords as k (k.keywordId)}
												<Badge variant="default">
													{k.name}
													<span class="ml-1 tabular-nums text-muted">
														{(k.score * 100).toFixed(0)}%
													</span>
												</Badge>
											{/each}
										</div>
									</section>
								{/if}
							</aside>
						</div>
					</article>
				</div>
			{:else}
				{#key work.id}
					<div class="px-5 py-4">
						<WorkEditForm
							{work}
							{token}
							bind:submit={editSubmit}
							bind:restore={editRestore}
							bind:isSaving
							onSaved={handleSaved}
						/>
					</div>
				{/key}
			{/if}
		{/if}
	</div>

	{#if query.data && !viewing}
		<div class="shrink-0 border-t border-line bg-paper px-5 py-3">
			<div class="flex flex-wrap items-center justify-end gap-2">
				<Button
					variant="secondary"
					type="button"
					class="border-red-200 text-red-600 hover:border-red-300 hover:bg-red-50"
					onclick={() => (showRestoreConfirm = true)}
					disabled={isSaving}
				>
					<RotateCcw class="size-4" />
					Restaurar originales
				</Button>
				<Button
					variant="secondary"
					type="button"
					onclick={() => (viewing = true)}
					disabled={isSaving}
				>
					<X class="size-4" />
					Cancelar
				</Button>
				<Button type="button" onclick={() => editSubmit?.()} disabled={isSaving}>
					<Check class="size-4" />
					{isSaving ? "Guardando…" : "Guardar y volver al perfil"}
				</Button>
			</div>
		</div>
	{/if}
</div>

<Dialog
	bind:open={showRestoreConfirm}
	title="Restaurar valores originales"
	description="Esta acción no se puede deshacer."
	class="max-w-md"
>
	<div class="flex items-start gap-3">
		<div class="flex size-9 shrink-0 items-center justify-center rounded-sm bg-red-50">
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
		<Button variant="secondary" type="button" onclick={() => (showRestoreConfirm = false)}>
			Cancelar
		</Button>
		<Button variant="danger" type="button" onclick={confirmRestore}>
			<RotateCcw class="size-4" />
			Restaurar
		</Button>
	</div>
</Dialog>
