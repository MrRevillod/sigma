import type { AuthorshipDTO } from "$works/dtos"
import type { Work } from "$works/entity"

const MESES = [
	"enero",
	"febrero",
	"marzo",
	"abril",
	"mayo",
	"junio",
	"julio",
	"agosto",
	"septiembre",
	"octubre",
	"noviembre",
	"diciembre",
]

export function stripHtml(value: string): string {
	return value
		.replace(/<[^>]*>/g, "")
		.replace(/\s+/g, " ")
		.trim()
}

export function displayName(name: string): string {
	if (name === name.toUpperCase()) {
		return name
			.toLowerCase()
			.replace(
				/(^|[\s-])(\p{L})/gu,
				(_, prefix: string, char: string) => `${prefix}${char.toUpperCase()}`,
			)
	}
	return name
}

export function authorNames(authors?: AuthorshipDTO[] | null): string[] {
	return (authors ?? []).map((author) => displayName(author.name)).filter(Boolean)
}

export function authorLine(authors: AuthorshipDTO[] | undefined | null, max = 4): string {
	const names = authorNames(authors)
	if (names.length === 0) return ""
	if (names.length <= max) return names.join(", ")
	return `${names.slice(0, max).join(", ")} y ${names.length - max} más`
}

export function kindShort(code: string | null | undefined): string {
	if (code === "wos") return "WoS"
	if (code === "scopus") return "Scopus"
	return "Sin indexar"
}

export function kindLabel(code: string | null | undefined): string {
	if (code === "wos") return "Web of Science"
	if (code === "scopus") return "Scopus"
	return "Sin indexar"
}

export function kindDotClass(code: string | null | undefined): string {
	if (code === "wos") return "bg-corp-blue"
	if (code === "scopus") return "bg-gold-ink"
	return "bg-corp-gray/50"
}

export function doiLabel(doi: string | null | undefined): string {
	if (!doi) return ""
	return doi.replace(/^https?:\/\/(dx\.)?doi\.org\//, "doi: ")
}

export function truncate(value: string | null | undefined, max: number): string {
	if (!value) return ""
	const text = stripHtml(value)
	if (text.length <= max) return text
	return `${text.slice(0, max).replace(/\s+\S*$/, "")}…`
}

export function formatLongDate(iso: string | null | undefined): string {
	if (!iso) return ""
	const [year, month, day] = iso.split("-").map(Number)
	if (!year || !month || !day) return ""
	return `${day} de ${MESES[month - 1]} de ${year}`
}

const LANG_LABELS: Record<string, string> = {
	en: "Inglés",
	es: "Español",
	pt: "Portugués",
	fr: "Francés",
	de: "Alemán",
	it: "Italiano",
}

export function langLabel(code: string | null | undefined): string {
	if (!code) return "—"
	return LANG_LABELS[code.toLowerCase()] ?? code.toUpperCase()
}

export function citationOf(input: {
	authors: string[]
	year: number | null | undefined
	title: string
	source: string | null | undefined
	doi: string | null | undefined
}): string {
	const parts: string[] = []
	if (input.authors.length > 0) parts.push(`${input.authors.join("; ")}.`)
	parts.push(`(${input.year ?? "s. f."}).`)
	parts.push(`${stripHtml(input.title)}.`)
	if (input.source) parts.push(`${input.source}.`)
	if (input.doi) parts.push(input.doi)
	return parts.join(" ")
}

export function countByResearchLine(works: Work[]) {
	const map = new Map<string, { id: string; name: string; count: number }>()
	for (const work of works) {
		if (!work.researchLineId || !work.researchLineName) continue
		const entry = map.get(work.researchLineId) ?? {
			id: work.researchLineId,
			name: work.researchLineName,
			count: 0,
		}
		entry.count += 1
		map.set(work.researchLineId, entry)
	}
	return [...map.values()].sort((a, b) => b.count - a.count)
}

export function availableYears(works: Work[]): number[] {
	const years = new Set<number>()
	for (const work of works) {
		if (work.publicationYear) years.add(work.publicationYear)
	}
	return [...years].sort((a, b) => b - a)
}
