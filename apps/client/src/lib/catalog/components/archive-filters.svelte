<script lang="ts">
	import { RotateCcw } from "@lucide/svelte"
	import { useCareersQuery } from "$careers/queries"
	import { useDepartmentsQuery } from "$departments/queries"
	import { useResearchLinesQuery } from "$research/classification/queries"

	import Button from "$shared/components/ui/button.svelte"
	import Label from "$shared/components/ui/label.svelte"
	import Select from "$shared/components/ui/select.svelte"

	interface Props {
		search: string
		year: string
		journalKind: string
		researchLineId: string
		departmentId: string
		careerId: string
		years: number[]
		onClear: () => void
	}

	let {
		search = $bindable(),
		year = $bindable(),
		journalKind = $bindable(),
		researchLineId = $bindable(),
		departmentId = $bindable(),
		careerId = $bindable(),
		years,
		onClear,
	}: Props = $props()

	const departmentsQuery = useDepartmentsQuery()
	const careersQuery = useCareersQuery(() => departmentId)
	const researchLinesQuery = useResearchLinesQuery()

	const yearItems = $derived([
		{ value: "", label: "Todos" },
		...(years.map((option) => ({ value: String(option), label: String(option) })) ?? []),
	])

	const departmentItems = $derived([
		{ value: "", label: "Todos los departamentos" },
		...(departmentsQuery.data?.map((department) => ({
			value: department.id,
			label: department.name,
		})) ?? []),
	])

	const careerItems = $derived([
		{
			value: "",
			label: departmentId ? "Todas las carreras" : "Selecciona un departamento primero",
		},
		...(careersQuery.data?.map((career) => ({ value: career.id, label: career.name })) ?? []),
	])

	const researchLineItems = $derived([
		{ value: "", label: "Todas las líneas" },
		...(researchLinesQuery.data?.map((line) => ({ value: line.id, label: line.name })) ?? []),
	])

	const journalKindItems = [
		{ value: "", label: "Todas" },
		{ value: "wos", label: "Web of Science" },
		{ value: "scopus", label: "Scopus" },
	]

	$effect(() => {
		if (careerId && !careerItems.some((career) => career.value === careerId)) {
			careerId = ""
		}
	})
</script>

<section class="border-y border-line py-4">
	<div
		class="grid gap-5 md:grid-cols-[minmax(0,1.6fr)_minmax(0,0.7fr)_minmax(0,1.3fr)_minmax(0,0.9fr)_auto] md:items-end"
	>
		<label class="block">
			<span class="block text-[11px] tracking-[0.14em] text-muted uppercase">Buscar</span>
			<input
				type="search"
				bind:value={search}
				placeholder="Título, línea o DOI"
				class="mt-1.5 h-9 w-full rounded-sm border border-line bg-paper px-3 text-[13px] text-ink outline-none transition placeholder:text-muted focus:border-corp-blue focus:ring-2 focus:ring-corp-blue/10"
			/>
		</label>

		<div class="space-y-1.5">
			<Label>Año</Label>
			<Select items={yearItems} bind:value={year} ariaLabel="Año" placeholder="Todos" />
		</div>

		<div class="space-y-1.5">
			<Label>Línea de investigación</Label>
			<Select
				items={researchLineItems}
				bind:value={researchLineId}
				ariaLabel="Línea de investigación"
				placeholder="Todas las líneas"
			/>
		</div>

		<div class="space-y-1.5">
			<Label>Indexación</Label>
			<Select
				items={journalKindItems}
				bind:value={journalKind}
				ariaLabel="Indexación"
				placeholder="Todas"
			/>
		</div>

		<Button variant="secondary" onclick={onClear}>
			<RotateCcw class="size-3.5" />
			Limpiar
		</Button>
	</div>

	<details class="group mt-3">
		<summary
			class="cursor-pointer list-none py-1 text-[11px] tracking-[0.14em] text-muted uppercase transition hover:text-ink [&::-webkit-details-marker]:hidden"
		>
			Más filtros
		</summary>
		<div class="mt-4 grid gap-5 sm:grid-cols-2">
			<div class="space-y-1.5">
				<Label>Departamento</Label>
				<Select
					items={departmentItems}
					bind:value={departmentId}
					ariaLabel="Departamento"
					placeholder="Todos los departamentos"
				/>
			</div>

			<div class="space-y-1.5">
				<Label>Carrera</Label>
				<Select
					items={careerItems}
					bind:value={careerId}
					ariaLabel="Carrera"
					placeholder="Todas las carreras"
					disabled={!departmentId}
				/>
			</div>
		</div>
	</details>
</section>
