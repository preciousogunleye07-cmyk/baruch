import { normalizeInput } from "@/lib/quick-search"
import type { Book } from "@/types"

/** A book typed in part ("ma", "jn 3"), with the chapter and verse to step through. */
export interface Stepping {
  book: Book
  chapter: number
  verse: number
  /** Every book the letters could mean, so Tab can try the next one. */
  others: Book[]
}

/**
 * Read "ma", "matt 5" or "1 jn 2:3" as a book, chapter and verse. Several
 * books can start the same way; the New Testament ones come first, so "ma"
 * is Matthew and "jo" is John.
 */
export function readStepping(query: string, books: Book[], pick = 0): Stepping | null {
  const normalized = normalizeInput(query.trim())
  const m = normalized.match(/^([IVX]+\s+[a-zA-Z.]*|[a-zA-Z][a-zA-Z.\s]*?)\s*(?:(\d{1,3})(?:\s*[:.\s]\s*(\d{1,3}))?)?$/)
  if (!m) return null
  const typed = m[1].trim().replace(/\.$/, "").toLowerCase()
  if (typed.length < 2) return null
  const others = books
    .filter((b) => b.name.toLowerCase().startsWith(typed) || b.abbreviation.toLowerCase().startsWith(typed))
    .sort((a, b) => (a.testament === b.testament ? a.book_number - b.book_number : a.testament === "NT" ? -1 : 1))
  if (others.length === 0) return null
  return {
    book: others[pick % others.length],
    chapter: Math.max(1, Number(m[2] ?? 1)),
    verse: Math.max(1, Number(m[3] ?? 1)),
    others,
  }
}

export const referenceText = (s: { book: Book; chapter: number; verse: number }) =>
  `${s.book.name} ${s.chapter}:${s.verse}`
