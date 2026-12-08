<script lang="ts">
	import type { Academic } from "$academics/entity"

	import { ExternalLink, Pencil, Send, UserMinus } from "@lucide/svelte"
	import { FullName } from "$shared/value-objects/full-name.value"

	import Button from "$shared/components/ui/button.svelte"

	interface TabItem {
		key: string
		label: string
	}

	interface Props {
		academic: Academic
		tabs: readonly TabItem[]
		activeTab: string
		onTabChange: (key: string) => void
		onEdit?: () => void
		onRequestEdit?: () => void
		onSendCodes?: () => void
		onUnlink?: () => void
	}

	let {
		academic,
		tabs,
		activeTab,
		onTabChange,
		onEdit,
		onRequestEdit,
		onSendCodes,
		onUnlink,
	}: Props = $props()

	const nameObj = $derived(
		FullName.of(academic.names, academic.paternalSurname, academic.maternalSurname),
	)

	const initials = $derived(nameObj.initials())
	const fullName = $derived(nameObj.format())
</script>

<section class="academic-header bg-corp-blue text-white">
	<div class="px-6 pt-6 pb-5">
		<div class="grid gap-6 lg:grid-cols-[auto_minmax(0,1fr)_auto] lg:items-start">
			<div
				class="flex size-20 shrink-0 items-center justify-center rounded-full border border-white/30 bg-white/10 font-serif text-2xl tracking-widest text-white"
			>
				{initials}
			</div>

			<div class="min-w-0">
				<div class="flex flex-wrap items-center gap-3">
					<h1 class="font-serif text-[26px] leading-tight text-white sm:text-[30px]">
						{fullName}
					</h1>
					{#if academic.isUnlinked}
						<span
							class="inline-flex items-center gap-1 rounded-sm bg-white px-2.5 py-1 text-[11px] font-medium tracking-wide text-corp-blue uppercase"
						>
							Desvinculado{#if academic.leftAt}· {academic.leftAt.toDisplayDate()}{/if}
						</span>
					{/if}
				</div>

				<p class="mt-1 text-sm text-[#F0F8FC]">{academic.email}</p>

				{#if academic.orcid}
					<a
						href={academic.orcid}
						target="_blank"
						rel="noopener"
						class="mt-2 inline-flex min-h-6 max-w-full items-center gap-1 text-[12px] text-white underline decoration-white/30 underline-offset-4 transition hover:decoration-white"
					>
						<span class="truncate">{academic.orcid}</span>
						<ExternalLink class="size-3.5 shrink-0" />
					</a>
				{/if}

				<dl class="mt-5 grid grid-cols-2 gap-x-6 gap-y-3 sm:grid-cols-4">
					<div>
						<dt
							class="text-[12px] font-medium tracking-[0.14em] text-[#F0F8FC] uppercase"
						>
							País de nacionalidad
						</dt>
						<dd class="mt-1 text-sm text-white">{academic.nationality.toDisplay()}</dd>
					</div>
					<div>
						<dt
							class="text-[12px] font-medium tracking-[0.14em] text-[#F0F8FC] uppercase"
						>
							Ciudad de residencia
						</dt>
						<dd class="mt-1 text-sm text-white">{academic.city}</dd>
					</div>
					<div>
						<dt
							class="text-[12px] font-medium tracking-[0.14em] text-[#F0F8FC] uppercase"
						>
							Fecha de nacimiento
						</dt>
						<dd class="mt-1 text-sm text-white">
							{academic.birthDate.toDisplayDate()}
						</dd>
					</div>
					<div>
						<dt
							class="text-[12px] font-medium tracking-[0.14em] text-[#F0F8FC] uppercase"
						>
							Sexo
						</dt>
						<dd class="mt-1 text-sm text-white">{academic.sex.toDisplay()}</dd>
					</div>
				</dl>
			</div>

			<div class="flex flex-wrap gap-2 lg:flex-col lg:items-stretch">
				{#if onEdit}
					<Button variant="inverse" size="sm" type="button" onclick={onEdit}>
						<Pencil class="size-4" />
						Editar
					</Button>
				{/if}
				{#if onRequestEdit}
					<Button variant="inverse" size="sm" type="button" onclick={onRequestEdit}>
						Solicitar edición de perfil
					</Button>
				{/if}
				{#if onSendCodes}
					<Button variant="inverse" size="sm" type="button" onclick={onSendCodes}>
						<Send class="size-4" />
						Enviar códigos
					</Button>
				{/if}
				{#if onUnlink}
					<Button variant="inverse" size="sm" type="button" onclick={onUnlink}>
						<UserMinus class="size-4" />
						Desvincular
					</Button>
				{/if}
			</div>
		</div>
	</div>

	<div class="border-t border-white/20 px-6">
		<div role="tablist" aria-label="Secciones del perfil" class="flex gap-6 overflow-x-auto">
			{#each tabs as tab (tab.key)}
				<button
					type="button"
					role="tab"
					id={`tab-${tab.key}`}
					aria-selected={activeTab === tab.key}
					aria-controls="academic-panel"
					class="shrink-0 border-b-2 py-3 text-[13px] transition-colors focus-visible:outline-white {activeTab ===
					tab.key
						? 'border-white font-medium text-white'
						: 'border-transparent text-[#F0F8FC] hover:text-white'}"
					onclick={() => onTabChange(tab.key)}
				>
					{tab.label}
				</button>
			{/each}
		</div>
	</div>
</section>

<style>
	.academic-header :focus-visible {
		outline-color: #ffffff;
	}
</style>
