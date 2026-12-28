import { presentVerse } from "@/hooks/use-broadcast"
import { useBibleStore } from "@/stores/bible-store"
import { useBroadcastStore } from "@/stores/broadcast-store"
import type { Verse } from "@/types"

export function sameVerse(a: Verse | null, b: Verse | null): boolean {
  return (
    !!a &&
    !!b &&
    a.book_number === b.book_number &&
    a.chapter === b.chapter &&
    a.verse === b.verse
  )
}

/** Show or hide the screen. Showing with nothing presented uses the chosen verse. */
export function setScreenVisible(visible: boolean): void {
  const broadcast = useBroadcastStore.getState()
  broadcast.setLive(visible)
  const selected = useBibleStore.getState().selectedVerse
  if (visible && !broadcast.liveVerse && selected) void presentVerse(selected)
}
