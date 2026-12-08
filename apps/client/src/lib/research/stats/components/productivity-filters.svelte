<script lang="ts">
	import Label from "$shared/components/ui/label.svelte"
	import Select from "$shared/components/ui/select.svelte"

	import type { ProductivityJceScope } from "../dtos"
	import {
		degreeItems,
		indexationItems,
		jceScopeItems,
		monthItems,
		precisionItems,
	} from "../productivity-labels"

	let {
		degree = $bindable("all"),
		jceScope = $bindable<ProductivityJceScope>("doctor"),
		month = $bindable("1"),
		indexation = $bindable("all"),
		precision = $bindable("3"),
	} = $props()
</script>

<div class="grid w-full grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-5">
	<div
		class="space-y-1.5"
		title="Incluye las publicaciones de todos los autores, o solo las de quienes tienen grado de doctor o magíster"
	>
		<Label class="block">Publicaciones por grado</Label>
		<Select
			id="productivity-degree"
			items={degreeItems}
			bind:value={degree}
			placeholder="Seleccionar…"
			class="w-full"
		/>
	</div>
	<div
		class="space-y-1.5"
		title="Define quiénes aportan JCE al indicador: solo doctores, o todos los académicos del alcance"
	>
		<Label class="block">Académicos para la JCE</Label>
		<Select
			id="productivity-jce-scope"
			items={jceScopeItems}
			bind:value={jceScope}
			placeholder="Seleccionar…"
			class="w-full"
		/>
	</div>
	<div
		class="space-y-1.5"
		title="Define cómo se agrupan las publicaciones en años académicos: las publicadas antes de este mes se cuentan en el año anterior"
	>
		<Label class="block">Mes de corte del año</Label>
		<Select
			id="productivity-month"
			items={monthItems}
			bind:value={month}
			placeholder="Seleccionar…"
			class="w-full"
		/>
	</div>
	<div
		class="space-y-1.5"
		title="Muestra solo las publicaciones indexadas en WoS, en Scopus, o ambas"
	>
		<Label class="block">Indexación (WoS / Scopus)</Label>
		<Select
			id="productivity-indexation"
			items={indexationItems}
			bind:value={indexation}
			placeholder="Seleccionar…"
			class="w-full"
		/>
	</div>
	<div
		class="space-y-1.5"
		title="Cantidad de decimales mostrada en los valores del gráfico, sin redondear"
	>
		<Label class="block">Decimales en el eje Y</Label>
		<Select
			id="productivity-precision"
			items={precisionItems}
			bind:value={precision}
			placeholder="Seleccionar…"
			class="w-full"
		/>
	</div>
</div>
