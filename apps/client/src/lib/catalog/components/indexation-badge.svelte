<script lang="ts">
	import { kindDotClass, kindShort } from "$catalog/utils"

	interface Props {
		code: string | null | undefined
		class?: string
	}

	let { code, class: className = "" }: Props = $props()
</script>

<span
	class="inline-flex items-center gap-1.5 whitespace-nowrap text-[11px] tracking-[0.08em] text-muted uppercase {className}"
>
	<span class="size-1.5 shrink-0 rounded-full {kindDotClass(code)}"></span>
	{kindShort(code)}
</span>
