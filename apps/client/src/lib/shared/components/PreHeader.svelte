<script lang="ts">
	type InstitutionalLink = {
		href: string
		label: string
		live?: boolean
	}

	type SocialLink = {
		label: string
		href: string
		viewBox: string
		path: string
	}

	const links: InstitutionalLink[] = [
		{ href: "https://conecta.uct.cl", label: "CONECTA" },
		{ href: "https://www.uct.cl/actualidad/", label: "UCT AL DÍA" },
		{ href: "https://tec.uct.cl", label: "TEC-UCT" },
		{ href: "https://www.uct.cl/centro-de-ayuda/", label: "CENTRO DE AYUDA" },
		{ href: "https://directorio.uct.cl", label: "DIRECTORIO" },
		{ href: "https://webmail.uct.cl", label: "WEBMAIL" },
		{ href: "https://pagos.uct.cl/", label: "PORTAL DE PAGOS" },
		{ href: "https://tv.uct.cl", label: "TVUCT", live: true },
	]

	const social: SocialLink[] = [
		{
			label: "Facebook",
			href: "https://www.facebook.com/canaluctemuco",
			viewBox: "0 0 512 512",
			path: "M512 256C512 114.6 397.4 0 256 0S0 114.6 0 256C0 376 82.7 476.8 194.2 504.5V334.2H141.4V256h52.8V222.3c0-87.1 39.4-127.5 125-127.5c16.2 0 44.2 3.2 55.7 6.4V172c-6-.6-16.5-1-29.6-1c-42 0-58.2 15.9-58.2 57.2V256h83.6l-14.4 78.2H287V510.1C413.8 494.8 512 386.9 512 256h0z",
		},
		{
			label: "Twitter",
			href: "https://twitter.com/UC_Temuco",
			viewBox: "0 0 512 512",
			path: "M459.37 151.716c.325 4.548.325 9.097.325 13.645 0 138.72-105.583 298.558-298.558 298.558-59.452 0-114.68-17.219-161.137-47.106 8.447.974 16.568 1.299 25.34 1.299 49.055 0 94.213-16.568 130.274-44.832-46.132-.975-84.792-31.188-98.112-72.772 6.498.974 12.995 1.624 19.818 1.624 9.421 0 18.843-1.3 27.614-3.573-48.081-9.747-84.143-51.98-84.143-102.985v-1.299c13.969 7.797 30.214 12.67 47.431 13.319-28.264-18.843-46.781-51.005-46.781-87.391 0-19.492 5.197-37.36 14.294-52.954 51.655 63.675 129.3 105.258 216.365 109.807-1.624-7.797-2.599-15.918-2.599-24.04 0-57.828 46.782-104.934 104.934-104.934 30.213 0 57.502 12.67 76.67 33.137 23.715-4.548 46.456-13.32 66.599-25.34-7.798 24.366-24.366 44.833-46.132 57.827 21.117-2.273 41.584-8.122 60.426-16.243-14.292 20.791-32.161 39.308-52.628 54.253z",
		},
		{
			label: "Instagram",
			href: "https://www.instagram.com/uctemuco/",
			viewBox: "0 0 448 512",
			path: "M224.1 141c-63.6 0-114.9 51.3-114.9 114.9s51.3 114.9 114.9 114.9S339 319.5 339 255.9 287.7 141 224.1 141zm0 189.6c-41.1 0-74.7-33.5-74.7-74.7s33.5-74.7 74.7-74.7 74.7 33.5 74.7 74.7-33.6 74.7-74.7 74.7zm146.4-194.3c0 14.9-12 26.8-26.8 26.8-14.9 0-26.8-12-26.8-26.8s12-26.8 26.8-26.8 26.8 12 26.8 26.8zm76.1 27.2c-1.7-35.9-9.9-67.7-36.2-93.9-26.2-26.2-58-34.4-93.9-36.2-37-2.1-147.9-2.1-184.9 0-35.8 1.7-67.6 9.9-93.9 36.1s-34.4 58-36.2 93.9c-2.1 37-2.1 147.9 0 184.9 1.7 35.9 9.9 67.7 36.2 93.9s58 34.4 93.9 36.2c37 2.1 147.9 2.1 184.9 0 35.9-1.7 67.7-9.9 93.9-36.2 26.2-26.2 34.4-58 36.2-93.9 2.1-37 2.1-147.8 0-184.8zM398.8 388c-7.8 19.6-22.9 34.7-42.6 42.6-29.5 11.7-99.5 9-132.1 9s-102.7 2.6-132.1-9c-19.6-7.8-34.7-22.9-42.6-42.6-11.7-29.5-9-99.5-9-132.1s-2.6-102.7 9-132.1c7.8-19.6 22.9-34.7 42.6-42.6 29.5-11.7 99.5-9 132.1-9s102.7-2.6 132.1 9c19.6 7.8 34.7 22.9 42.6 42.6 11.7 29.5 9 99.5 9 132.1s2.7 102.7-9 132.1z",
		},
		{
			label: "LinkedIn",
			href: "https://www.linkedin.com/school/uctemuco",
			viewBox: "0 0 448 512",
			path: "M416 32H31.9C14.3 32 0 46.5 0 64.3v383.4C0 465.5 14.3 480 31.9 480H416c17.6 0 32-14.5 32-32.3V64.3c0-17.8-14.4-32.3-32-32.3zM135.4 416H69V202.2h66.5V416zm-33.2-243c-21.3 0-38.5-17.3-38.5-38.5S80.9 96 102.2 96c21.2 0 38.5 17.3 38.5 38.5 0 21.3-17.2 38.5-38.5 38.5zm282.1 243h-66.4V312c0-24.8-.5-56.7-34.5-56.7-34.6 0-39.9 27-39.9 54.9V416h-66.4V202.2h63.7v29.2h.9c8.9-16.8 30.6-34.5 62.9-34.5 67.2 0 79.7 44.3 79.7 101.9V416z",
		},
		{
			label: "YouTube",
			href: "https://www.youtube.com/user/canaluctemuco",
			viewBox: "0 0 576 512",
			path: "M549.655 124.083c-6.281-23.65-24.787-42.276-48.284-48.597C458.781 64 288 64 288 64S117.22 64 74.629 75.486c-23.497 6.322-42.003 24.947-48.284 48.597-11.412 42.867-11.412 132.305-11.412 132.305s0 89.438 11.412 132.305c6.281 23.65 24.787 41.5 48.284 47.821C117.22 448 288 448 288 448s170.78 0 213.371-11.486c23.497-6.321 42.003-24.171 48.284-47.821 11.412-42.867 11.412-132.305 11.412-132.305s0-89.438-11.412-132.305zm-317.51 213.508V175.185l142.739 81.205-142.739 81.201z",
		},
		{
			label: "Flickr",
			href: "https://www.flickr.com/photos/uc_temuco",
			viewBox: "0 0 448 512",
			path: "M400 32H48C21.5 32 0 53.5 0 80v352c0 26.5 21.5 48 48 48h352c26.5 0 48-21.5 48-48V80c0-26.5-21.5-48-48-48zM144.5 319c-35.1 0-63.5-28.4-63.5-63.5s28.4-63.5 63.5-63.5 63.5 28.4 63.5 63.5-28.4 63.5-63.5 63.5zm159 0c-35.1 0-63.5-28.4-63.5-63.5s28.4-63.5 63.5-63.5 63.5 28.4 63.5 63.5-28.4 63.5-63.5 63.5z",
		},
	]
</script>

<div class="shrink-0 bg-corp-blue text-white">
	<div class="mx-auto flex h-[38px] max-w-6xl items-center px-4 sm:px-6">
		<nav
			aria-label="Enlaces institucionales UCT"
			class="min-w-0 flex-1 overflow-x-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
		>
			<ul class="flex w-max min-w-full items-center whitespace-nowrap">
				{#each links as link, index (link.href)}
					<li class="flex items-center">
						{#if index > 0}
							<span aria-hidden="true" class="h-3.5 w-px shrink-0 bg-white/50"></span>
						{/if}
						<a
							href={link.href}
							target="_blank"
							rel="noreferrer"
							class="inline-flex h-[38px] items-center gap-1.5 px-2.5 text-[12px] transition hover:bg-white/10 focus-visible:outline-white sm:px-3 lg:px-2.5 xl:px-3.5 xl:text-[13px]"
						>
							{#if link.live}
								<img
									src="/vivo.gif"
									alt=""
									width="15"
									height="11"
									class="h-[11px] w-[15px]"
								/>
							{/if}
							{link.label}
						</a>
					</li>
				{/each}

				<li class="ml-auto flex items-center gap-0.5 pl-2 sm:pl-3">
					{#each social as item (item.label)}
						<a
							href={item.href}
							target="_blank"
							rel="noreferrer"
							aria-label={item.label}
							title={item.label}
							class="inline-flex size-7 items-center justify-center text-white/85 transition hover:text-white focus-visible:outline-white"
						>
							<svg
								viewBox={item.viewBox}
								class="size-4 fill-current"
								aria-hidden="true"
							>
								<path d={item.path} />
							</svg>
						</a>
					{/each}
				</li>
			</ul>
		</nav>
	</div>
</div>
