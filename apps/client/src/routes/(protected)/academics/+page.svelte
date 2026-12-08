<script lang="ts">
	import * as v from "valibot"
	import type { Academic } from "$academics/entity"
	import type { TableFeatures } from "@tanstack/svelte-table"
	import type { GetAcademicsParams } from "$academics/dtos"

	import { goto } from "$app/navigation"
	import { toast } from "svelte-sonner"
	import { useSearchParams } from "runed/kit"
	import { createColumnHelper } from "@tanstack/svelte-table"
	import { Loader, CircleAlert, TriangleAlert, Plus, Upload } from "@lucide/svelte"
	import { queryClient, useMutation, useQuery } from "$shared/http/tanstack"

	import { FullName } from "$shared/value-objects/full-name.value"
	import { careerService } from "$careers/service"
	import { academicService } from "$academics/service"
	import { departmentService } from "$departments/service"
	import { categoryService } from "$categories/service"
	import type { ImportResult } from "$academics/dtos"

	import DataTable from "$shared/components/ui/data-table.svelte"
	import Dialog from "$shared/components/ui/dialog.svelte"
	import Button from "$shared/components/ui/button.svelte"
	import AcademicsFilters from "$academics/components/academics-filters.svelte"
	import AcademicCreateDialog from "$academics/components/academic-create-dialog.svelte"

	const searchParamsSchema = v.object({
		search: v.optional(v.fallback(v.string(), ""), ""),
		departmentId: v.optional(v.fallback(v.string(), ""), ""),
		careerId: v.optional(v.fallback(v.string(), ""), ""),
		categoryId: v.optional(v.fallback(v.string(), ""), ""),
		planta: v.optional(v.fallback(v.string(), ""), ""),
		option: v.optional(v.fallback(v.string(), ""), ""),
		includeUnlinked: v.optional(v.boolean(), false),
	})

	const params = useSearchParams(searchParamsSchema, {
		debounce: 300,
		pushHistory: false,
	})

	const departmentsQuery = useQuery(() => ({
		queryKey: ["departments"],
		queryFn: () => departmentService.list(),
	}))

	const careersQuery = useQuery(() => ({
		queryKey: ["careers", params.departmentId],
		queryFn: () =>
			params.departmentId
				? careerService.list({ department_id: params.departmentId })
				: Promise.resolve([]),
	}))

	const categoriesQuery = useQuery(() => ({
		queryKey: ["categories"],
		queryFn: () => categoryService.list(),
	}))

	let filters = $derived<GetAcademicsParams>({
		...(params.search && { search: params.search }),
		...(params.departmentId && { departmentId: params.departmentId }),
		...(params.careerId && { careerId: params.careerId }),
		...(params.categoryId && { categoryId: params.categoryId }),
		...(params.planta && { planta: params.planta as GetAcademicsParams["planta"] }),
		...(params.option && { option: params.option as GetAcademicsParams["option"] }),
		...(params.includeUnlinked && { includeUnlinked: true }),
	})

	const showUnlinked = $derived(params.includeUnlinked)

	function toggleUnlinked() {
		params.includeUnlinked = !showUnlinked
	}

	let showCreateDialog = $state(false)
	let importResult = $state<ImportResult | null>(null)
	let showImportErrors = $state(false)
	let fileInput = $state<HTMLInputElement | null>(null)

	function clearFilters() {
		params.reset()
	}

	const query = useQuery(() => ({
		queryKey: ["academics", filters],
		queryFn: () => academicService.list(filters),
	}))

	const importMutation = useMutation(() => ({
		mutationFn: (file: File) => academicService.import(file),
		onSuccess: (result) => {
			void queryClient.invalidateQueries({ queryKey: ["academics"] })
			toast.success(
				`${result.imported} importados · ${result.updated} actualizados · ${result.errors.length} con errores`,
			)
			if (result.errors.length > 0) {
				importResult = result
				showImportErrors = true
			}
		},
		onError: () => toast.error("Error al importar el archivo"),
	}))

	const helper = createColumnHelper<TableFeatures, Academic>()

	const columns = $derived([
		helper.accessor(
			(row) => FullName.of(row.names, row.paternalSurname, row.maternalSurname).format(),
			{
				id: "name",
				header: "Nombre",
			},
		),
		helper.accessor("email", { header: "Email" }),
		helper.accessor("department", { header: "Departamento" }),
		helper.accessor("category", { header: "Categoría" }),
		helper.accessor((row) => row.planta.toDisplay(), {
			id: "planta",
			header: "Planta",
		}),
		helper.accessor((row) => row.option.toDisplay(), {
			id: "option",
			header: "Opción",
		}),
		...(showUnlinked
			? [
					helper.accessor((row) => (row.isUnlinked ? "Desvinculado" : "Activo"), {
						id: "status",
						header: "Estado",
					}),
				]
			: []),
	])
</script>

{#snippet academicCard(row: Academic)}
	<div class="flex items-start justify-between gap-3">
		<p class="font-medium text-[16px] leading-snug text-ink">
			{FullName.of(row.names, row.paternalSurname, row.maternalSurname).format()}
		</p>
		{#if row.isUnlinked}
			<span
				class="shrink-0 rounded-sm border border-line px-2 py-0.5 text-[11px] tracking-wide text-muted uppercase"
			>
				Desvinculado
			</span>
		{/if}
	</div>
	<p class="mt-1 text-[12px] text-muted">{row.department}</p>
	<div class="mt-2 grid grid-cols-2 gap-x-4 gap-y-1 text-[12px]">
		<div>
			<p class="text-[11px] tracking-[0.14em] text-muted uppercase">Categoría</p>
			<p class="text-ink">{row.category}</p>
		</div>
		<div>
			<p class="text-[11px] tracking-[0.14em] text-muted uppercase">Planta</p>
			<p class="text-ink">{row.planta.toDisplay()} · {row.option.toDisplay()}</p>
		</div>
	</div>
	<p class="mt-2 break-all text-[12px] text-muted">{row.orcid ?? "Sin ORCID"}</p>
{/snippet}

<div class="mx-auto max-w-6xl px-6 py-8">
	<header class="flex flex-col gap-4 pb-6 sm:flex-row sm:items-end sm:justify-between">
		<div>
			<h1 class="font-serif text-[32px] leading-tight tracking-[-0.01em] text-ink">
				Académicos
			</h1>
			<p class="mt-3 text-[14px] leading-relaxed text-muted">
				Cuerpo académico de la Facultad de Ingeniería. Gestiona perfiles, categorías y
				vinculaciones.
			</p>
		</div>

		<div class="flex flex-wrap gap-2">
			<Button
				variant="secondary"
				onclick={() => fileInput?.click()}
				disabled={importMutation.isPending}
			>
				<Upload class="size-4" />
				Importar CSV
			</Button>
			<Button onclick={() => (showCreateDialog = true)}>
				<Plus class="size-4" />
				Crear académico
			</Button>
			<input
				type="file"
				accept=".csv"
				class="hidden"
				bind:this={fileInput}
				onchange={(e) => {
					const input = e.target as HTMLInputElement
					const file = input.files?.[0]
					if (file) importMutation.mutate(file)
					input.value = ""
				}}
			/>
		</div>
	</header>

	<AcademicsFilters
		bind:search={params.search}
		bind:deptFilter={params.departmentId}
		bind:careerFilter={params.careerId}
		bind:catFilter={params.categoryId}
		bind:plantaFilter={params.planta}
		bind:optionFilter={params.option}
		departments={departmentsQuery.data}
		careers={careersQuery.data}
		categories={categoriesQuery.data}
		onClear={clearFilters}
		{showUnlinked}
		onToggleUnlinked={toggleUnlinked}
	/>

	<section aria-label="Listado de académicos">
		{#if query.isPending}
			<div class="flex items-center justify-center py-16">
				<Loader class="size-6 animate-spin text-muted" />
			</div>
		{:else if query.isError}
			<div class="flex flex-col items-center justify-center py-16 text-center">
				<CircleAlert class="size-8 text-red-500" />
				<p class="mt-3 text-sm text-muted">Error al cargar los académicos.</p>
			</div>
		{:else}
			{#key showUnlinked}
				<DataTable
					data={query.data ?? []}
					{columns}
					pageSize={30}
					moreLabel="Mostrar más académicos"
					mobileCard={academicCard}
					onRowClick={(row: Academic) => void goto(`/academics/${row.id}`)}
				/>
			{/key}
		{/if}
	</section>
</div>

<AcademicCreateDialog bind:open={showCreateDialog} onClose={() => (showCreateDialog = false)} />

{#if importResult}
	<Dialog
		bind:open={showImportErrors}
		title="Resultado de la importación"
		description={`${importResult.imported} importados · ${importResult.updated} actualizados · ${importResult.errors.length} filas con errores`}
		contentProps={{ class: "max-w-2xl" }}
	>
		<div class="max-h-[60vh] overflow-y-auto pr-1">
			<div
				class="mb-3 flex items-center gap-2 rounded-sm border border-line bg-paper-deep px-3 py-2 text-sm text-ink"
			>
				<TriangleAlert class="size-4 shrink-0" />
				<p>
					Las filas con errores no se procesaron. Revisa los motivos y corrige el archivo
					antes de volver a intentarlo.
				</p>
			</div>
			<ul class="space-y-3">
				{#each importResult.errors as error (error.row)}
					<li class="rounded-sm border border-line bg-paper-deep p-3">
						<p class="text-[11px] font-medium tracking-[0.14em] text-muted uppercase">
							Fila {error.row + 1}
						</p>
						<ul class="mt-1.5 list-inside list-disc space-y-0.5 text-sm text-ink">
							{#each error.reasons as reason (reason)}
								<li>{reason}</li>
							{/each}
						</ul>
					</li>
				{/each}
			</ul>
		</div>
		<div class="mt-4 flex justify-end">
			<Button variant="primary" onclick={() => (showImportErrors = false)}>Entendido</Button>
		</div>
	</Dialog>
{/if}
