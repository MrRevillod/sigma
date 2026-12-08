<script lang="ts">
	import type { FieldElementProps } from "@formisch/svelte"

	import { ChevronDown, Check } from "@lucide/svelte"
	import { Select as SelectPrimitive } from "bits-ui"

	import InputLabel from "./label.svelte"
	import InputErrors from "./errors.svelte"

	interface Item {
		label: string
		value: string
		disabled?: boolean
	}

	interface Props extends Omit<Partial<FieldElementProps>, "onchange"> {
		class?: string
		label?: string
		options: Item[]
		placeholder?: string
		required?: boolean
		input: string | string[] | null | undefined
		errors: [string, ...string[]] | null
		disabled?: boolean
		onValueChange?: (value: string) => void
	}

	let {
		class: className,
		label,
		name,
		options,
		placeholder = "",
		required,
		input,
		errors,
		disabled,
		onValueChange,
		...fieldProps
	}: Props = $props()

	let selectedValue = $state("")
	let hiddenRef: HTMLSelectElement | undefined = $state()

	let displayText = $derived(options.find((o) => o.value === selectedValue)?.label ?? placeholder)

	$effect(() => {
		const val = typeof input === "string" ? input : ""
		if (val !== selectedValue) {
			selectedValue = val
		}
	})

	function handleValueChange(v: string | undefined) {
		const val = v ?? ""
		if (val === selectedValue) return
		selectedValue = val
		onValueChange?.(val)
		if (hiddenRef) {
			hiddenRef.value = val
			hiddenRef.dispatchEvent(new Event("change", { bubbles: true }))
			hiddenRef.dispatchEvent(new Event("input", { bubbles: true }))
		}
	}
</script>

<div class={["grid gap-1.5", className]}>
	<InputLabel {name} {label} {required} />

	<select
		bind:this={hiddenRef}
		class="sr-only"
		aria-hidden="true"
		tabindex={-1}
		{...fieldProps}
		{name}
		{required}
	>
		<option value="">{placeholder}</option>
		{#each options as opt (opt.value)}
			<option value={opt.value} disabled={opt.disabled}>{opt.label}</option>
		{/each}
	</select>

	<SelectPrimitive.Root
		type="single"
		value={selectedValue}
		onValueChange={handleValueChange}
		{disabled}
	>
		<SelectPrimitive.Trigger
			aria-label={label ? `${label}: ${displayText}` : undefined}
			class="inline-flex h-9 w-full items-center rounded-sm border bg-paper px-3 text-sm text-ink outline-none transition-colors data-placeholder:text-muted {errors
				? 'border-red-500'
				: 'border-line focus:border-corp-blue focus:ring-2 focus:ring-corp-blue/10'}"
		>
			<span class="flex-1 truncate text-left">{displayText}</span>
			<ChevronDown class="ml-auto size-4 shrink-0 text-muted" />
		</SelectPrimitive.Trigger>
		<SelectPrimitive.Portal>
			<SelectPrimitive.Content
				class="z-50 max-h-64 w-(--bits-select-anchor-width) min-w-32 overflow-hidden rounded-sm border border-line bg-paper p-1 shadow-lg"
				sideOffset={4}
			>
				<SelectPrimitive.Viewport>
					{#each options as item (item.value)}
						<SelectPrimitive.Item
							class="flex h-9 w-full cursor-pointer select-none items-center rounded-sm px-3 py-2 text-sm text-ink outline-none transition-colors data-highlighted:bg-paper-deep data-state-checked:bg-paper-deep data-disabled:cursor-not-allowed data-disabled:opacity-40"
							value={item.value}
							label={item.label}
							disabled={item.disabled}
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

	<InputErrors {name} {errors} />
</div>
