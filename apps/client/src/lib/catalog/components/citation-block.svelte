<script lang="ts">
	import { toast } from "svelte-sonner"

	interface Props {
		citation: string
	}

	let { citation }: Props = $props()

	async function copyCitation() {
		try {
			await navigator.clipboard.writeText(citation)
			toast.success("Cita copiada")
		} catch {
			toast.error("No se pudo copiar la cita")
		}
	}
</script>

<div class="border-t border-line pt-4">
	<h2 class="text-[11px] font-medium tracking-[0.18em] text-muted uppercase">Cita sugerida</h2>
	<p class="mt-2 font-serif text-[12.5px] leading-relaxed break-words text-ink/80">
		{citation}
	</p>
	<button
		type="button"
		class="mt-2 inline-flex min-h-6 items-center text-[11px] font-medium text-corp-blue underline decoration-corp-blue/30 underline-offset-4 transition hover:decoration-corp-blue"
		onclick={copyCitation}
	>
		Copiar cita
	</button>
</div>
