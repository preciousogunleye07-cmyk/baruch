import { useEffect } from "react"
import {
  BellRingIcon,
  ChevronLeftIcon,
  ChevronRightIcon,
  EyeIcon,
  EyeOffIcon,
  MicOffIcon,
  SearchIcon,
  SendIcon,
  XIcon,
} from "lucide-react"
import { Button } from "@/components/ui/button"
import { CanvasVerse } from "@/components/ui/canvas-verse"
import { useQuickFindStore } from "@/components/operator/quick-find"
import {
  useAudioStore,
  useBibleStore,
  useBroadcastStore,
  useDetectionStore,
  useTranscriptStore,
} from "@/stores"
import type { DetectionResult } from "@/types"
import { presentVerse, toVerseRenderData } from "@/hooks/use-broadcast"
import { bibleActions } from "@/hooks/use-bible"
import { transcriptionActions } from "@/hooks/use-transcription"
import { sameVerse, setScreenVisible } from "@/lib/operator-actions"
import { cn } from "@/lib/utils"

/** Shown when Baruch stops hearing, so the operator knows to take over. */
function ListeningFailed() {
  const failed = useTranscriptStore((s) => s.connectionStatus === "error")
  const micLost = useAudioStore((s) => s.sourceLost)
  if (!failed && !micLost) return null
  return (
    <div
      role="alert"
      className="flex flex-wrap items-center gap-x-3 gap-y-2 border-t border-border bg-destructive/15 px-4 py-3"
    >
      <MicOffIcon className="size-4.5 shrink-0" />
      <p className="min-w-40 flex-1 text-sm">
        {micLost ? "The microphone disconnected." : "Baruch has stopped listening."}{" "}
        You can still run the screen yourself.
      </p>
      <Button size="sm" onClick={() => useQuickFindStore.getState().setOpen(true)}>
        <SearchIcon />
        Find a verse
      </Button>
      {failed && (
        <Button
          size="sm"
          variant="outline"
          onClick={() =>
            void transcriptionActions
              .stop()
              .then(() => transcriptionActions.start())
          }
        >
          Listen again
        </Button>
      )}
    </div>
  )
}

/** The pastor said something like "media team, where is that scripture?" */
function MediaCalled() {
  const called = useTranscriptStore((s) => s.mediaCalled)
  const live = useBroadcastStore((s) => s.liveSourceVerse)
  const done = () => useTranscriptStore.getState().setMediaCalled(false)

  // A new verse on screen answers the call, and an old call helps nobody.
  useEffect(() => done(), [live])
  useEffect(() => {
    if (!called) return
    const timer = setTimeout(done, 30_000)
    return () => clearTimeout(timer)
  }, [called])

  if (!called) return null
  return (
    <div
      role="alert"
      className="flex flex-wrap items-center gap-x-3 gap-y-2 border-t border-border bg-primary/20 px-4 py-3"
    >
      <BellRingIcon className="size-4.5 shrink-0" />
      <p className="min-w-40 flex-1 text-sm">
        <span className="font-semibold">The pastor is calling you.</span> The screen may be missing
        a verse.
      </p>
      <Button
        size="sm"
        onClick={() => {
          done()
          useQuickFindStore.getState().setOpen(true)
        }}
      >
        <SearchIcon />
        Find a verse
      </Button>
      <Button size="icon-sm" variant="ghost" aria-label="Dismiss" title="Dismiss" onClick={done}>
        <XIcon />
      </Button>
    </div>
  )
}

/** Several passages fit what was said, so a person picks. */
function Choices() {
  const choices = useDetectionStore((s) => s.choices)
  const live = useBroadcastStore((s) => s.liveSourceVerse)
  const clear = () => useDetectionStore.getState().setChoices([])
  useEffect(() => clear(), [live])

  if (choices.length === 0) return null
  const show = (d: DetectionResult) => {
    clear()
    const verse = {
      id: 0,
      translation_id: useBibleStore.getState().activeTranslationId,
      book_number: d.book_number,
      book_name: d.book_name,
      book_abbreviation: "",
      chapter: d.chapter,
      verse: d.verse,
      text: d.verse_text,
    }
    setScreenVisible(true)
    void presentVerse(verse)
    bibleActions.navigateToVerse(d.book_number, d.chapter, d.verse)
  }
  return (
    <div data-slot="choices" className="border-t border-border px-4 py-3">
      <div className="mb-2 flex items-center justify-between">
        <h3 className="text-sm font-semibold">
          {choices.length > 1 ? "Which one does the pastor mean?" : "Is it this one?"}
        </h3>
        <Button size="icon-sm" variant="ghost" aria-label="Dismiss" title="Dismiss" onClick={clear}>
          <XIcon />
        </Button>
      </div>
      <ul className="flex flex-col gap-2">
        {choices.slice(0, 2).map((d) => (
          <li key={d.verse_ref} className="flex items-center gap-3">
            <div className="min-w-0 flex-1">
              <p className="text-sm font-semibold">{d.verse_ref}</p>
              <p className="truncate text-sm text-muted-foreground">{d.verse_text}</p>
            </div>
            <Button size="sm" onClick={() => show(d)}>
              <SendIcon />
              Put on screen
            </Button>
          </li>
        ))}
      </ul>
    </div>
  )
}

/** The verse that is chosen but not showing yet, mostly in manual mode. */
function ReadyVerse() {
  const selected = useBibleStore((s) => s.selectedVerse)
  const live = useBroadcastStore((s) => s.liveSourceVerse)
  if (!selected?.text || sameVerse(selected, live)) return null
  return (
    <div
      data-slot="preview-panel"
      className="flex items-center gap-3 border-t border-border px-4 py-3"
    >
      <div className="min-w-0 flex-1">
        <p className="text-sm font-semibold">
          Ready: {selected.book_name} {selected.chapter}:{selected.verse}
        </p>
        <p className="truncate text-sm text-muted-foreground">{selected.text}</p>
      </div>
      <Button
        title="Put this verse on screen (Enter)"
        onClick={() => {
          setScreenVisible(true)
          void presentVerse(selected)
        }}
      >
        <SendIcon className="size-4" />
        Put on screen
      </Button>
    </div>
  )
}

export function OnScreenPanel() {
  const isLive = useBroadcastStore((s) => s.isLive)
  const liveVerse = useBroadcastStore((s) => s.liveVerse)
  const theme = useBroadcastStore(
    (s) => s.themes.find((t) => t.id === s.activeThemeId) ?? s.themes[0]
  )
  const activeTranslationId = useBibleStore((s) => s.activeTranslationId)

  // Changing the Bible version re-reads both the live and the chosen verse.
  useEffect(() => {
    const abbreviation = () => {
      const { translations, activeTranslationId: id } = useBibleStore.getState()
      return translations.find((t) => t.id === id)?.abbreviation ?? "KJV"
    }
    const live = useBroadcastStore.getState().liveSourceVerse
    if (live) {
      bibleActions
        .fetchVerse(live.book_number, live.chapter, live.verse)
        .then((v) => {
          if (v) useBroadcastStore.getState().setLiveVerse(toVerseRenderData(v, abbreviation()), v)
        })
        .catch(() => {})
    }
    const selected = useBibleStore.getState().selectedVerse
    if (selected && selected.book_number > 0) {
      bibleActions
        .fetchVerse(selected.book_number, selected.chapter, selected.verse)
        .then((v) => {
          if (v) bibleActions.selectVerse(v)
        })
        .catch(() => {})
    }
  }, [activeTranslationId])

  return (
    <section
      data-slot="live-output-panel"
      aria-label="On screen"
      className={cn(
        "shrink-0 overflow-hidden rounded-lg border bg-card",
        isLive ? "border-live-pulse" : "border-border"
      )}
    >
      <div className="flex h-12 items-center gap-2.5 px-4">
        <span
          className={cn(
            "size-2.5 rounded-full",
            isLive ? "bg-live-pulse" : "bg-muted-foreground/50"
          )}
        />
        <h2 className="text-sm font-semibold">
          {isLive ? "On screen now" : "Screen is hidden"}
        </h2>
        <span className="ml-auto truncate text-sm text-muted-foreground">
          {liveVerse?.reference ?? "No verse yet"}
        </span>
      </div>

      <div className="flex justify-center bg-black/40 px-4 py-3">
        <CanvasVerse
          theme={theme}
          verse={liveVerse}
          className={cn(
            "max-w-[calc((100vh-400px)*16/9)] min-w-60 transition-opacity",
            !isLive && "opacity-40"
          )}
        />
      </div>

      <div className="grid grid-cols-3 gap-2 p-3">
        <Button
          variant="secondary"
          className="h-12"
          title="Previous verse (Left arrow)"
          onClick={() => void bibleActions.stepVerse("prev", { present: true })}
        >
          <ChevronLeftIcon className="size-5" />
          Previous
        </Button>
        <Button
          variant={isLive ? "secondary" : "default"}
          className="h-12"
          title="Show or hide the verse (B)"
          onClick={() => setScreenVisible(!isLive)}
        >
          {isLive ? <EyeOffIcon className="size-5" /> : <EyeIcon className="size-5" />}
          {isLive ? "Hide" : "Show"}
        </Button>
        <Button
          variant="secondary"
          className="h-12"
          title="Next verse (Right arrow)"
          onClick={() => void bibleActions.stepVerse("next", { present: true })}
        >
          Next
          <ChevronRightIcon className="size-5" />
        </Button>
      </div>
      <MediaCalled />
      <Choices />
      <ReadyVerse />
      <ListeningFailed />
    </section>
  )
}
