<script lang="ts">
	import type { Snippet } from "svelte"

	let { children }: { children: Snippet } = $props()
</script>

<div class="mx-auto max-w-6xl px-6 py-8">
	{@render children()}
</div>
