<script lang="ts">
	import { page } from "$app/state"
	import { goto } from "$app/navigation"

	import Button from "$shared/components/ui/button.svelte"

	const status = $derived(page.status)
	const is404 = $derived(status === 404)
	const message = $derived(page.error?.message)

	const title = $derived(is404 ? "Página no encontrada" : "Algo salió mal")
	const description = $derived(
		is404
			? "La página que buscas no existe o fue movida."
			: (message ?? "Ocurrió un error inesperado. Inténtalo nuevamente."),
	)
</script>

<div class="flex h-full flex-col items-center justify-center px-4 py-8 text-center">
	<p class="font-serif text-[64px] leading-none text-corp-blue">{status}</p>
	<h1 class="mt-4 font-serif text-[28px] leading-tight text-ink">{title}</h1>
	<p class="mt-2 max-w-md text-sm text-muted">{description}</p>
	<Button class="mt-6" onclick={() => goto("/")}>Volver al inicio</Button>
</div>
