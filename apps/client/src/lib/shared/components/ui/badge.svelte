<script lang="ts">
	import type { Snippet } from "svelte"
	import { tv, type VariantProps } from "tailwind-variants"

	const badgeVariants = tv({
		base: "inline-flex items-center rounded-sm px-2 py-0.5 text-[11px] font-medium tracking-[0.08em] uppercase",
		variants: {
			variant: {
				base: "bg-corp-blue/10 text-corp-blue-deep",
				advanced: "bg-corp-yellow/15 text-[#7A6400]",
				doctor: "bg-corp-gold/15 text-[#6E5A00]",
				default: "border border-line bg-paper-deep text-muted",
			},
		},
		defaultVariants: {
			variant: "default",
		},
	})

	type Variants = VariantProps<typeof badgeVariants>

	let {
		variant = "default",
		class: className = "",
		children,
		...restProps
	}: { variant?: Variants["variant"]; class?: string; children: Snippet } & Record<
		string,
		unknown
	> = $props()
</script>

<span class={badgeVariants({ variant, className })} {...restProps}>
	{@render children?.()}
</span>
