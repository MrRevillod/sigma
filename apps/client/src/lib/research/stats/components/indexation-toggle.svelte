<script lang="ts">
	interface Props {
		kind: "wos" | "scopus"
	}

	let { kind = $bindable("wos") }: Props = $props()
</script>

<div class="flex shrink-0 overflow-hidden rounded-sm border border-line">
	<button
		type="button"
		class="px-2.5 py-1 text-[11px] font-medium tracking-[0.08em] uppercase transition-colors {kind ===
		'wos'
			? 'bg-paper-deep text-corp-blue'
			: 'text-muted hover:text-ink'}"
		onclick={() => (kind = "wos")}
	>
		WoS
	</button>
	<button
		type="button"
		class="border-l border-line px-2.5 py-1 text-[11px] font-medium tracking-[0.08em] uppercase transition-colors {kind ===
		'scopus'
			? 'bg-paper-deep text-gold-ink'
			: 'text-muted hover:text-ink'}"
		onclick={() => (kind = "scopus")}
	>
		Scopus
	</button>
</div>
