<script lang="ts">
	interface LineEntry {
		id: string
		name: string
		count: number
	}

	interface Props {
		lines: LineEntry[]
	}

	let { lines }: Props = $props()
</script>

<div class="mt-4 flex flex-wrap gap-x-6 gap-y-2">
	{#each lines as line (line.id)}
		<a
			href={`/works?researchLineId=${line.id}`}
			class="group inline-flex min-h-6 items-baseline gap-1.5 text-[13px] text-ink transition-colors hover:text-corp-blue"
		>
			<span
				class="underline decoration-transparent underline-offset-4 transition group-hover:decoration-corp-blue/40"
			>
				{line.name}
			</span>
			<span class="text-[12px] text-muted tabular-nums">{line.count}</span>
		</a>
	{/each}
</div>
