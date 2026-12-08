<script lang="ts">
	interface Props {
		total: number
		wos: number
		scopus: number
		lines: number
	}

	let { total, wos, scopus, lines }: Props = $props()
</script>

<ul
	class="flex flex-wrap items-baseline gap-x-5 gap-y-1 border-y border-line py-3 text-[12px] text-muted"
>
	<li>
		<span class="font-medium text-ink tabular-nums">{total}</span>
		publicaciones
	</li>
	<li>
		<span class="font-medium text-ink tabular-nums">{wos}</span>
		en Web of Science
	</li>
	<li>
		<span class="font-medium text-ink tabular-nums">{scopus}</span>
		en Scopus
	</li>
	<li>
		<span class="font-medium text-ink tabular-nums">{lines}</span>
		líneas de investigación
	</li>
</ul>
