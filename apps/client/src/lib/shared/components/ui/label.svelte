<script lang="ts">
	import type { Snippet } from "svelte"

	let {
		class: className = "",
		children,
		...restProps
	}: {
		class?: string
		children: Snippet
	} = $props()
</script>

<label
	class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted {className}"
	{...restProps}
>
	{@render children?.()}
</label>
