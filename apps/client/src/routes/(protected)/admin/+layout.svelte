<script lang="ts">
	import type { Snippet } from "svelte"

	import { page } from "$app/state"
	import {
		BookOpen,
		BookText,
		GraduationCap,
		Users,
		GitFork,
		Settings,
		Menu,
	} from "@lucide/svelte"

	let { children }: { children: Snippet } = $props()

	const navItems = [
		{ href: "/admin/config", label: "Configuración", icon: Settings },
		{ href: "/admin/research-lines", label: "Líneas Investigación", icon: GitFork },
		{ href: "/academics", label: "Académicos", icon: GraduationCap },
		{ href: "/works", label: "Publicaciones", icon: BookOpen },
		{ href: "/admin/users", label: "Usuarios", icon: Users },
		{ href: "/admin/manual", label: "Manual", icon: BookText },
	] as const

	const currentPagePath = $derived(page.url.pathname)
	const isManual = $derived(currentPagePath.startsWith("/admin/manual"))
	const isNavItemActive = (href: string) =>
		currentPagePath === href || currentPagePath.startsWith(`${href}/`)

	let collapsed = $state(false)
</script>

<div class="mx-auto max-w-6xl px-6 py-8">
	<div class="flex flex-col gap-8 lg:flex-row lg:items-start">
		{#if !isManual}
			<aside
				class="relative hidden shrink-0 self-start border-r border-line bg-paper transition-all duration-200 lg:sticky lg:top-0 lg:block {collapsed
					? 'w-16'
					: 'w-64'}"
			>
				<div
					class="flex items-center border-b border-line px-4 py-4 {collapsed
						? 'justify-center px-3'
						: 'justify-between'}"
				>
					{#if !collapsed}
						<div>
							<h1 class="font-serif text-[20px] leading-tight text-ink">
								Administración
							</h1>
							<p class="mt-1 text-sm text-muted">Gestión del sistema</p>
						</div>
					{/if}
					<button
						type="button"
						class="flex size-8 items-center justify-center rounded-sm text-muted transition-colors hover:bg-paper-deep hover:text-ink"
						onclick={() => (collapsed = !collapsed)}
						title={collapsed ? "Expandir menú" : "Colapsar menú"}
					>
						<Menu class="size-5" />
					</button>
				</div>

				<nav class="py-2">
					{#each navItems as item (item.href)}
						<a
							href={item.href}
							class="flex items-center px-3 py-2 text-sm transition-colors {isNavItemActive(
								item.href,
							)
								? 'border-corp-blue bg-paper-deep text-ink'
								: 'border-transparent text-muted hover:bg-paper-deep/60 hover:text-ink'} {collapsed
								? 'justify-center px-0'
								: 'gap-2.5 border-l'}"
							title={collapsed ? item.label : undefined}
						>
							<item.icon class="size-4 shrink-0" />
							{#if !collapsed}
								{item.label}
							{/if}
						</a>
					{/each}
				</nav>
			</aside>
		{/if}

		<div class="min-w-0 flex-1">
			{@render children()}
		</div>
	</div>
</div>
