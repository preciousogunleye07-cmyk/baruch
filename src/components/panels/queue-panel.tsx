import { Button } from "@/components/ui/button"
import { cn } from "@/lib/utils"
import { XIcon } from "lucide-react"
import { useQueueStore } from "@/stores"
import { presentVerse } from "@/hooks/use-broadcast"
import { bibleActions } from "@/hooks/use-bible"
import type { QueueItem } from "@/types"

function QueueItemRow({
  item,
  index,
  isActive,
  isHighlighted,
}: {
  item: QueueItem
  index: number
  isActive: boolean
  isHighlighted: boolean
}) {
  const handlePresent = () => {
    useQueueStore.getState().setActive(index)
    // Navigate the Bible panel to the presented verse, as detections do
    bibleActions.navigateToVerse(
      item.verse.book_number,
      item.verse.chapter,
      item.verse.verse
    )
    void presentVerse(item.verse)
  }

  return (
    <li
      data-queue-idx={index}
      className={cn(
        "flex items-center rounded-md",
        isHighlighted ? "bg-primary/30" : isActive ? "bg-accent" : "hover:bg-accent/50"
      )}
    >
      <button
        onClick={handlePresent}
        title="Put on screen"
        className="flex min-w-0 flex-1 items-baseline gap-3 px-2 py-2.5 text-left text-sm"
      >
        <span className="shrink-0 font-semibold">{item.reference}</span>
        <span className="truncate text-muted-foreground">{item.verse.text}</span>
      </button>
      <button
        onClick={() => useQueueStore.getState().removeItem(item.id)}
        aria-label={`Remove ${item.reference}`}
        title="Remove"
        className="mr-1 shrink-0 rounded-md p-1.5 text-muted-foreground hover:bg-background hover:text-foreground"
      >
        <XIcon className="size-4" />
      </button>
    </li>
  )
}

export function QueuePanel() {
  const items = useQueueStore((s) => s.items)
  const activeIndex = useQueueStore((s) => s.activeIndex)
  const highlightedId = useQueueStore((s) => s.highlightedId)

  return (
    <section
      data-slot="queue-panel"
      aria-label="Queue"
      className="flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg border border-border bg-card"
    >
      <div className="flex h-12 shrink-0 items-center justify-between pr-2 pl-4">
        <h2 className="text-sm font-semibold">
          Queue{items.length > 0 && ` (${items.length})`}
        </h2>
        {items.length > 0 && (
          <Button variant="ghost" size="sm" onClick={() => useQueueStore.getState().clearQueue()}>
            Clear
          </Button>
        )}
      </div>
      {items.length === 0 ? (
        <p className="px-4 pb-3 text-sm text-muted-foreground">
          Line up verses before the sermon, then click one when it’s needed.
        </p>
      ) : (
        <ul className="min-h-0 flex-1 overflow-y-auto px-2 pb-2">
          {items.map((item, idx) => (
            <QueueItemRow
              key={item.id}
              item={item}
              index={idx}
              isActive={idx === activeIndex}
              isHighlighted={item.id === highlightedId}
            />
          ))}
        </ul>
      )}
    </section>
  )
}
