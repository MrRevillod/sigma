<script lang="ts">
	import type { Career } from "$careers/entity"
	import type { Department } from "$departments/entity"
	import type { AcademicCategory } from "$categories/entity"

	import { Search, RotateCcw, ChevronDown } from "@lucide/svelte"

	import Label from "$shared/components/ui/label.svelte"
	import Select from "$shared/components/ui/select.svelte"
	import Button from "$shared/components/ui/button.svelte"

	interface Props {
		search: string
		deptFilter: string
		careerFilter: string
		catFilter: string
		plantaFilter: string
		optionFilter: string
		departments: Department[] | undefined
		careers: Career[] | undefined
		categories: AcademicCategory[] | undefined
		onClear: () => void
		showUnlinked: boolean
		onToggleUnlinked: () => void
	}

	let {
		search = $bindable(),
		deptFilter = $bindable(),
		careerFilter = $bindable(),
		catFilter = $bindable(),
		plantaFilter = $bindable(),
		optionFilter = $bindable(),
		departments,
		careers,
		categories,
		onClear,
		showUnlinked,
		onToggleUnlinked,
	}: Props = $props()

	const deptItems = $derived([
		{ value: "", label: "Todos" },
		...(departments?.map((d) => ({ value: d.id, label: d.name })) ?? []),
	])

	const careerItems = $derived([
		{
			value: "",
			label: deptFilter ? "Todas las carreras" : "Selecciona un departamento primero",
		},
		...(careers?.map((c) => ({ value: c.id, label: c.name })) ?? []),
	])

	const catItems = $derived([
		{ value: "", label: "Todas" },
		...(categories?.map((c) => ({ value: c.id, label: c.name })) ?? []),
	])

	const plantaItems = [
		{ value: "", label: "Todas" },
		{ value: "adjunta", label: "Adjunta" },
		{ value: "permanente", label: "Permanente" },
	]

	const optionItems = [
		{ value: "", label: "Todas" },
		{ value: "teaching", label: "Docencia" },
		{ value: "research", label: "Investigación" },
	]

	const hasActiveFilters = $derived(
		Boolean(
			search.trim() ||
			deptFilter ||
			careerFilter ||
			catFilter ||
			plantaFilter ||
			optionFilter ||
			showUnlinked,
		),
	)

	const secondaryActiveCount = $derived(
		[careerFilter, optionFilter, showUnlinked].filter(Boolean).length,
	)

	let moreOpen = $state(false)
	let didInit = false

	$effect(() => {
		if (didInit) return
		didInit = true
		if (secondaryActiveCount > 0) moreOpen = true
	})

	$effect(() => {
		if (!careers || !careerFilter) return
		if (!careerItems.some((career) => career.value === careerFilter)) {
			careerFilter = ""
		}
	})
</script>

<section class="border-t border-line py-4">
	<div
		class="grid gap-5 sm:grid-cols-2 lg:grid-cols-[minmax(0,1.8fr)_repeat(3,minmax(0,1fr))_auto] lg:items-end"
	>
		<label class="block sm:col-span-2 lg:col-span-1">
			<span class="block text-[11px] tracking-[0.14em] text-muted uppercase">Buscar</span>
			<div class="relative mt-1.5">
				<Search class="absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted" />
				<input
					type="search"
					bind:value={search}
					placeholder="Nombre, apellido o email"
					class="h-9 w-full rounded-sm border border-line bg-paper pl-9 pr-3 text-[13px] text-ink outline-none transition placeholder:text-muted focus:border-corp-blue focus:ring-2 focus:ring-corp-blue/10"
				/>
			</div>
		</label>

		<div class="space-y-1.5">
			<Label>Departamento</Label>
			<Select
				items={deptItems}
				bind:value={deptFilter}
				placeholder="Todos"
				ariaLabel="Departamento"
			/>
		</div>

		<div class="space-y-1.5">
			<Label>Categoría</Label>
			<Select
				items={catItems}
				bind:value={catFilter}
				placeholder="Todas"
				ariaLabel="Categoría"
			/>
		</div>

		<div class="space-y-1.5">
			<Label>Planta</Label>
			<Select
				items={plantaItems}
				bind:value={plantaFilter}
				placeholder="Todas"
				ariaLabel="Planta"
			/>
		</div>

		<Button
			variant="secondary"
			class="w-full lg:w-auto"
			onclick={onClear}
			disabled={!hasActiveFilters}
		>
			<RotateCcw class="size-3.5" />
			Limpiar
		</Button>
	</div>

	<details bind:open={moreOpen} class="mt-3">
		<summary
			class="flex cursor-pointer list-none items-center gap-2 py-1 text-[11px] tracking-[0.14em] text-muted uppercase transition hover:text-ink [&::-webkit-details-marker]:hidden"
		>
			Más filtros
			{#if secondaryActiveCount > 0}
				<span
					class="inline-flex size-4 items-center justify-center rounded-full bg-corp-blue text-[10px] leading-none font-medium text-white"
				>
					{secondaryActiveCount}
				</span>
			{/if}
			<span
				class="inline-flex transition-transform duration-200 {moreOpen ? 'rotate-180' : ''}"
			>
				<ChevronDown class="size-3.5" />
			</span>
		</summary>

		<div class="mt-4 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
			<div class="space-y-1.5">
				<Label>Carrera</Label>
				<Select
					items={careerItems}
					bind:value={careerFilter}
					placeholder={deptFilter
						? "Todas las carreras"
						: "Selecciona un departamento primero"}
					ariaLabel="Carrera"
					disabled={!deptFilter}
				/>
			</div>

			<div class="space-y-1.5">
				<Label>Opción</Label>
				<Select
					items={optionItems}
					bind:value={optionFilter}
					placeholder="Todas"
					ariaLabel="Opción"
				/>
			</div>

			<label class="flex h-9 items-center gap-2 self-end text-sm text-muted">
				<input
					type="checkbox"
					checked={showUnlinked}
					onchange={onToggleUnlinked}
					class="size-4 rounded-sm border-line text-corp-blue accent-corp-blue"
				/>
				Mostrar desvinculados
			</label>
		</div>
	</details>
</section>
