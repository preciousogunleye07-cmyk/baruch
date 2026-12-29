import { useEffect } from "react"
import { useQuickFindStore } from "@/components/operator/quick-find"
import { bibleActions } from "@/hooks/use-bible"
import { presentVerse } from "@/hooks/use-broadcast"
import { setScreenVisible } from "@/lib/operator-actions"
import { toggleOverride } from "@/lib/override"
import { useBibleStore } from "@/stores/bible-store"
import { useBroadcastStore } from "@/stores/broadcast-store"

/** One-key control of the service. Quiet while typing or in any dialog. */
export function useOperatorKeys(): void {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const dialogOpen = !!document.querySelector('[role="dialog"], [role="alertdialog"]')
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        if (dialogOpen) return
        e.preventDefault()
        useQuickFindStore.getState().setOpen(true)
        return
      }
      const el = e.target instanceof HTMLElement ? e.target : null
      if (
        e.defaultPrevented || e.metaKey || e.ctrlKey || e.altKey || dialogOpen ||
        useBroadcastStore.getState().isDesignerOpen ||
        el?.isContentEditable ||
        el?.closest('input, textarea, select, [role="combobox"], [role="listbox"], [role="menu"]')
      )
        return

      const onButton = !!el?.closest("button, a")
      switch (e.key) {
        case "ArrowRight":
        case "ArrowDown":
        case "PageDown":
          void bibleActions.stepVerse("next", { present: true })
          break
        case "ArrowLeft":
        case "ArrowUp":
        case "PageUp":
          void bibleActions.stepVerse("prev", { present: true })
          break
        case "Enter": {
          const verse = useBibleStore.getState().selectedVerse
          if (onButton || !verse) return
          setScreenVisible(true)
          void presentVerse(verse)
          break
        }
        case "/":
          useQuickFindStore.getState().setOpen(true)
          break
        case "b":
        case "B":
          setScreenVisible(!useBroadcastStore.getState().isLive)
          break
        case "o":
        case "O":
          toggleOverride()
          break
        case "m":
        case "M":
          useBroadcastStore.getState().setAutoLive(!useBroadcastStore.getState().autoLive)
          break
        default:
          return
      }
      e.preventDefault()
    }
    window.addEventListener("keydown", onKey)
    return () => window.removeEventListener("keydown", onKey)
  }, [])
}
