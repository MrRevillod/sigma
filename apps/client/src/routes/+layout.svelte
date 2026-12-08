<script lang="ts">
	import type { Snippet } from "svelte"

	import { Toaster } from "svelte-sonner"
	import { queryClient } from "$shared/http/tanstack"
	import { QueryClientProvider } from "@tanstack/svelte-query"

	import SiteHeader from "$shared/components/SiteHeader.svelte"
	import PreHeader from "$shared/components/PreHeader.svelte"

	import "./layout.css"

	let { children }: { children: Snippet } = $props()
</script>

<svelte:head>
	<title>Publicaciones Académicas · Facultad de Ingeniería UCT</title>
	<meta
		name="description"
		content="Sistema de gestión y análisis de la producción científica de la Facultad de Ingeniería de la Universidad Católica de Temuco."
	/>
</svelte:head>

<QueryClientProvider client={queryClient}>
	<div class="app-shell flex flex-col">
		<PreHeader />
		<SiteHeader />
		<main class="min-h-0 flex-1 overflow-y-auto bg-paper">
			{@render children()}
		</main>
	</div>

	<Toaster richColors position="top-right" />
</QueryClientProvider>
