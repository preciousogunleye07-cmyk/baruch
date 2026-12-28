import { invoke } from "@tauri-apps/api/core"
import { searchContextWithFuse } from "@/lib/context-search"
import { getAutocompleteSuggestion, parseTypedReference } from "@/lib/quick-search"
import { fetchChapter } from "@/hooks/use-bible"
import { useBibleStore } from "@/stores/bible-store"
import type { SemanticSearchResult, Verse } from "@/types"

const LIMIT = 12

/**
 * Find verses from whatever the operator types in a hurry: "john 3 16",
 * "jn 3", or a few remembered words such as "god so loved".
 */
export async function findVerses(query: string): Promise<Verse[]> {
  const text = query.trim()
  if (text.length < 2) return []
  const { books, activeTranslationId } = useBibleStore.getState()

  const reference = parseTypedReference(text, books)
  if (reference) {
    const chapter = await fetchChapter(reference.book.book_number, reference.chapter)
    const from = chapter.filter((v) => v.verse >= reference.verse)
    if (from.length > 0) return from.slice(0, LIMIT)
  }

  if (/\d\s*$/.test(text)) {
    const guess = getAutocompleteSuggestion(text, books)
    if (guess.matchedBook && guess.chapter) {
      const chapter = await fetchChapter(guess.matchedBook.book_number, guess.chapter)
      if (chapter.length > 0) return chapter.slice(0, LIMIT)
    }
  }

  if (text.length < 3) return []
  const hits = await invoke<SemanticSearchResult[]>("semantic_search", {
    query: text,
    limit: LIMIT,
  }).catch(() => [])
  const results =
    hits && hits.length > 0
      ? hits
      : await searchContextWithFuse(text, activeTranslationId, LIMIT).catch(() => [])
  return results.map((r) => ({
    id: 0,
    translation_id: activeTranslationId,
    book_number: r.book_number,
    book_name: r.book_name,
    book_abbreviation: "",
    chapter: r.chapter,
    verse: r.verse,
    text: r.verse_text,
  }))
}
