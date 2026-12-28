import { useCallback, useEffect, useState } from "react"
import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"
import { Button } from "@/components/ui/button"

interface WhisperModel {
  id: string
  label: string
  size_mb: number
  installed: boolean
  active: boolean
}

/** Install the offline speech model without a terminal. */
export function WhisperModels() {
  const [models, setModels] = useState<WhisperModel[]>([])
  const [busy, setBusy] = useState<string | null>(null)
  const [percent, setPercent] = useState(0)
  const [error, setError] = useState<string | null>(null)

  const refresh = useCallback(
    () =>
      invoke<WhisperModel[]>("list_whisper_models")
        .then(setModels)
        .catch((e) => setError(String(e))),
    []
  )

  useEffect(() => {
    void refresh()
    const unlisten = listen<number>("whisper_download", (e) => setPercent(e.payload))
    return () => void unlisten.then((stop) => stop())
  }, [refresh])

  const install = async (id: string) => {
    setBusy(id)
    setPercent(0)
    setError(null)
    try {
      await invoke("download_whisper_model", { id })
      await refresh()
    } catch (e) {
      setError(String(e))
    } finally {
      setBusy(null)
    }
  }

  const choose = (id: string) =>
    invoke("use_whisper_model", { id })
      .then(refresh)
      .catch((e) => setError(String(e)))

  return (
    <div className="flex flex-col gap-2">
      <label className="text-sm font-medium">
        Which offline version to use
      </label>
      {models.map((m) => (
        <div key={m.id} className={`flex items-center gap-3 rounded-lg border p-3 ${m.active ? "border-primary bg-primary/5" : ""}`}>
          <p className="flex-1 text-sm">
            {m.label} ({m.size_mb} MB)
          </p>
          <Button
            size="sm"
            variant={m.installed ? "outline" : "default"}
            disabled={m.active || busy !== null}
            onClick={() => void (m.installed ? choose(m.id) : install(m.id))}
          >
            {m.active
              ? "In use"
              : m.installed
                ? "Use this"
                : busy === m.id
                  ? `${percent}%`
                  : "Install"}
          </Button>
        </div>
      ))}
      {error && <p className="text-sm text-destructive">{error}</p>}
      <p className="text-sm text-muted-foreground">
        Installing needs internet once. After that, listening works without it. If the words lag behind the pastor, use a faster model, then stop and start listening.
      </p>
    </div>
  )
}
