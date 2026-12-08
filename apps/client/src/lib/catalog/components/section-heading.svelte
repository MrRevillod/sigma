<script lang="ts">
	interface Props {
		title: string
		id?: string
		href?: string
		linkLabel?: string
	}

	let { title, id, href, linkLabel }: Props = $props()
</script>

<div {id} class="mb-5 flex items-baseline justify-between gap-4 border-b border-line pb-3">
	<h2 class="font-serif text-[22px] leading-none text-ink">{title}</h2>
	{#if href && linkLabel}
		<a
			{href}
			class="shrink-0 inline-flex min-h-6 items-center text-[12px] text-muted underline decoration-line underline-offset-4 transition hover:text-ink hover:decoration-ink"
		>
			{linkLabel}
		</a>
	{/if}
</div>
