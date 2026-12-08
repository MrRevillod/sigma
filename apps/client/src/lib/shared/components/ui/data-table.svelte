<script lang="ts" generics="TData extends RowData">
	import type { Snippet } from "svelte"

	import {
		createTable,
		FlexRender,
		tableFeatures,
		rowSortingFeature,
		createSortedRowModel,
		type ColumnDef,
		type RowData,
	} from "@tanstack/svelte-table"
	import { ChevronDown, ChevronUp } from "@lucide/svelte"

	// eslint-disable-next-line @typescript-eslint/no-explicit-any
	type FlexColumnDef<T extends RowData> = ColumnDef<any, T, any>

	interface DataTableProps<T extends RowData> {
		columns: FlexColumnDef<T>[]
		data: T[]
		onRowClick?: (row: T) => void
		search?: string
		searchFields?: string[]
		pageSize?: number
		moreLabel?: string
		mobileCard?: Snippet<[T]>
		class?: string
		tableClass?: string
	}

	let {
		columns,
		data,
		onRowClick,
		search = $bindable(""),
		searchFields = [] as string[],
		pageSize = 15,
		moreLabel = "Mostrar más",
		mobileCard,
		class: className = "",
		tableClass = "",
	}: DataTableProps<TData> = $props()

	const filtered = $derived.by(() => {
		if (!search || searchFields.length === 0) return data

		return data.filter((row) =>
			searchFields.some((field) => {
				const val = row[field as keyof TData]
				return String(val ?? "")
					.toLowerCase()
					.includes(search.toLowerCase())
			}),
		)
	})

	const features = tableFeatures({
		rowSortingFeature,
		sortedRowModel: createSortedRowModel(),
	})

	const table = createTable(
		{
			features,
			// eslint-disable-next-line svelte/no-unused-svelte-ignore
			// svelte-ignore state_referenced_locally
			columns,
			get data() {
				return filtered
			},
		},
		(state) => ({ sorting: state.sorting }),
	)

	// svelte-ignore state_referenced_locally
	let shown = $state(pageSize)
	let lastData: TData[] | undefined

	$effect(() => {
		if (lastData === data) return
		lastData = data
		shown = pageSize
	})

	const visibleRows = $derived(table.getRowModel().rows.slice(0, shown))

	function handleRowKey(event: KeyboardEvent, row: TData) {
		if (!onRowClick) return
		if (event.key === "Enter" || event.key === " ") {
			event.preventDefault()
			onRowClick(row)
		}
	}
</script>

<div class="w-full overflow-hidden border-y border-line bg-transparent {className}">
	<div class={mobileCard ? "hidden overflow-x-auto md:block" : "overflow-x-auto"}>
		<table class="w-full caption-bottom text-[13px] {tableClass}">
			<thead>
				{#each table.getHeaderGroups() as headerGroup (headerGroup.id)}
					<tr class="border-b border-line">
						{#each headerGroup.headers as header (header.id)}
							<th
								class="px-3 py-2.5 text-left text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								scope="col"
								aria-sort={header.column.getCanSort()
									? header.column.getIsSorted() === "asc"
										? "ascending"
										: header.column.getIsSorted() === "desc"
											? "descending"
											: "none"
									: undefined}
							>
								{#if header.column.getCanSort()}
									<button
										type="button"
										class="inline-flex w-full items-center gap-1 text-left transition-colors hover:text-ink"
										onclick={header.column.getToggleSortingHandler()}
									>
										<FlexRender {header} />
										{#if header.column.getIsSorted() === "asc"}
											<ChevronUp class="size-3.5 shrink-0" />
										{:else if header.column.getIsSorted() === "desc"}
											<ChevronDown class="size-3.5 shrink-0" />
										{/if}
									</button>
								{:else}
									<span class="inline-flex items-center gap-1">
										<FlexRender {header} />
									</span>
								{/if}
							</th>
						{/each}
					</tr>
				{/each}
			</thead>
			<tbody>
				{#each visibleRows as row (row.id)}
					<tr
						class="border-b border-line transition-colors last:border-0 hover:bg-paper-deep/60 {onRowClick
							? 'cursor-pointer'
							: ''}"
						role={onRowClick ? "button" : undefined}
						tabindex={onRowClick ? 0 : undefined}
						onclick={() => onRowClick?.(row.original)}
						onkeydown={(event) => handleRowKey(event, row.original)}
					>
						{#each row.getAllCells() as cell (cell.id)}
							<td class="px-3 py-3 text-ink">
								<FlexRender {cell} />
							</td>
						{/each}
					</tr>
				{/each}
			</tbody>
		</table>
	</div>

	{#if mobileCard}
		<div class="md:hidden">
			{#each visibleRows as row (row.id)}
				<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
				<div
					class="border-b border-line px-3 py-4 transition-colors last:border-0 {onRowClick
						? 'cursor-pointer hover:bg-paper-deep/60'
						: ''}"
					role={onRowClick ? "button" : undefined}
					tabindex={onRowClick ? 0 : undefined}
					onclick={() => onRowClick?.(row.original)}
					onkeydown={(event) => handleRowKey(event, row.original)}
				>
					{@render mobileCard(row.original)}
				</div>
			{/each}
		</div>
	{/if}

	{#if filtered.length === 0}
		<p class="px-4 py-8 text-center text-sm text-muted">Sin resultados.</p>
	{/if}

	{#if filtered.length > 0}
		<div class="flex flex-col items-center gap-2 border-t border-line px-3 py-4">
			<p class="text-[11px] tracking-[0.14em] text-muted uppercase">
				Mostrando {visibleRows.length} de {filtered.length}
			</p>
			{#if visibleRows.length < filtered.length}
				<button
					type="button"
					class="text-[13px] text-corp-blue underline decoration-corp-blue/30 underline-offset-4 transition hover:decoration-corp-blue"
					onclick={() => (shown += pageSize)}
				>
					{moreLabel}
				</button>
			{/if}
		</div>
	{/if}
</div>
