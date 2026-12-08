<script lang="ts">
	import { Button as ButtonPrimitive } from "bits-ui"
	import type { Snippet } from "svelte"
	import { tv, type VariantProps } from "tailwind-variants"

	const buttonVariants = tv({
		base: "inline-flex items-center justify-center gap-1.5 rounded-sm text-sm font-medium outline-none transition-colors focus-visible:ring-2 focus-visible:ring-corp-blue/30 disabled:pointer-events-none disabled:opacity-50",
		variants: {
			variant: {
				primary: "bg-corp-blue text-white hover:bg-[#00679e]",
				secondary:
					"border border-line bg-paper text-ink hover:border-corp-gray/40 hover:bg-paper-deep",
				ghost: "text-muted hover:bg-paper-deep hover:text-ink",
				inverse: "border border-white/40 bg-transparent text-white hover:bg-white/10",
				danger: "bg-red-600 text-white hover:bg-red-700",
			},
			size: {
				default: "h-9 px-4 py-2",
				sm: "h-8 px-3 text-xs",
				lg: "h-11 px-6 text-sm",
				icon: "size-9",
			},
		},
		defaultVariants: {
			variant: "primary",
			size: "default",
		},
	})

	type Variants = VariantProps<typeof buttonVariants>

	let {
		ref = $bindable(null),
		variant = "primary",
		size = "default",
		class: className = "",
		children,
		...restProps
	}: ButtonPrimitive.RootProps & Variants & { class?: string; children: Snippet } = $props()
</script>

<ButtonPrimitive.Root bind:ref class={buttonVariants({ variant, size, className })} {...restProps}>
	{@render children?.()}
</ButtonPrimitive.Root>
