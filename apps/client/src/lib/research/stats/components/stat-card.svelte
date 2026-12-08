<script lang="ts">
	type Variant = "neutral" | "blue" | "gold" | "muted"

	interface Props {
		label: string
		value: number
		variant?: Variant
	}

	let { label, value, variant = "neutral" }: Props = $props()

	const valueClass: Record<Variant, string> = {
		neutral: "text-ink",
		blue: "text-corp-blue",
		gold: "text-gold-ink",
		muted: "text-muted",
	}
</script>

<div class="flex flex-col gap-1 border-t border-line pt-4">
	<p class="text-[11px] font-medium tracking-[0.14em] uppercase text-muted">{label}</p>
	<p class="font-medium text-[32px] leading-none tabular-nums {valueClass[variant]}">
		{value}
	</p>
</div>
