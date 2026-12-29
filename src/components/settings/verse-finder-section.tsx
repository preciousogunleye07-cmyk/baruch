import { useEffect, useState } from "react"
import { invoke } from "@tauri-apps/api/core"
import { CheckIcon, LoaderCircleIcon } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { useSettingsStore } from "@/stores/settings-store"
import { useTauriEvent } from "@/hooks/use-tauri-event"

/** Key for the Gemini helper that recognises verses the pastor doesn't name. */
export function VerseFinderSection() {
  const saved = useSettingsStore((s) => s.geminiApiKey)
  const save = useSettingsStore((s) => s.setGeminiApiKey)
  const [key, setKey] = useState(saved)
  const [status, setStatus] = useState<"idle" | "checking" | "works" | "off">("idle")
  const [error, setError] = useState<string | null>(null)
  const [usage, setUsage] = useState<[number, number] | null>(null)
  useEffect(() => {
    invoke<[number, number]>("gemini_usage").then(setUsage).catch(() => {})
  }, [])
  useTauriEvent<number>("finder_usage", (used) => setUsage((u) => [used, u?.[1] ?? 500]))

  const submit = async () => {
    setError(null)
    save(key.trim())
    if (!key.trim()) return setStatus("off")
    setStatus("checking")
    try {
      await invoke("check_gemini_key", { apiKey: key })
      setStatus("works")
    } catch (e) {
      setStatus("idle")
      setError(String(e))
    }
  }

  return (
    <form
      className="flex flex-col gap-3 border-t border-border pt-5"
      onSubmit={(e) => {
        e.preventDefault()
        void submit()
      }}
    >
      <div>
        <p className="text-sm font-medium">Recognise verses the pastor doesn’t name</p>
        <p className="text-sm text-muted-foreground">
          Gemini follows the sermon and finds the verse when he quotes it or tells a Bible story.
          Works with any choice above, and needs the internet.
        </p>
      </div>
      <label className="flex flex-col gap-1.5 text-sm">
        Gemini API key
        <Input
          type="password"
          autoComplete="off"
          placeholder="Paste the key here, or leave empty to turn this off"
          value={key}
          onChange={(e) => {
            setKey(e.target.value)
            setStatus("idle")
            setError(null)
          }}
        />
      </label>
      <div className="flex items-center gap-3">
        <Button type="submit" disabled={status === "checking"}>
          {status === "checking" && <LoaderCircleIcon className="size-4 animate-spin" />}
          Save and test
        </Button>
        {(status === "works" || status === "off") && (
          <span className="flex items-center gap-1.5 text-sm">
            <CheckIcon className="size-4" />
            {status === "works" ? "It works. Start listening again to use it." : "Turned off"}
          </span>
        )}
      </div>
      {error && <p className="text-sm text-destructive">Saved, but the test failed. {error}</p>}
      {usage && saved && (
        <p className="text-sm">
          Questions sent today: {usage[0]} of about {usage[1]} on a free key.
          <span className="text-muted-foreground">
            {" "}
            Baruch only asks when the words sound like scripture. The count starts again each day.
          </span>
        </p>
      )}
      <p className="text-sm text-muted-foreground">
        Get a free key at aistudio.google.com. It is kept on this computer. The sermon’s words are
        sent to Google, which may use them to improve its products if the key is free.
      </p>
    </form>
  )
}
