<script lang="ts">
	import type { WorksStatsResponse } from "$stats/dtos"

	import { ArrowRight, Building2, ChartBar, Gauge, Info, Layers, Trophy } from "@lucide/svelte"

	import { buildProductivityDescription } from "../productivity-labels"
	import { withScopeColors } from "./scope-colors"
	import BarsList from "./bars-list.svelte"
	import IndexationToggle from "./indexation-toggle.svelte"
	import MultiTrend from "./multi-trend.svelte"
	import ProductivityHelpDialog from "./productivity-help-dialog.svelte"
	import ProductivityPanel from "./productivity-panel.svelte"
	import StatsSection from "./stats-section.svelte"
	import TopLimitSelect from "./top-limit-select.svelte"
	import TopPublishersTable from "./top-publishers-table.svelte"
	import TrendLine from "./trend-line.svelte"

	import type { ProductivityDegree, ProductivityJceScope } from "../dtos"
	import type { ProductivitySectionProps } from "../productivity-labels"

	interface Props {
		data: WorksStatsResponse
		productivity: ProductivitySectionProps
		limit?: string
	}

	let { data, productivity, limit = $bindable("10") }: Props = $props()

	let openSection = $state<"faculty" | "ranking" | "departments" | "lines" | "productivity">(
		"faculty",
	)
	let deptKind = $state<"wos" | "scopus">("wos")
	let lineKind = $state<"wos" | "scopus">("wos")
	function initialDegree() {
		return productivity.degree
	}

	let selectedDegree = $state<ProductivityDegree>(initialDegree())

	function initialJceScope() {
		return productivity.jceScope ?? "doctor"
	}

	let selectedJceScope = $state<ProductivityJceScope>(initialJceScope())

	const productivityDescription = $derived(
		buildProductivityDescription(selectedDegree, selectedJceScope, productivity.denominator),
	)

	let showProductivityInfo = $state(false)

	const departments = $derived(withScopeColors(data.byDepartment))
	const lines = $derived(withScopeColors(data.byResearchLine))

	function deptHref(id: string) {
		return `/stats/department/${id}`
	}

	function lineHref(id: string) {
		return `/stats/research-line/${id}`
	}
</script>

{#snippet facultyAction()}
	<a
		href="/stats/faculty"
		class="inline-flex items-center gap-1 text-[12px] text-muted underline decoration-line underline-offset-4 transition hover:text-ink hover:decoration-ink"
	>
		Ver detalle completo <ArrowRight class="size-3" />
	</a>
{/snippet}

{#snippet deptToggleAction()}
	<IndexationToggle bind:kind={deptKind} />
{/snippet}

{#snippet lineToggleAction()}
	<IndexationToggle bind:kind={lineKind} />
{/snippet}

{#snippet rankingAction()}
	<TopLimitSelect bind:value={limit} />
{/snippet}

{#snippet productivityInfoAction()}
	<button
		type="button"
		class="flex size-9 shrink-0 items-center justify-center rounded-sm text-muted transition-colors hover:bg-paper-deep hover:text-ink"
		title="Cómo se calcula este indicador"
		aria-label="Cómo se calcula este indicador"
		onclick={() => (showProductivityInfo = true)}
	>
		<Info class="size-5" />
	</button>
{/snippet}

<div>
	<StatsSection
		title="Métricas y Estadísticas de la Facultad"
		icon={ChartBar}
		open={openSection === "faculty"}
		ontoggle={() => (openSection = "faculty")}
		first
		action={facultyAction}
		description="Publicaciones de la Facultad de Ingeniería indexadas en WoS y Scopus, por año."
	>
		<TrendLine journalKind={data.byJournalKind} />
	</StatsSection>

	<StatsSection
		title="Top publicadores de la facultad"
		icon={Trophy}
		open={openSection === "ranking"}
		ontoggle={() => (openSection = "ranking")}
		action={rankingAction}
		description="Top {limit} publicadores del periodo, ordenados por total de publicaciones."
	>
		<TopPublishersTable publishers={data.topPublishers} />
	</StatsSection>

	<StatsSection
		title="Departamentos"
		icon={Building2}
		open={openSection === "departments"}
		ontoggle={() => (openSection = "departments")}
		action={deptToggleAction}
		description="Total de publicaciones por departamento en el rango seleccionado. Usa el selector para comparar la tendencia entre WoS y Scopus."
	>
		<div class="grid grid-cols-1 items-center gap-8 lg:grid-cols-[320px_1fr]">
			<BarsList data={departments} hrefFor={deptHref} />
			<MultiTrend items={departments} bind:kind={deptKind} />
		</div>
	</StatsSection>

	<StatsSection
		title="Líneas de investigación"
		icon={Layers}
		open={openSection === "lines"}
		ontoggle={() => (openSection = "lines")}
		action={lineToggleAction}
		description="Total de publicaciones por línea de investigación en el rango seleccionado. Usa el selector para comparar la tendencia entre WoS y Scopus."
	>
		<div class="grid grid-cols-1 items-center gap-8 lg:grid-cols-[320px_1fr]">
			<BarsList data={lines} hrefFor={lineHref} />
			<MultiTrend items={lines} bind:kind={lineKind} />
		</div>
	</StatsSection>

	<StatsSection
		title="Productividad por jornada completa"
		icon={Gauge}
		open={openSection === "productivity"}
		ontoggle={() => (openSection = "productivity")}
		barAction={productivityInfoAction}
		description={productivityDescription}
	>
		<ProductivityPanel
			bind:degree={selectedDegree}
			bind:jceScope={selectedJceScope}
			scope={productivity.scope}
			departmentId={productivity.departmentId}
			researchLineId={productivity.researchLineId}
			yearFrom={productivity.yearFrom}
			yearTo={productivity.yearTo}
		/>
	</StatsSection>
</div>

<ProductivityHelpDialog bind:open={showProductivityInfo} />
