<script lang="ts">
	import { ChevronDown, Check } from "@lucide/svelte"
	import { Select as SelectPrimitive } from "bits-ui"

	type Item = {
		value: string
		label: string
	}

	let {
		items = [],
		placeholder = "Seleccionar...",
		value = $bindable(""),
		disabled = false,
		id,
		class: className = "",
		onValueChange,
		ariaLabel,
	}: {
		items: Item[]
		placeholder?: string
		value?: string
		disabled?: boolean
		id?: string
		class?: string
		onValueChange?: (value: string) => void
		ariaLabel?: string
	} = $props()

	function handleValueChange(v: string) {
		if (v !== value) {
			value = v
			onValueChange?.(v)
		}
	}

	const displayText = $derived(items.find((item) => item.value === value)?.label ?? placeholder)
</script>

<SelectPrimitive.Root type="single" {value} onValueChange={handleValueChange} {disabled} {items}>
	<SelectPrimitive.Trigger
		{id}
		aria-label={ariaLabel ? `${ariaLabel}: ${displayText}` : undefined}
		class="inline-flex h-9 w-full touch-none select-none items-center rounded-sm border border-line bg-paper px-3 text-sm text-ink outline-none transition-colors data-disabled:cursor-not-allowed data-disabled:opacity-50 focus:border-corp-blue focus:ring-2 focus:ring-corp-blue/10 data-placeholder:text-muted {className}"
	>
		<span class="min-w-0 flex-1 truncate text-left">
			<SelectPrimitive.Value {placeholder} />
		</span>
		<ChevronDown class="ml-auto size-4 shrink-0 text-muted" />
	</SelectPrimitive.Trigger>
	<SelectPrimitive.Portal>
		<SelectPrimitive.Content
			class="z-50 max-h-64 w-(--bits-select-anchor-width) min-w-32 overflow-hidden rounded-sm border border-line bg-paper p-1 shadow-lg"
			sideOffset={4}
		>
			<SelectPrimitive.Viewport>
				{#each items as item (item.value)}
					<SelectPrimitive.Item
						class="flex h-9 w-full cursor-pointer select-none items-center rounded-sm px-3 py-2 text-sm text-ink outline-none transition-colors data-highlighted:bg-paper-deep data-state-checked:bg-paper-deep"
						value={item.value}
						label={item.label}
					>
						{#snippet children({ selected })}
							<span class="flex-1">{item.label}</span>
							{#if selected}
								<Check class="size-4 shrink-0 text-corp-blue" />
							{/if}
						{/snippet}
					</SelectPrimitive.Item>
				{/each}
			</SelectPrimitive.Viewport>
		</SelectPrimitive.Content>
	</SelectPrimitive.Portal>
</SelectPrimitive.Root>
