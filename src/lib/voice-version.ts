import { invoke } from "@tauri-apps/api/core"
import { toast } from "sonner"
import { useBibleStore } from "@/stores"

/**
 * The pastor asked for a version by name ("change to NIV"), or for
 * `null`, simply another one. The verse on screen re-reads in it.
 */
export function switchVersionByVoice(abbreviation: string | null) {
  const { translations, activeTranslationId } = useBibleStore.getState()
  const usable = translations.filter((t) => t.is_downloaded)
  const current = usable.findIndex((t) => t.id === activeTranslationId)
  const target =
    abbreviation === null
      ? usable[(current + 1) % usable.length]
      : usable.find((t) => t.abbreviation.toUpperCase() === abbreviation)
  if (!target) {
    toast.info(`The pastor asked for the ${abbreviation}`, {
      id: "voice-version",
      description: "That version isn’t in Baruch yet. Pick another one above the Bible.",
    })
    return
  }
  if (target.id === activeTranslationId) return
  invoke("set_active_translation", { translationId: target.id })
    .then(() => {
      useBibleStore.getState().setActiveTranslation(target.id)
      toast.success(`Now showing the ${target.abbreviation}`, { id: "voice-version" })
    })
    .catch(console.error)
}
