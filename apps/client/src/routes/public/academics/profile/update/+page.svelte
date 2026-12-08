<script lang="ts">
	import type { SelfUpdateDTO } from "$academics/dtos"

	import { page } from "$app/state"
	import { goto } from "$app/navigation"
	import { toast } from "svelte-sonner"
	import { Form, Field } from "@formisch/svelte"
	import { createForm, reset } from "@formisch/svelte"
	import { useMutation, useQuery } from "$shared/http/tanstack"
	import { Loader, CircleAlert, CircleCheck, RefreshCw, Send } from "@lucide/svelte"
	import { fade } from "svelte/transition"

	import { SexValue } from "$shared/value-objects/sex.value"
	import { countryItems } from "$shared/countries"
	import { academicService } from "$academics/service"
	import { selfUpdateAcademicDTOSchema } from "$academics/dtos"
	import WorkDetailEditor from "$works/components/work-detail-editor.svelte"
	import PublicationsColumn from "$works/components/publications-column.svelte"

	import Button from "$shared/components/ui/button.svelte"
	import Select from "$shared/components/ui/form/select.svelte"
	import TextInput from "$shared/components/ui/form/text-input.svelte"
	import DatePicker from "$shared/components/ui/form/date-picker.svelte"

	const token = $derived(page.url.searchParams.get("token") ?? "")

	const form = createForm({ schema: selfUpdateAcademicDTOSchema })

	const tokenQuery = useQuery(() => ({
		queryKey: ["update", "academic", token],
		queryFn: () => academicService.validateOneTimeToken(token),
		enabled: Boolean(token),
	}))

	$effect(() => {
		const d = tokenQuery.data
		if (!d) return

		reset(form, {
			initialInput: {
				names: d.names,
				paternalSurname: d.paternalSurname,
				maternalSurname: d.maternalSurname,
				orcid: d.orcid ?? null,
				sex: d.sex,
				birthDate: d.birthDate ?? "",
				city: d.city,
				nationalityCode: d.nationality ?? "CL",
			},
		})
	})

	const countryOptions = $derived(countryItems)
	const sexOptions = $derived(
		Object.entries(SexValue.LABELS).map(([value, label]) => ({ label, value })),
	)

	let selectedWorkId = $state<string | null>(null)

	const updateMutation = useMutation(() => ({
		mutationFn: (data: SelfUpdateDTO) => academicService.updateByToken(token, data),
		onError: (error) => toast.error(error.message ?? "Error al actualizar el perfil"),
	}))

	const syncMutation = useMutation(() => ({
		mutationFn: () => academicService.syncWorksByToken(token),
		onSuccess: (result) => {
			if (result.errors.length === 0) {
				toast.success(
					`Sincronización completa: ${result.worksCreated} creadas de ${result.orcidWorks} works ORCID`,
				)
			} else {
				toast.warning(
					`Sincronización parcial: ${result.worksCreated} creadas, ${result.errors.length} errores`,
				)
			}
		},
		onError: () => toast.error("Error al sincronizar publicaciones"),
	}))
</script>

<div class="mx-auto max-w-6xl px-6 py-8">
	{#if !token}
		<div class="flex flex-1 flex-col items-center justify-center text-center">
			<CircleAlert class="size-10 text-red-500" />
			<h1 class="mt-4 font-serif text-[26px] leading-tight text-ink">
				Enlace inválido o expirado
			</h1>
			<p class="mt-2 text-sm text-muted">Enlace inválido: no se encontró el token.</p>
		</div>
	{:else if tokenQuery.isPending}
		<div class="flex flex-1 items-center justify-center">
			<Loader class="size-6 animate-spin text-muted" />
		</div>
	{:else if tokenQuery.isError}
		<div class="flex flex-1 flex-col items-center justify-center text-center">
			<CircleAlert class="size-10 text-red-500" />
			<h1 class="mt-4 font-serif text-[26px] leading-tight text-ink">
				Enlace inválido o expirado
			</h1>
			<p class="mt-2 text-sm text-muted">
				El enlace de actualización ha expirado o es inválido. Solicita un nuevo enlace desde
				tu perfil académico.
			</p>
		</div>
	{:else if updateMutation.isSuccess}
		<div class="flex flex-1 flex-col items-center justify-center text-center">
			<CircleCheck class="size-10 text-green-600" />
			<h1 class="mt-4 font-serif text-[26px] leading-tight text-ink">Perfil actualizado</h1>
			<p class="mt-2 text-sm text-muted">Tus datos se han actualizado correctamente.</p>
			<Button
				variant="primary"
				class="mt-6"
				onclick={() => goto(`/public/academics/${tokenQuery.data?.id ?? ""}`)}
			>
				Ver mi perfil
			</Button>
		</div>
	{:else}
		{@const acad = tokenQuery.data!}

		{#if selectedWorkId}
			{#key selectedWorkId}
				<div transition:fade={{ duration: 150 }}>
					<WorkDetailEditor
						workId={selectedWorkId}
						{token}
						onBack={() => (selectedWorkId = null)}
					/>
				</div>
			{/key}
		{:else}
			<div
				class="mb-4 flex flex-wrap items-center justify-between gap-3 border-b border-line pb-4"
			>
				<div class="min-w-0">
					<h1 class="font-serif text-[26px] leading-tight text-ink sm:text-[30px]">
						Edición de perfil
					</h1>
					<p class="mt-1 truncate text-sm text-muted">
						{acad.names}
						{acad.paternalSurname}
						{acad.maternalSurname} · {acad.email}
					</p>
				</div>
				<Button
					variant="secondary"
					size="sm"
					disabled={syncMutation.isPending}
					onclick={() => syncMutation.mutate()}
				>
					{#if syncMutation.isPending}
						<Loader class="size-3.5 animate-spin" />
						Sincronizando...
					{:else}
						<RefreshCw class="size-3.5" />
						Sincronizar publicaciones
					{/if}
				</Button>
			</div>

			<p class="mb-4 text-xs text-muted">
				Tus cambios en publicaciones se guardan al instante. Guarda el perfil al final para
				no perder el enlace de edición.
			</p>

			<div class="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_360px]">
				<div class="min-w-0 border-y border-line py-6">
					<Form
						of={form}
						onsubmit={(output) => updateMutation.mutate(output as SelfUpdateDTO)}
					>
						<div class="grid grid-cols-2 gap-x-6 gap-y-5">
							<Field of={form} path={["names"]}>
								{#snippet children(field)}
									<TextInput
										{...field.props}
										input={field.input}
										errors={field.errors}
										type="text"
										label="Nombres"
									/>
								{/snippet}
							</Field>

							<Field of={form} path={["paternalSurname"]}>
								{#snippet children(field)}
									<TextInput
										{...field.props}
										input={field.input}
										errors={field.errors}
										type="text"
										label="Apellido paterno"
									/>
								{/snippet}
							</Field>

							<Field of={form} path={["maternalSurname"]}>
								{#snippet children(field)}
									<TextInput
										{...field.props}
										input={field.input}
										errors={field.errors}
										type="text"
										label="Apellido materno"
									/>
								{/snippet}
							</Field>

							<div>
								<p
									class="mb-1.5 text-[11px] font-medium tracking-[0.14em] uppercase text-muted"
								>
									Correo electrónico
								</p>
								<p
									class="h-9 rounded-sm border border-line bg-paper-deep px-3 text-sm leading-9 text-muted"
								>
									{acad.email}
								</p>
							</div>

							<Field of={form} path={["orcid"]}>
								{#snippet children(field)}
									<TextInput
										{...field.props}
										input={field.input ?? ""}
										errors={field.errors}
										type="text"
										label="ORCID"
										placeholder="https://orcid.org/0000-0000-0000-0000"
									/>
								{/snippet}
							</Field>

							<Field of={form} path={["sex"]}>
								{#snippet children(field)}
									<Select
										{...field.props}
										input={field.input}
										errors={field.errors}
										label="Sexo"
										options={sexOptions}
									/>
								{/snippet}
							</Field>

							<Field of={form} path={["birthDate"]}>
								{#snippet children(field)}
									<DatePicker
										{...field.props}
										input={field.input}
										errors={field.errors}
										label="Fecha de nacimiento"
									/>
								{/snippet}
							</Field>

							<Field of={form} path={["nationalityCode"]}>
								{#snippet children(field)}
									<Select
										{...field.props}
										input={field.input}
										errors={field.errors}
										label="Nacionalidad"
										options={countryOptions}
									/>
								{/snippet}
							</Field>

							<div class="col-span-2">
								<Field of={form} path={["city"]}>
									{#snippet children(field)}
										<TextInput
											{...field.props}
											input={field.input}
											errors={field.errors}
											type="text"
											label="Ciudad"
										/>
									{/snippet}
								</Field>
							</div>
						</div>

						<div class="mt-8 flex justify-end gap-3 border-t border-line pt-5">
							<Button
								variant="secondary"
								onclick={() => goto(`/public/academics/${acad.id}`)}
							>
								Cancelar
							</Button>
							<Button
								variant="primary"
								type="submit"
								disabled={updateMutation.isPending}
							>
								{#if updateMutation.isPending}
									<Loader class="size-4 animate-spin" />
									Guardando...
								{:else}
									<Send class="size-4" />
									Guardar cambios
								{/if}
							</Button>
						</div>
					</Form>
				</div>

				<PublicationsColumn
					academicId={acad.id}
					{selectedWorkId}
					onSelect={(id) => (selectedWorkId = id)}
				/>
			</div>
		{/if}
	{/if}
</div>
