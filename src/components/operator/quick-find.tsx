import { useEffect, useRef, useState } from "react"
import { create } from "zustand"
import { ListPlusIcon, SearchIcon } from "lucide-react"
import { readStepping, referenceText } from "@/lib/reference-stepper"
import { useBibleStore } from "@/stores/bible-store"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/components/ui/dialog"
import { findVerses } from "@/lib/find-verses"
import { setScreenVisible } from "@/lib/operator-actions"
import { bibleActions, fetchChapter } from "@/hooks/use-bible"
import { presentVerse } from "@/hooks/use-broadcast"
import { useQueueStore } from "@/stores"
import { cn } from "@/lib/utils"
import type { Verse } from "@/types"

interface QuickFindState {
  open: boolean
  setOpen: (open: boolean) => void
}

export const useQuickFindStore = create<QuickFindState>((set) => ({
  open: false,
  setOpen: (open) => set({ open }),
}))

const nameOf = (v: Verse) => `${v.book_name} ${v.chapter}:${v.verse}`

function QuickFindBody({ close }: { close: () => void }) {
  const [query, setQuery] = useState("")
  const [results, setResults] = useState<Verse[]>([])
  const [searched, setSearched] = useState("")
  const [active, setActive] = useState(0)
  const listRef = useRef<HTMLUListElement>(null)
  const books = useBibleStore((s) => s.books)
  const [pick, setPick] = useState(0)
  const stepping = readStepping(query, books, pick)

  // "ma" alone is Matthew 1:1 until the arrows say otherwise.
  const goTo = (to: { chapter: number; verse: number }) => {
    if (!stepping) return
    setPick(0)
    setQuery(referenceText({ book: stepping.book, ...to }))
  }

  /** Left and right walk the verses, up and down the chapters. */
  const step = async (key: string) => {
    if (!stepping) return
    const { book, chapter, verse } = stepping
    if (key === "ArrowRight") {
      const here = await fetchChapter(book.book_number, chapter).catch(() => [])
      const last = here.reduce((n, v) => Math.max(n, v.verse), 0)
      if (verse < last) goTo({ chapter, verse: verse + 1 })
      else if ((await fetchChapter(book.book_number, chapter + 1).catch(() => [])).length) goTo({ chapter: chapter + 1, verse: 1 })
    } else if (key === "ArrowLeft") {
      if (verse > 1) goTo({ chapter, verse: verse - 1 })
      else if (chapter > 1) {
        const before = await fetchChapter(book.book_number, chapter - 1).catch(() => [])
        goTo({ chapter: chapter - 1, verse: before.reduce((n, v) => Math.max(n, v.verse), 1) })
      }
    } else if (key === "ArrowUp") {
      if ((await fetchChapter(book.book_number, chapter + 1).catch(() => [])).length) goTo({ chapter: chapter + 1, verse: 1 })
    } else if (key === "ArrowDown") {
      if (chapter > 1) goTo({ chapter: chapter - 1, verse: 1 })
    }
  }

  // A book with no numbers yet searches its first verse.
  const searchFor = stepping && !/\d/.test(query) ? referenceText(stepping) : query

  useEffect(() => {
    let stale = false
    const timer = setTimeout(() => {
      findVerses(searchFor)
        .catch(() => [])
        .then((found) => {
          if (stale) return
          setResults(found)
          setActive(0)
          setSearched(searchFor)
        })
    }, 90)
    return () => {
      stale = true
      clearTimeout(timer)
    }
  }, [searchFor])

  useEffect(() => {
    listRef.current?.children[active]?.scrollIntoView({ block: "nearest" })
  }, [active])

  const show = (verse: Verse) => {
    setScreenVisible(true)
    void presentVerse(verse)
    bibleActions.navigateToVerse(verse.book_number, verse.chapter, verse.verse)
    close()
  }

  const queue = (verse: Verse) => {
    useQueueStore.getState().addItem({
      id: crypto.randomUUID(),
      verse,
      reference: nameOf(verse),
      confidence: 1,
      source: "manual",
      added_at: Date.now(),
    })
    close()
  }

  // Enter pressed before the results arrive must not show the previous search.
  const onEnter = async (toQueue: boolean) => {
    const found = searched === searchFor ? results : await findVerses(searchFor).catch(() => [])
    const verse = found[searched === searchFor ? active : 0]
    if (verse) (toQueue ? queue : show)(verse)
  }

  return (
    <>
      <div className="flex items-center gap-3 border-b border-border px-4">
        <SearchIcon className="size-5 shrink-0 text-muted-foreground" />
        <input
          autoFocus
          value={query}
          onChange={(e) => {
            setQuery(e.target.value)
            setPick(0)
          }}
          onKeyDown={(e) => {
            if (stepping && ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(e.key)) {
              e.preventDefault()
              void step(e.key)
            } else if (stepping && e.key === "Tab" && !/\d/.test(query) && stepping.others.length > 1) {
              e.preventDefault()
              setPick((p) => p + 1)
            } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
              e.preventDefault()
              const step = e.key === "ArrowDown" ? 1 : -1
              setActive((i) => Math.max(0, Math.min(results.length - 1, i + step)))
            } else if (e.key === "Enter") {
              e.preventDefault()
              void onEnter(e.shiftKey)
            }
          }}
          aria-label="Find a verse"
          placeholder="John 3 16, or words like “god so loved”"
          spellCheck={false}
          autoComplete="off"
          className="h-16 w-full min-w-0 bg-transparent text-lg outline-none placeholder:text-muted-foreground"
        />
      </div>
      {stepping && (
        <div className="flex flex-wrap items-center gap-x-4 gap-y-1 border-b border-border bg-accent/40 px-5 py-2.5 text-sm">
          <span className="font-semibold">{referenceText(stepping)}</span>
          <span className="text-muted-foreground">
            <kbd className="rounded border border-border px-1">←</kbd> <kbd className="rounded border border-border px-1">→</kbd> verse
          </span>
          <span className="text-muted-foreground">
            <kbd className="rounded border border-border px-1">↑</kbd> <kbd className="rounded border border-border px-1">↓</kbd> chapter
          </span>
          {!/\d/.test(query) && stepping.others.length > 1 && (
            <span className="text-muted-foreground">
              <kbd className="rounded border border-border px-1">Tab</kbd> {stepping.others[(pick + 1) % stepping.others.length].name}
            </span>
          )}
        </div>
      )}
      <ul ref={listRef} className="max-h-[50vh] overflow-y-auto p-2">
        {results.map((verse, i) => (
          <li
            key={nameOf(verse)}
            onMouseMove={() => setActive(i)}
            className={cn(
              "flex items-center gap-2 rounded-md",
              i === active && "bg-accent"
            )}
          >
            <button
              className="min-w-0 flex-1 px-3 py-2.5 text-left"
              onClick={() => show(verse)}
            >
              <span className="block text-sm font-semibold">{nameOf(verse)}</span>
              <span className="line-clamp-2 text-sm text-muted-foreground">
                {verse.text}
              </span>
            </button>
            <button
              title="Add to queue (Shift + Enter)"
              aria-label={`Add ${nameOf(verse)} to queue`}
              className="mr-2 shrink-0 rounded-md p-2 text-muted-foreground hover:bg-background hover:text-foreground"
              onClick={() => queue(verse)}
            >
              <ListPlusIcon className="size-4.5" />
            </button>
          </li>
        ))}
      </ul>
      {results.length === 0 && (
        <p className="px-5 pt-2 pb-5 text-sm text-muted-foreground">
          {searched === searchFor && query.trim().length > 2
            ? "No verse found. Try a reference like Romans 8 28, or fewer words."
            : "Type a reference or a few words you remember."}
        </p>
      )}
      <p className="border-t border-border px-5 py-3 text-xs text-muted-foreground">
        Enter puts it on screen. Shift + Enter adds it to the queue. Esc closes.
      </p>
    </>
  )
}

/** The fast way round when listening fails: any verse on screen in one line. */
export function QuickFind() {
  const open = useQuickFindStore((s) => s.open)
  const setOpen = useQuickFindStore((s) => s.setOpen)
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent
        showCloseButton={false}
        className="block gap-0 overflow-hidden p-0 sm:max-w-xl"
      >
        <DialogTitle className="sr-only">Find a verse</DialogTitle>
        <DialogDescription className="sr-only">
          Type a reference or a few words and press Enter to show the verse.
        </DialogDescription>
        <QuickFindBody close={() => setOpen(false)} />
      </DialogContent>
    </Dialog>
  )
}
