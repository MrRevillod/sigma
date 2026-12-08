<script lang="ts">
	import type { Component, Snippet } from "svelte"
	import { expoOut } from "svelte/easing"
	import { slide } from "svelte/transition"

	import { ChevronDown } from "@lucide/svelte"

	interface Props {
		title: string
		description?: string
		icon: Component
		open: boolean
		ontoggle: () => void
		first?: boolean
		action?: Snippet
		barAction?: Snippet
		children: Snippet
	}

	let {
		title,
		description,
		icon: Icon,
		open,
		ontoggle,
		first = false,
		action,
		barAction,
		children,
	}: Props = $props()
</script>

<section class="border-b border-line {first ? 'border-t' : ''}">
	<div class="flex items-center">
		<button
			type="button"
			class="flex min-w-0 flex-1 items-start gap-3 py-4 pr-2 text-left"
			onclick={ontoggle}
			aria-expanded={open}
		>
			<Icon class="mt-1 size-4 shrink-0 text-muted" />
			<div class="min-w-0">
				<h2 class="font-serif text-[19px] leading-tight text-ink">
					{title}
				</h2>
				{#if open && description}
					<span class="mt-1 block text-sm text-muted">
						{description}
					</span>
				{/if}
			</div>
		</button>

		{#if open && action}
			<div class="shrink-0 pr-1">{@render action()}</div>
		{/if}

		{#if barAction}
			<div class="shrink-0 pr-1">{@render barAction()}</div>
		{/if}

		<button
			type="button"
			class="flex items-center self-stretch px-3"
			onclick={ontoggle}
			aria-expanded={open}
			aria-label={open ? `Contraer ${title}` : `Expandir ${title}`}
		>
			<ChevronDown
				class={`size-4 text-muted transition-transform ${open ? "rotate-180" : ""}`}
			/>
		</button>
	</div>

	{#if open}
		<div
			class="border-t border-line py-6"
			transition:slide={{ duration: 250, easing: expoOut }}
		>
			{@render children?.()}
		</div>
	{/if}
</section>
