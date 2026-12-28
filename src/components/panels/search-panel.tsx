import { useCallback, useEffect, useMemo, useState } from "react"
import { invoke } from "@tauri-apps/api/core"
import { CheckIcon, ChevronLeftIcon, ChevronRightIcon, ListPlusIcon } from "lucide-react"
import { Button } from "@/components/ui/button"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { useBible, bibleActions, findLoadedVerse } from "@/hooks/use-bible"
import { presentVerse } from "@/hooks/use-broadcast"
import { mark } from "@/lib/latency-marks"
import { sameVerse } from "@/lib/operator-actions"
import { cn } from "@/lib/utils"
import { useBibleStore, useBroadcastStore, useQueueStore } from "@/stores"
import type { Book, Verse } from "@/types"

// Monotonic ticket so an older chapter load that resolves late can neither
// select its verse nor clear a newer navigation's pending target.
let navSeq = 0

function changeVersion(value: string) {
  const id = Number(value)
  invoke("set_active_translation", { translationId: id })
    .then(() => useBibleStore.getState().setActiveTranslation(id))
    .catch(console.error)
}

/** Read along and click any verse to show it. Typed lookups live in Quick find. */
export function SearchPanel() {
  const [selectedBook, setSelectedBook] = useState<Book | null>(null)
  const [chapter, setChapter] = useState(1)
  const { translations, books, currentChapter, activeTranslationId, selectedVerse } = useBible()
  const liveSource = useBroadcastStore((s) => s.liveSourceVerse)
  const queueItems = useQueueStore((s) => s.items)

  const selectedBookNumber = selectedBook?.book_number

  // Load initial data and default to Genesis 1:1
  useEffect(() => {
    bibleActions.loadTranslations().catch(console.error)
    bibleActions.loadBooks().then(() => {
      useBibleStore.getState().setPendingNavigation({
        bookNumber: 1,
        chapter: 1,
        verse: 1,
      })
    }).catch(console.error)
  }, [])

  // Load chapter when book + chapter are set
  useEffect(() => {
    if (selectedBookNumber && chapter >= 1) {
      bibleActions.loadChapter(selectedBookNumber, chapter).catch(console.error)
    }
  }, [selectedBookNumber, chapter, activeTranslationId])

  // The highlight follows the store, not component state, so a remote command
  // or a keyboard shortcut moves it just as a click does. Matching on
  // book/chapter/verse is also what drops the highlight when the operator
  // changes chapter — the selected verse no longer belongs to what's on screen.
  const effectiveSelectedVerseId = useMemo(
    () =>
      findLoadedVerse(
        currentChapter,
        selectedVerse
          ? {
              bookNumber: selectedVerse.book_number,
              chapter: selectedVerse.chapter,
              verse: selectedVerse.verse,
            }
          : null
      )?.id ?? null,
    [currentChapter, selectedVerse]
  )

  // After a chapter reloads in a different translation the verse rows carry new
  // ids, so re-point the selection at the row that is actually on screen.
  useEffect(() => {
    if (!selectedVerse || currentChapter.length === 0) return
    const match = currentChapter.find(
      (v) =>
        v.book_number === selectedVerse.book_number &&
        v.chapter === selectedVerse.chapter &&
        v.verse === selectedVerse.verse
    )
    if (match && match.id !== selectedVerse.id) {
      bibleActions.selectVerse(match)
    }
  }, [currentChapter, selectedVerse])

  // The one place a verse row is scrolled into view. Driven by an explicit
  // reveal request rather than by `selectedVerse`, because `presentVerse`
  // selects a verse on every auto-live detection and must not drag the
  // operator's scroll position around mid-service.
  const revealRequest = useBibleStore((s) => s.revealRequest)
  useEffect(() => {
    if (revealRequest === 0) return
    const { selectedVerse: target, currentChapter: chapterVerses, revealBlock } =
      useBibleStore.getState()
    const row = findLoadedVerse(
      chapterVerses,
      target
        ? {
            bookNumber: target.book_number,
            chapter: target.chapter,
            verse: target.verse,
          }
        : null
    )
    if (!row) return
    document
      .getElementById(`verse-${row.id}`)
      ?.scrollIntoView({ behavior: "smooth", block: revealBlock })
  }, [revealRequest])

  const applyNavigationSelection = useCallback(
    (book: Book, navChapter: number) => {
      setSelectedBook(book)
      setChapter(navChapter)
    },
    []
  )

  // Auto-navigate when a detection or "Present" click sets pendingNavigation
  useEffect(() => {
    let lastHandledKey: string | null = null

    const unsubscribe = useBibleStore.subscribe((state) => {
      const pendingNavigation = state.pendingNavigation
      if (!pendingNavigation) {
        lastHandledKey = null
        return
      }

      const { bookNumber, chapter: navChapter, verse: navVerse, present } = pendingNavigation
      const pendingKey = `${bookNumber}:${navChapter}:${navVerse}:${present ? "live" : ""}`
      if (pendingKey === lastHandledKey) return

      const book = state.books.find((b) => b.book_number === bookNumber)
      if (!book) {
        // Unreachable navigation — clear it, or every later step chains off a
        // target that can never land. Reachable with no Bible database, where
        // the book list stays empty indefinitely.
        useBibleStore.getState().setPendingNavigation(null)
        return
      }

      lastHandledKey = pendingKey
      applyNavigationSelection(book, navChapter)

      navSeq += 1
      const ticket = navSeq

      // Load chapter explicitly, then select + reveal the verse.
      mark(`nav loadChapter start ${bookNumber} ${navChapter}:${navVerse}`)
      bibleActions.loadChapter(bookNumber, navChapter).then((verses) => {
        mark(`nav loadChapter done ${bookNumber} ${navChapter}:${navVerse} n=${verses.length}`)
        if (ticket !== navSeq) return
        const target = verses.find((v) => v.verse === navVerse)
        if (target) {
          bibleActions.selectVerse(target)
          if (present) void presentVerse(target)
          useBibleStore.getState().requestVerseReveal("center")
        }
      }).catch(console.error).finally(() => {
        // Only the newest load may clear the pending target; a stale one would
        // wipe the cursor the next step is chaining off.
        if (ticket === navSeq) useBibleStore.getState().setPendingNavigation(null)
      })
    })

    return unsubscribe
  }, [applyNavigationSelection])

  const handleVerseClick = useCallback((verse: Verse) => {
    bibleActions.selectVerse(verse)
    void presentVerse(verse)
  }, [])

  return (
    <section
      data-slot="search-panel"
      aria-label="Bible"
      className="flex min-h-0 flex-col overflow-hidden rounded-lg border border-border bg-card"
    >
      <div className="flex shrink-0 items-center gap-2 border-b border-border p-2">
        <Select
          value={selectedBook ? String(selectedBook.book_number) : ""}
          onValueChange={(v) => {
            setSelectedBook(books.find((b) => b.book_number === Number(v)) ?? null)
            setChapter(1)
          }}
        >
          <SelectTrigger aria-label="Book" className="min-w-0 flex-1">
            <SelectValue placeholder="Book" />
          </SelectTrigger>
          <SelectContent className="max-h-96">
            {books.map((b) => (
              <SelectItem key={b.book_number} value={String(b.book_number)}>
                {b.name}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        <Select value={String(activeTranslationId)} onValueChange={changeVersion}>
          <SelectTrigger aria-label="Bible version" className="w-22 shrink-0">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {translations.map((t) => (
              <SelectItem key={t.id} value={String(t.id)}>
                {t.abbreviation}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>

      <div className="flex shrink-0 items-center justify-between border-b border-border px-2 py-1">
        <Button
          variant="ghost"
          size="icon"
          aria-label="Previous chapter"
          title="Previous chapter"
          disabled={chapter <= 1}
          onClick={() => setChapter((c) => c - 1)}
        >
          <ChevronLeftIcon className="size-5" />
        </Button>
        <h2 className="text-sm font-semibold">
          {selectedBook ? `Chapter ${chapter}` : "Bible"}
        </h2>
        <Button
          variant="ghost"
          size="icon"
          aria-label="Next chapter"
          title="Next chapter"
          disabled={!selectedBook}
          onClick={() => {
            if (!selectedBook) return
            // Ask first, so the last chapter of a book never opens an empty page.
            bibleActions
              .fetchChapter(selectedBook.book_number, chapter + 1)
              .then((verses) => {
                if (verses.length > 0) setChapter(chapter + 1)
              })
              .catch(console.error)
          }}
        >
          <ChevronRightIcon className="size-5" />
        </Button>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto p-2">
        {currentChapter.map((verse) => {
          const onScreen = sameVerse(verse, liveSource)
          const queued = queueItems.some((i) => sameVerse(i.verse, verse))
          return (
            <div
              key={verse.id}
              id={`verse-${verse.id}`}
              className={cn(
                "flex items-start gap-1 rounded-md",
                onScreen
                  ? "bg-primary/20"
                  : verse.id === effectiveSelectedVerseId
                    ? "bg-accent"
                    : "hover:bg-accent/50"
              )}
            >
              <button
                onClick={() => handleVerseClick(verse)}
                className="flex min-w-0 flex-1 gap-3 px-2 py-2.5 text-left text-sm leading-relaxed"
              >
                <span className="w-6 shrink-0 text-right font-semibold text-muted-foreground">
                  {verse.verse}
                </span>
                <span className="min-w-0">{verse.text}</span>
              </button>
              <button
                disabled={queued}
                title={queued ? "In the queue" : "Add to queue"}
                aria-label={
                  queued ? `Verse ${verse.verse} is in the queue` : `Add verse ${verse.verse} to queue`
                }
                onClick={() =>
                  useQueueStore.getState().addItem({
                    id: crypto.randomUUID(),
                    verse,
                    reference: `${verse.book_name} ${verse.chapter}:${verse.verse}`,
                    confidence: 1,
                    source: "manual",
                    added_at: Date.now(),
                  })
                }
                className="mt-1.5 mr-1 shrink-0 rounded-md p-1.5 text-muted-foreground hover:bg-background hover:text-foreground disabled:text-primary"
              >
                {queued ? <CheckIcon className="size-4" /> : <ListPlusIcon className="size-4" />}
              </button>
            </div>
          )
        })}
      </div>
    </section>
  )
}
