<script lang="ts">
	interface Props {
		total: number
		wos: number
		scopus: number
		unindexed: number
	}

	let { total, wos, scopus, unindexed }: Props = $props()

	const items = $derived([
		{ value: total, label: "Total publicaciones", tone: "text-ink" },
		{ value: wos, label: "WoS", tone: "text-corp-blue" },
		{ value: scopus, label: "Scopus", tone: "text-gold-ink" },
		{ value: unindexed, label: "Sin indexar", tone: "text-muted" },
	])
</script>

<section class="grid grid-cols-2 gap-y-6 border-y border-line py-6 sm:grid-cols-4">
	{#each items as item (item.label)}
		<div
			class="flex flex-col gap-1 sm:border-l sm:border-line sm:pl-6 sm:first:border-l-0 sm:first:pl-0"
		>
			<span class="font-medium text-[32px] leading-none tabular-nums {item.tone}">
				{item.value}
			</span>
			<span class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted">
				{item.label}
			</span>
		</div>
	{/each}
</section>
