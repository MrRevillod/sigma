<script lang="ts">
	import type { LoginDTO } from "$auth/dtos"
	import type { ApiResponse } from "$shared/http/response"

	import { toast } from "svelte-sonner"
	import { useMutation } from "$shared/http/tanstack"
	import { Eye, EyeOff } from "@lucide/svelte"
	import { createForm, Field, Form } from "@formisch/svelte"

	import { authStore } from "$auth/store.svelte"
	import { authService } from "$auth/service"
	import { loginDTOSchema } from "$auth/dtos"

	import TextInput from "$shared/components/ui/form/text-input.svelte"
	import FormHeader from "$shared/components/ui/form/header.svelte"
	import FormFooter from "$shared/components/ui/form/footer.svelte"

	interface Props {
		onSuccess?: () => void
	}

	let { onSuccess }: Props = $props()

	const form = createForm({ schema: loginDTOSchema })

	let showPassword = $state(false)

	const loginMutation = useMutation(() => ({
		mutationFn: (payload: LoginDTO) => authService.login(payload),
		onSuccess: async (user) => {
			authStore.setSession(user)
			onSuccess?.()
		},
		onError: (error: ApiResponse) => {
			toast.error(error.message ?? "Error al iniciar sesión")
		},
	}))

	const loading = $derived(loginMutation.isPending)
</script>

<section class="w-full max-w-md border-y border-line bg-paper px-6 py-8">
	<Form of={form} onsubmit={(output) => loginMutation.mutate(output)}>
		<FormHeader
			of={form}
			heading="Iniciar sesión"
			description="Ingresa a la web de Administración de la Plataforma."
		/>

		<div class="grid gap-5">
			<Field of={form} path={["email"]}>
				{#snippet children(field)}
					<TextInput
						{...field.props}
						input={field.input}
						errors={field.errors}
						type="text"
						label="Correo electrónico"
						placeholder="jdoe@domain.com"
					/>
				{/snippet}
			</Field>

			<Field of={form} path={["password"]}>
				{#snippet children(field)}
					<TextInput
						{...field.props}
						input={field.input}
						errors={field.errors}
						type={showPassword ? "text" : "password"}
						label="Contraseña"
						placeholder="••••••••"
					>
						{#snippet rightIcon()}
							<button
								type="button"
								class="flex size-8 items-center justify-center text-muted transition-colors hover:text-ink"
								onclick={() => (showPassword = !showPassword)}
								aria-label={showPassword
									? "Ocultar contraseña"
									: "Mostrar contraseña"}
								aria-pressed={showPassword}
							>
								{#if showPassword}
									<EyeOff class="size-4" />
								{:else}
									<Eye class="size-4" />
								{/if}
							</button>
						{/snippet}
					</TextInput>
				{/snippet}
			</Field>
		</div>

		<FormFooter submitLabel="Ingresar" isPending={loading}>
			<p class="mr-auto text-sm text-muted">
				<a
					class="font-medium text-corp-blue underline decoration-corp-blue/30 underline-offset-3 hover:decoration-corp-blue/60"
					href="/forgot-password"
				>
					¿Olvidaste tu contraseña?
				</a>
			</p>
		</FormFooter>
	</Form>
</section>
