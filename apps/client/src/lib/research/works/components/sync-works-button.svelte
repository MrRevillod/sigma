<script lang="ts">
	import { toast } from "svelte-sonner"
	import { Loader, RefreshCw, CircleAlert } from "@lucide/svelte"

	import { authStore } from "$auth/store.svelte"
	import { useSyncWorksMutation } from "$works/queries"

	import Button from "$shared/components/ui/button.svelte"

	interface Props {
		academicId: string
		orcid: string | null
	}

	let { academicId, orcid }: Props = $props()

	const mutation = useSyncWorksMutation()

	async function handleSync() {
		if (!orcid) return
		try {
			const result = await mutation.mutateAsync(academicId)
			if (result.errors.length === 0) {
				toast.success(
					`Sincronización completa: ${result.worksCreated} nuevas · ${result.authorshipsUnlinked} desvinculadas`,
				)
			} else {
				toast.warning(
					`Sincronización parcial: ${result.worksCreated} nuevas · ${result.authorshipsUnlinked} desvinculadas · ${result.errors.length} errores`,
				)
			}
		} catch {
			toast.error("Error al sincronizar publicaciones")
		}
	}
</script>

{#if authStore.isAuthenticated}
	{#if !orcid || orcid === "NO TIENE" || orcid === "-"}
		<Button
			variant="secondary"
			type="button"
			disabled
			class="cursor-not-allowed"
			title="El académico no tiene ORCID asociado"
		>
			<CircleAlert class="size-3.5" />
			Sin ORCID
		</Button>
	{:else}
		<Button type="button" onclick={handleSync} disabled={mutation.isPending}>
			{#if mutation.isPending}
				<Loader class="size-3.5 animate-spin" />
				Sincronizando...
			{:else}
				<RefreshCw class="size-3.5" />
				Sincronizar Publicaciones
			{/if}
		</Button>
	{/if}
{/if}
