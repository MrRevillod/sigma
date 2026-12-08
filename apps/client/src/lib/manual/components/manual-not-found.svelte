<script lang="ts">
	import { FIRST_PAGE } from "$manual/sections"
</script>

<div class="mx-auto max-w-[68ch]">
	<h1 class="font-serif text-[26px] leading-tight text-ink sm:text-[30px]">
		Página no encontrada
	</h1>
	<p class="mt-2 text-sm text-muted">
		La página que buscas no existe o fue movida. Vuelve al inicio del manual.
	</p>
	<a
		href={FIRST_PAGE.href}
		class="mt-6 inline-flex items-center border-b border-corp-blue pb-0.5 text-sm font-medium text-corp-blue transition-colors hover:border-ink hover:text-ink"
	>
		Ir al inicio del manual
	</a>
</div>
