<script lang="ts">
	import * as v from "valibot"
	import type { Degree } from "$degrees/entity"
	import type { JournalKind } from "$works/value-objects/journal-kind.value"

	import { page } from "$app/state"
	import { toast } from "svelte-sonner"
	import { useSearchParams } from "runed/kit"
	import {
		GraduationCap,
		Briefcase,
		BookOpen,
		Loader,
		CircleAlert,
		Pencil,
		Plus,
		Network,
		Info,
		Mail,
		UserMinus,
	} from "@lucide/svelte"

	import { authStore } from "$lib/auth/store.svelte"
	import { CLf64Value } from "$shared/value-objects/cl-f64.value"
	import { degreeService } from "$degrees/service"
	import { academicService } from "$academics/service"
	import { academicFiltersParamsDTOSchema } from "$academics/dtos"
	import {
		DegreeKindValue,
		DEGREE_KIND_META as degreeKindMeta,
	} from "$degrees/value-objects/kind.value"
	import { useQuery, useMutation, queryClient } from "$shared/http/tanstack"

	import Badge from "$shared/components/ui/badge.svelte"
	import Button from "$shared/components/ui/button.svelte"
	import Dialog from "$shared/components/ui/dialog.svelte"
	import DegreeDialog from "$degrees/components/degree-dialog.svelte"
	import WorksSection from "$works/components/works-section.svelte"
	import AcademicStats from "$stats/components/academic-stats.svelte"
	import AcademicHeader from "$academics/components/academic-header.svelte"
	import AcademicEditDialog from "$academics/components/academic-edit-dialog.svelte"
	import CollaborationGraph from "$collaborations/components/collaboration-graph.svelte"
	import CollaborationGraphHelpDialog from "$collaborations/components/collaboration-graph-help-dialog.svelte"

	const id = $derived(page.params.id ?? "")

	const filtersParams = useSearchParams(academicFiltersParamsDTOSchema, {
		debounce: 300,
		pushHistory: false,
	})

	const tabParamsSchema = v.object({
		tab: v.optional(
			v.fallback(
				v.picklist(["academic-info", "publications", "stats", "collaborations"]),
				"academic-info",
			),
			"academic-info",
		),
	})

	const tabParams = useSearchParams(tabParamsSchema, { pushHistory: true })
	const activeTab = $derived(tabParams.tab)

	const tabs = [
		{ key: "academic-info", label: "Información Académica" },
		{ key: "publications", label: "Publicaciones" },
		{ key: "stats", label: "Estadísticas" },
		{ key: "collaborations", label: "Colaboraciones" },
	] as const

	const academicQuery = useQuery(() => ({
		queryKey: ["academic", id],
		queryFn: () => academicService.get(id),
		enabled: Boolean(id),
	}))

	const degreesQuery = useQuery(() => ({
		queryKey: ["degrees", id],
		queryFn: () => degreeService.listByAcademic(id),
		enabled: Boolean(id),
	}))

	const academic = $derived(academicQuery.data)
	const isUnlinked = $derived(academic?.isUnlinked ?? false)
	const degreeSlots = $derived.by<
		Array<
			| (Degree & { isPlaceholder: false })
			| { kind: (typeof DegreeKindValue.KINDS)[number]; isPlaceholder: true }
		>
	>(() => {
		const degrees = degreesQuery.data ?? []
		const hasSuperior = degrees.some(
			(d) => d.kind.code === "magister" || d.kind.code === "doctor",
		)
		const slots: Array<
			| (Degree & { isPlaceholder: false })
			| { kind: (typeof DegreeKindValue.KINDS)[number]; isPlaceholder: true }
		> = []

		for (const kind of DegreeKindValue.KINDS) {
			const found = degrees.find((d) => d.kind.code === kind)
			if (found) {
				slots.push({ ...found, isPlaceholder: false as const })
			} else if (!(hasSuperior && kind !== "professional")) {
				slots.push({ kind, isPlaceholder: true as const })
			}
		}

		return slots
	})

	const takenSuperiorKind = $derived.by<(typeof DegreeKindValue.KINDS)[number] | null>(() => {
		const current = editingDegree
		if (!current) return null
		const other = (degreesQuery.data ?? []).find(
			(d) => d.id !== current.id && (d.kind.code === "magister" || d.kind.code === "doctor"),
		)
		return other ? (other.kind.code as (typeof DegreeKindValue.KINDS)[number]) : null
	})

	let showDegreeDialog = $state(false)
	let editingDegree = $state<Degree | null>(null)
	let createKind = $state<(typeof DegreeKindValue.KINDS)[number]>("professional")

	function openCreate(k: (typeof DegreeKindValue.KINDS)[number]) {
		editingDegree = null
		createKind = k
		showDegreeDialog = true
	}

	function openEdit(deg: Degree) {
		editingDegree = deg
		showDegreeDialog = true
	}

	let showEditAcademicDialog = $state(false)
	let showGraphHelp = $state(false)
	let showSendEditCodesConfirmDialog = $state(false)
	let showUnlinkConfirmDialog = $state(false)

	const isAdmin = $derived(authStore.isAuthenticated)

	const unlinkMutation = useMutation(() => ({
		mutationFn: () => academicService.unlink(id),
		onSuccess: () => {
			void queryClient.invalidateQueries({ queryKey: ["academic", id] })
			void queryClient.invalidateQueries({ queryKey: ["academics"] })
			toast.success("Académico desvinculado")
			showUnlinkConfirmDialog = false
		},
		onError: () => toast.error("Error al desvincular al académico"),
	}))

	const sendEditCodesMutation = useMutation(() => ({
		mutationFn: () => academicService.sendEditCodes(id),
		onSuccess: () => toast.success("Códigos enviados al correo del académico"),
		onError: () => toast.error("Error al enviar los códigos de edición"),
	}))

	function handleSendEditCodes() {
		showSendEditCodesConfirmDialog = true
	}

	function confirmSendEditCodes() {
		showSendEditCodesConfirmDialog = false
		sendEditCodesMutation.mutate()
	}

	function closeEditAcademic() {
		showEditAcademicDialog = false
	}
</script>

<div class="min-h-full">
	{#if academicQuery.isPending}
		<div class="flex min-h-[60vh] items-center justify-center">
			<Loader class="size-6 animate-spin text-muted" />
		</div>
	{:else if academicQuery.isError || !academic}
		<div class="flex min-h-[60vh] flex-col items-center justify-center text-center">
			<CircleAlert class="size-8 text-red-500" />
			<p class="mt-3 text-sm text-muted">Académico no encontrado.</p>
			<a href="/academics" class="mt-4 text-sm font-medium text-corp-blue hover:underline"
				>Volver al listado</a
			>
		</div>
	{:else}
		<div class="mx-auto max-w-6xl py-8">
			<AcademicHeader
				{academic}
				{tabs}
				{activeTab}
				onTabChange={(key) => (tabParams.tab = key as (typeof tabs)[number]["key"])}
				onEdit={isUnlinked ? undefined : () => (showEditAcademicDialog = true)}
				onSendCodes={isUnlinked ? undefined : handleSendEditCodes}
				onUnlink={isAdmin && !isUnlinked
					? () => (showUnlinkConfirmDialog = true)
					: undefined}
			/>

			<div
				class="mt-6 px-6"
				role="tabpanel"
				id="academic-panel"
				aria-labelledby={`tab-${activeTab}`}
			>
				{#if activeTab === "academic-info"}
					<section class="border-t border-line py-6">
						<div
							class="mb-5 flex items-center gap-2 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
						>
							<Briefcase class="size-3.5" />
							Información Laboral
						</div>
						<div class="grid grid-cols-1 gap-x-8 gap-y-4 sm:grid-cols-3">
							<div>
								<p
									class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								>
									Departamento
								</p>
								<p class="mt-1 text-[15px] text-ink">
									{academic.department}
								</p>
							</div>
							<div>
								<p
									class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								>
									Carrera
								</p>
								<p class="mt-1 text-[15px] text-ink">
									{academic.career ?? "—"}
								</p>
							</div>
							<div>
								<p
									class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								>
									Ingreso
								</p>
								<p class="mt-1 text-[15px] text-ink">
									{academic.joinedAt.toDisplayDate()}
								</p>
							</div>
							<div>
								<p
									class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								>
									Cargo
								</p>
								<p class="mt-1 text-[15px] text-ink">
									{academic.workPosition ?? "—"}
								</p>
							</div>
							<div>
								<p
									class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								>
									Jornada Completa Equivalente
								</p>
								<p class="mt-1 text-[15px] text-ink">
									{CLf64Value.format(academic.jce.number)} horas
								</p>
							</div>
						</div>
					</section>

					<section class="border-t border-line py-6">
						<div
							class="mb-5 flex items-center gap-2 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
						>
							<BookOpen class="size-3.5" />
							Categorización Académica
						</div>
						<div class="grid grid-cols-1 gap-x-8 gap-y-4 sm:grid-cols-3">
							<div>
								<p
									class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								>
									Planta
								</p>
								<p class="mt-1 text-[15px] text-ink">
									{academic.planta.toDisplay()}
								</p>
							</div>
							<div>
								<p
									class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								>
									Categoría
								</p>
								<p class="mt-1 text-[15px] text-ink">
									{academic.category}
								</p>
							</div>
							<div>
								<p
									class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								>
									Opción
								</p>
								<p class="mt-1 text-[15px] text-ink">
									{academic.option.toDisplay()}
								</p>
							</div>
							<div>
								<p
									class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								>
									Horas de categoría y opción
								</p>
								<p class="mt-1 text-[15px] text-ink">
									{academic.acadCategoryHours?.toLocaleString("es-CL") ?? "—"} horas
								</p>
							</div>
							<div>
								<p
									class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								>
									Descuento anual
								</p>
								<p class="mt-1 text-[15px] text-ink">
									{CLf64Value.format(academic.annualDiscountHours)} horas
								</p>
							</div>
						</div>
					</section>

					<section class="border-t border-line py-6">
						<div
							class="mb-6 flex items-center gap-2 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
						>
							<GraduationCap class="size-3.5" />
							Grados Académicos
						</div>

						{#if degreesQuery.isPending}
							<div class="flex items-center justify-center py-8">
								<Loader class="size-5 animate-spin text-muted" />
							</div>
						{:else}
							<div class="relative">
								{#each degreeSlots as slot, i (slot.kind)}
									{@const meta =
										degreeKindMeta[
											slot.isPlaceholder ? slot.kind : slot.kind.code
										]}
									<div
										class="relative flex gap-5 {i < degreeSlots.length - 1
											? 'pb-8'
											: ''}"
									>
										<div class="flex flex-col items-center">
											<div
												class="z-10 size-3 shrink-0 rounded-full {slot.isPlaceholder
													? 'bg-line'
													: meta.dot}"
											></div>
											{#if i < degreeSlots.length - 1}
												<div class="mt-1 w-px grow bg-line"></div>
											{/if}
										</div>
										<div class="min-w-0 flex-1">
											<div class="mb-1 flex items-center gap-2">
												<Badge variant={meta.badge}>
													{meta.label}
												</Badge>
												{#if !slot.isPlaceholder && isAdmin}
													<button
														class="flex size-6 items-center justify-center rounded-sm text-muted transition-colors hover:text-corp-blue"
														onclick={() => openEdit(slot)}
													>
														<Pencil class="size-3.5" />
													</button>
												{/if}
											</div>
											{#if slot.isPlaceholder && isAdmin}
												<button
													class="mt-1 inline-flex items-center gap-1.5 text-sm text-muted transition-colors hover:text-corp-blue"
													onclick={() => openCreate(slot.kind)}
												>
													<Plus class="size-3.5" />
													Agregar
												</button>
											{:else}
												{@const degree = slot as Degree}
												<p class="text-[15px] text-ink">
													{degree.name}
												</p>
												<p class="mt-1 text-sm text-muted">
													{degree.university}
													<span class="mx-1.5 text-line">·</span>
													{degree.country.toDisplay()}
													<span class="mx-1.5 text-line">·</span>
													{degree.obtainedAt.toDisplayDate()}
												</p>
											{/if}
										</div>
									</div>
								{/each}
							</div>
						{/if}
					</section>
				{:else if activeTab === "collaborations"}
					<section
						class="flex h-[480px] flex-col overflow-hidden border-t border-line bg-paper md:h-[640px]"
					>
						<div
							class="flex shrink-0 items-center justify-between gap-2 border-b border-line px-6 py-4"
						>
							<div
								class="flex items-center gap-2 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
							>
								<Network class="size-3.5" />
								Red de colaboración
							</div>
							<button
								type="button"
								title="Ayuda: cómo leer esta red"
								class="flex size-7 items-center justify-center rounded-sm text-muted transition-colors hover:bg-paper-deep hover:text-ink"
								onclick={() => (showGraphHelp = true)}
							>
								<Info class="size-4" />
							</button>
						</div>
						<div class="min-h-0 flex-1">
							<CollaborationGraph {academic} />
						</div>
					</section>
				{:else if activeTab === "stats"}
					<AcademicStats academicId={id} />
				{:else}
					<WorksSection
						{academic}
						bind:yearFrom={filtersParams.yearFrom}
						bind:yearTo={filtersParams.yearTo}
						bind:researchLineId={filtersParams.researchLineId}
						bind:journalKind={filtersParams.journalKind as JournalKind}
					/>
				{/if}
			</div>
		</div>
	{/if}
</div>

<DegreeDialog
	academicId={id}
	degree={editingDegree}
	{createKind}
	{takenSuperiorKind}
	bind:open={showDegreeDialog}
	onClose={() => (showDegreeDialog = false)}
/>

<CollaborationGraphHelpDialog bind:open={showGraphHelp} />

{#if isAdmin && academic}
	<AcademicEditDialog {academic} bind:open={showEditAcademicDialog} onClose={closeEditAcademic} />
{/if}

<Dialog
	bind:open={showSendEditCodesConfirmDialog}
	title="Enviar códigos de edición"
	description="Usa esta función para permitir que el académico edite su perfil de forma segura."
>
	<div class="space-y-4">
		<div class="rounded-sm border border-line bg-paper-deep p-4">
			<p class="text-sm text-ink">
				Se enviará un <strong>código de 8 caracteres</strong> al correo del académico. Con este
				código, podrá generar un enlace temporal para editar:
			</p>
			<ul class="mt-3 space-y-1 text-xs text-muted">
				<li class="flex items-start gap-2">
					<span class="mt-1.5 inline-block size-1.5 shrink-0 rounded-full bg-corp-blue"
					></span>
					<span>Nombres y apellidos</span>
				</li>
				<li class="flex items-start gap-2">
					<span class="mt-1.5 inline-block size-1.5 shrink-0 rounded-full bg-corp-blue"
					></span>
					<span>ORCID y otras ID externas</span>
				</li>
			</ul>
		</div>

		<p class="text-xs text-muted">
			Esta es una forma segura de delegación: el académico no tiene acceso directo a la
			plataforma, pero puede mantener su información actualizada.
		</p>

		<div class="flex justify-end gap-2">
			<Button variant="secondary" onclick={() => (showSendEditCodesConfirmDialog = false)}>
				Cancelar
			</Button>
			<Button
				variant="primary"
				disabled={sendEditCodesMutation.isPending}
				onclick={confirmSendEditCodes}
			>
				{#if sendEditCodesMutation.isPending}
					<Loader class="size-4 animate-spin" />
					Enviando...
				{:else}
					<Mail class="size-4" />
					Enviar código
				{/if}
			</Button>
		</div>
	</div>
</Dialog>

<Dialog
	bind:open={showUnlinkConfirmDialog}
	title="Desvincular académico"
	description="El académico dejará de pertenecer a la universidad. Su historial y sus publicaciones se conservan."
>
	<div class="space-y-4">
		<div class="rounded-sm border border-line bg-paper-deep p-4 text-sm text-ink">
			<p>
				Las publicaciones del académico seguirán contando para los años en que estuvo
				vinculado, desde su fecha de ingreso hasta hoy. A partir de la desvinculación dejará
				de contar para la JCE.
			</p>
			<p class="mt-2">Esta acción no se puede revertir desde la plataforma.</p>
		</div>

		<div class="flex justify-end gap-2">
			<Button variant="secondary" onclick={() => (showUnlinkConfirmDialog = false)}>
				Cancelar
			</Button>
			<Button
				variant="danger"
				disabled={unlinkMutation.isPending}
				onclick={() => unlinkMutation.mutate()}
			>
				{#if unlinkMutation.isPending}
					<Loader class="size-4 animate-spin" />
					Desvinculando...
				{:else}
					<UserMinus class="size-4" />
					Desvincular
				{/if}
			</Button>
		</div>
	</div>
</Dialog>
