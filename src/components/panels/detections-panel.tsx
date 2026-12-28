import { useEffect } from "react"
import { Button } from "@/components/ui/button"
import { XIcon } from "lucide-react"
import { useDetection, detectionActions } from "@/hooks/use-detection"
import { bibleActions } from "@/hooks/use-bible"
import { useBibleStore } from "@/stores"
import { presentVerse } from "@/hooks/use-broadcast"
import { mark } from "@/lib/latency-marks"
import type { DetectionResult } from "@/types"

function DetectionCard({ detection }: { detection: DetectionResult }) {
  const handlePresent = () => {
    // Navigate book search panel to this verse
    if (detection.book_number > 0) {
      bibleActions.navigateToVerse(
        detection.book_number,
        detection.chapter,
        detection.verse
      )
    }
    // Refetch full verse text, select for preview, and set live
    void presentVerse({
      id: 0,
      translation_id: useBibleStore.getState().activeTranslationId,
      book_number: detection.book_number,
      book_name: detection.book_name,
      book_abbreviation: "",
      chapter: detection.chapter,
      verse: detection.verse,
      text: detection.verse_text,
    })
  }

  return (
    <li className="rounded-md hover:bg-accent/50">
      <div className="flex items-start">
        <button
          onClick={handlePresent}
          title="Put on screen"
          className="min-w-0 flex-1 px-2 py-2 text-left"
        >
          <span className="block truncate text-sm font-semibold">
            {detection.verse_ref}
            {detection.source !== "direct" && (
              <span className="ml-2 text-xs font-normal text-muted-foreground">
                Sounds like this
              </span>
            )}
          </span>
          {detection.verse_text && (
            <span className="line-clamp-2 text-sm text-muted-foreground">
              {detection.verse_text}
            </span>
          )}
        </button>
        <button
          aria-label={`Dismiss ${detection.verse_ref}`}
          title="Dismiss"
          className="mt-1 mr-1 shrink-0 rounded-md p-1.5 text-muted-foreground hover:bg-background hover:text-foreground"
          onClick={() =>
            detectionActions.dismissDetection(detection.verse_ref, detection.source)
          }
        >
          <XIcon className="size-4" />
        </button>
      </div>
    </li>
  )
}

export function DetectionsPanel() {
  const { detections } = useDetection()

  // Latency debugging: when the list changes, mark the React commit and the
  // next animation frame (≈ actual pixels on screen).
  useEffect(() => {
    if (detections.length === 0) return
    mark(
      `detections-commit n=${detections.length} first=${detections[0]?.verse_ref ?? ""} src=${detections[0]?.source ?? "?"}`
    )
    const raf = requestAnimationFrame(() => mark("detections-paint"))
    return () => cancelAnimationFrame(raf)
  }, [detections])

  return (
    <section
      data-slot="detections-panel"
      aria-label="Verses heard"
      className="flex min-h-0 flex-col overflow-hidden rounded-lg border border-border bg-card"
    >
      <div className="flex h-12 shrink-0 items-center justify-between pr-2 pl-4">
        <h2 className="text-sm font-semibold">Verses heard</h2>
        {detections.length > 0 && (
          <Button variant="ghost" size="sm" onClick={() => detectionActions.clearDetections()}>
            Clear
          </Button>
        )}
      </div>
      {detections.length === 0 ? (
        <p className="px-4 text-sm text-muted-foreground">
          Each verse Baruch hears is listed here. Click one to show it again.
        </p>
      ) : (
        <ul className="min-h-0 flex-1 overflow-y-auto px-2 pb-2">
          {detections.map((detection, i) => (
            <DetectionCard key={`${detection.verse_ref}-${i}`} detection={detection} />
          ))}
        </ul>
      )}
    </section>
  )
}
