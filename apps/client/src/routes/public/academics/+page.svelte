<script lang="ts">
	import * as v from "valibot"
	import type { Academic } from "$academics/entity"
	import type { GetAcademicsParams } from "$academics/dtos"
	import type { TableFeatures } from "@tanstack/svelte-table"

	import { goto } from "$app/navigation"
	import { useSearchParams } from "runed/kit"
	import { createColumnHelper } from "@tanstack/svelte-table"
	import { Loader, CircleAlert, Search, RotateCcw } from "@lucide/svelte"

	import { FullName } from "$shared/value-objects/full-name.value"
	import { useQuery } from "$shared/http/tanstack"
	import { careerService } from "$careers/service"
	import { academicService } from "$academics/service"
	import { departmentService } from "$departments/service"

	import DataTable from "$shared/components/ui/data-table.svelte"
	import Label from "$shared/components/ui/label.svelte"
	import Select from "$shared/components/ui/select.svelte"
	import Button from "$shared/components/ui/button.svelte"

	const searchParamsSchema = v.object({
		search: v.optional(v.fallback(v.string(), ""), ""),
		departmentId: v.optional(v.fallback(v.string(), ""), ""),
		careerId: v.optional(v.fallback(v.string(), ""), ""),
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
			careerService.list(
				params.departmentId ? { department_id: params.departmentId } : undefined,
			),
	}))

	const filters = $derived<GetAcademicsParams>({
		...(params.search && { search: params.search }),
		...(params.departmentId && { departmentId: params.departmentId }),
		...(params.careerId && { careerId: params.careerId }),
	})

	function clearFilters() {
		params.reset()
	}

	const query = useQuery(() => ({
		queryKey: ["public-academics", filters],
		queryFn: () => academicService.listPublic(filters),
	}))

	const helper = createColumnHelper<TableFeatures, Academic>()

	const columns = [
		helper.accessor(
			(row) => FullName.of(row.names, row.paternalSurname, row.maternalSurname).format(),
			{ id: "name", header: "Nombre" },
		),
		helper.accessor("email", { header: "Email" }),
		helper.accessor("orcid", {
			header: "ORCID",
			cell: ({ getValue }) => getValue() ?? "—",
		}),
		helper.accessor((row) => row.joinedAt.toDisplayDate(), {
			id: "joinedAt",
			header: "Fecha de Ingreso",
		}),
	]

	const deptItems = $derived([
		{ value: "", label: "Todos" },
		...(departmentsQuery.data?.map((d) => ({ value: d.id, label: d.name })) ?? []),
	])

	const careerItems = $derived([
		{ value: "", label: "Todas" },
		...(careersQuery.data?.map((c) => ({ value: c.id, label: c.name })) ?? []),
	])
</script>

{#snippet academicCard(row: Academic)}
	<p class="font-medium text-[16px] leading-snug text-ink">
		{FullName.of(row.names, row.paternalSurname, row.maternalSurname).format()}
	</p>
	<p class="mt-1 text-[12px] text-muted">
		{row.department}{row.career ? ` · ${row.career}` : ""}
	</p>
	<div class="mt-2 flex flex-col gap-1 text-[12px] text-muted">
		<span class="break-all">{row.orcid ?? "Sin ORCID"}</span>
		<span>Ingreso {row.joinedAt.toDisplayDate()}</span>
	</div>
{/snippet}

<div class="mx-auto max-w-6xl space-y-6 px-6 py-8">
	<header>
		<h1 class="font-serif text-[32px] leading-tight tracking-[-0.01em] text-ink">Académicos</h1>
		<p class="mt-3 text-[14px] leading-relaxed text-muted">
			Cuerpo académico de la Facultad de Ingeniería. Explora sus perfiles, publicaciones y
			redes de colaboración.
		</p>
	</header>

	<div class="flex flex-wrap items-end gap-4 border-y border-line py-4">
		<div class="min-w-64 flex-1">
			<Label>Buscar</Label>
			<div class="relative mt-1.5">
				<Search class="absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted" />
				<input
					type="text"
					bind:value={params.search}
					placeholder="Buscar académico..."
					class="h-9 w-full rounded-sm border border-line bg-paper pl-9 pr-3 text-sm text-ink outline-none transition-colors placeholder:text-muted focus:border-corp-blue focus:ring-2 focus:ring-corp-blue/10"
				/>
			</div>
		</div>
		<div class="w-56">
			<Label>Departamento</Label>
			<div class="mt-1.5">
				<Select
					items={deptItems}
					bind:value={params.departmentId}
					placeholder="Todos"
					ariaLabel="Departamento"
				/>
			</div>
		</div>
		<div class="w-56">
			<Label>Carrera</Label>
			<div class="mt-1.5">
				<Select
					items={careerItems}
					bind:value={params.careerId}
					placeholder="Todas"
					ariaLabel="Carrera"
				/>
			</div>
		</div>
		<Button variant="secondary" onclick={clearFilters}>
			<RotateCcw class="size-4" />
			Limpiar
		</Button>
	</div>

	<div>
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
			<DataTable
				data={query.data ?? []}
				{columns}
				pageSize={30}
				moreLabel="Mostrar más académicos"
				mobileCard={academicCard}
				onRowClick={(row: Academic) => void goto(`/public/academics/${row.id}`)}
			/>
		{/if}
	</div>
</div>
