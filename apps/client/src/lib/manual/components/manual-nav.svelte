<script lang="ts">
	import { ChevronDown } from "@lucide/svelte"
	import { page } from "$app/state"

	import { MANUAL_BASE_PATH, MANUAL_CHAPTERS, findPage } from "$manual/sections"

	const active = $derived(findPage(page.params.section, page.params.page))

	let open = $state<Record<string, boolean>>({})

	$effect(() => {
		const chapter = active?.chapter
		if (chapter && !chapter.page) {
			open[chapter.slug] = true
		}
	})

	function isChapterActive(slug: string): boolean {
		return active?.chapter.slug === slug
	}

	function isPageActive(chapterSlug: string, pageSlug: string): boolean {
		return active?.chapter.slug === chapterSlug && active.page.slug === pageSlug
	}
</script>

<nav
	class="flex flex-col border-t border-line lg:w-52 lg:border-t-0 lg:border-r lg:pr-6"
	aria-label="Secciones del manual"
>
	{#each MANUAL_CHAPTERS as chapter (chapter.slug)}
		{#if chapter.page}
			<a
				href="{MANUAL_BASE_PATH}/{chapter.slug}"
				aria-current={isChapterActive(chapter.slug) ? "page" : undefined}
				class="flex items-center gap-2.5 border-b border-line py-2.5 text-sm transition-colors {isChapterActive(
					chapter.slug,
				)
					? 'font-medium text-ink'
					: 'text-muted hover:text-ink'}"
			>
				<chapter.icon class="size-4 shrink-0" />
				<span>{chapter.title}</span>
			</a>
		{:else}
			<button
				type="button"
				onclick={() => (open[chapter.slug] = !open[chapter.slug])}
				aria-expanded={open[chapter.slug]}
				class="flex items-center gap-2.5 border-b border-line py-2.5 text-sm transition-colors {isChapterActive(
					chapter.slug,
				)
					? 'font-medium text-ink'
					: 'text-muted hover:text-ink'}"
			>
				<chapter.icon class="size-4 shrink-0" />
				<span class="flex-1 text-left">{chapter.title}</span>
				<ChevronDown
					class="size-4 shrink-0 transition-transform {open[chapter.slug]
						? 'rotate-180'
						: ''}"
				/>
			</button>

			{#if open[chapter.slug]}
				<div class="flex flex-col border-b border-line py-2 pl-4">
					{#each chapter.children ?? [] as child (child.slug)}
						<a
							href="{MANUAL_BASE_PATH}/{chapter.slug}/{child.slug}"
							aria-current={isPageActive(chapter.slug, child.slug)
								? "page"
								: undefined}
							class="border-l px-3 py-1.5 text-[13px] transition-colors {isPageActive(
								chapter.slug,
								child.slug,
							)
								? 'border-corp-blue font-medium text-ink'
								: 'border-line text-muted hover:text-ink'}"
						>
							{child.title}
						</a>
					{/each}
				</div>
			{/if}
		{/if}
	{/each}
</nav>
