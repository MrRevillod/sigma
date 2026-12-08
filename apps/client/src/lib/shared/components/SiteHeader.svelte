<script lang="ts">
	import { page } from "$app/state"
	import { goto } from "$app/navigation"
	import { authStore } from "$auth/store.svelte"
	import { authService } from "$auth/service"
	import { useMutation } from "$shared/http/tanstack"
	import { LogIn, LogOut } from "@lucide/svelte"

	const logoutMutation = useMutation(() => ({
		mutationFn: () => authService.logout(),
		onSuccess: () => {
			authStore.clearSession()
			void goto("/")
		},
	}))

	const path = $derived(page.url.pathname)

	const nav = $derived([
		{ href: "/", label: "Inicio" },
		{ href: "/works", label: "Publicaciones" },
		{
			href: authStore.isAuthenticated ? "/academics" : "/public/academics",
			label: "Académicos",
		},
		{ href: "/stats", label: "Cifras" },
	])

	function isActive(href: string): boolean {
		if (href === "/") return path === "/"
		return path.startsWith(href)
	}

	function linkClass(href: string): string {
		const base = "inline-flex min-h-6 items-center border-b-2 pb-0.5"
		return isActive(href)
			? `${base} border-corp-blue text-ink`
			: `${base} border-transparent text-muted transition hover:border-line hover:text-ink`
	}
</script>

<header class="border-b border-line bg-paper py-4">
	<div
		class="mx-auto flex max-w-6xl flex-col gap-3 px-6 py-8 sm:flex-row sm:items-center sm:justify-between sm:gap-6 sm:py-0 lg:h-19"
	>
		<a href="/" class="flex shrink-0 items-center gap-4">
			<img
				src="/logo-uct.webp"
				alt="Universidad Católica de Temuco"
				class="h-8 w-8 object-contain"
			/>
			<span class="flex flex-col">
				<span
					class="font-serif text-[20px] leading-none tracking-[-0.01em] text-ink sm:text-[24px]"
				>
					Publicaciones Académicas
				</span>
				<span class="mt-1.5 text-[11px] font-medium tracking-[0.12em] text-muted uppercase">
					Sistema de gestión y análisis · Facultad de Ingeniería · UCT
				</span>
			</span>
		</a>

		<nav class="flex flex-wrap items-center gap-x-6 gap-y-1 text-[13px] sm:justify-end">
			{#each nav as item (item.href)}
				<a href={item.href} class={linkClass(item.href)}>{item.label}</a>
			{/each}

			{#if authStore.isAuthenticated}
				<a href="/admin" class={linkClass("/admin")}>Administración</a>
				<button
					type="button"
					class="inline-flex min-h-6 items-center gap-1 border-b-2 border-transparent pb-0.5 text-muted transition hover:text-ink disabled:opacity-50"
					onclick={() => logoutMutation.mutate()}
					disabled={logoutMutation.isPending}
				>
					<LogOut class="size-3.5" />
					Salir
				</button>
			{:else}
				<a
					href="/login"
					class="inline-flex min-h-6 items-center gap-1 border-b-2 border-transparent pb-0.5 text-muted transition hover:text-ink"
				>
					<LogIn class="size-3.5" />
					Ingresar
				</a>
			{/if}
		</nav>
	</div>
</header>
