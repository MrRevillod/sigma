<script lang="ts">
	import type { User } from "$lib/users/entity"
	import type { TableFeatures } from "@tanstack/svelte-table"

	import { toast } from "svelte-sonner"
	import { useQuery } from "$shared/http/tanstack"

	import { usersService } from "$users/service"
	import { inlineTryAsync } from "$shared/try"
	import { createColumnHelper } from "@tanstack/svelte-table"
	import { Loader, CircleAlert, Plus } from "@lucide/svelte"

	import Button from "$shared/components/ui/button.svelte"
	import DataTable from "$shared/components/ui/data-table.svelte"
	import UserDialog from "$auth/components/user-dialog.svelte"

	let search = $state("")
	let showDialog = $state(false)
	let editingUser: User | null = $state(null)

	const usersQuery = useQuery(() => ({
		queryKey: ["users", search],
		queryFn: () => usersService.list(search ? { search } : undefined),
	}))

	const users = $derived(usersQuery.data ?? [])

	function openCreate() {
		editingUser = null
		showDialog = true
	}

	function openEdit(u: User) {
		editingUser = u
		showDialog = true
	}

	async function handleDelete(u: User) {
		if (!window.confirm(`¿Eliminar a "${u.name}"? Esta acción no se puede deshacer.`)) return

		const [_, e] = await inlineTryAsync(async () => {
			await usersService.delete(u.id)
			toast.success("Usuario eliminado")
			void usersQuery.refetch()
		})

		if (e !== null) {
			toast.error("Error al eliminar el usuario")
		}
	}

	const helper = createColumnHelper<TableFeatures, User>()

	const columns = [
		helper.accessor("name", { header: "Nombre" }),
		helper.accessor("email", { header: "Email" }),
		helper.accessor((row) => (row.role.code === "admin" ? "Administrador" : row.role.code), {
			header: "Rol",
		}),
	]
</script>

<div class="mx-auto max-w-[1200px]">
	<header class="mb-6">
		<h1 class="font-serif text-[26px] leading-tight text-ink sm:text-[30px]">Usuarios</h1>
		<p class="mt-1 text-sm text-muted">
			Cuentas con acceso a la administración de la plataforma.
		</p>
	</header>

	<div class="mb-4 flex items-end justify-between gap-4 border-b border-line pb-3">
		<div class="relative w-full max-w-sm">
			<input
				type="text"
				bind:value={search}
				placeholder="Buscar usuarios..."
				class="h-9 w-full rounded-sm border border-line bg-paper pl-9 pr-3 text-sm text-ink outline-none transition-colors placeholder:text-muted focus:border-corp-blue focus:ring-2 focus:ring-corp-blue/10"
			/>
			<svg
				class="absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted"
				fill="none"
				stroke="currentColor"
				stroke-width="2"
				viewBox="0 0 24 24"
			>
				<circle cx="11" cy="11" r="8" />
				<path d="m21 21-4.3-4.3" />
			</svg>
		</div>
		<Button onclick={openCreate}>
			<Plus class="size-4" />
			Crear usuario
		</Button>
	</div>

	{#if usersQuery.isPending}
		<div class="flex items-center justify-center py-16">
			<Loader class="size-6 animate-spin text-muted" />
		</div>
	{:else if usersQuery.isError}
		<div class="flex flex-col items-center justify-center py-16 text-center">
			<CircleAlert class="size-8 text-red-500" />
			<p class="mt-3 text-sm text-muted">Error al cargar los usuarios.</p>
		</div>
	{:else}
		<DataTable data={users} {columns} onRowClick={(u: User) => openEdit(u)} />
	{/if}
</div>

<UserDialog
	user={editingUser}
	bind:open={showDialog}
	onClose={() => (showDialog = false)}
	onDelete={handleDelete}
/>
