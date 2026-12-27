import { useCallback, useEffect, useState } from "react"
import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"
import { Button } from "@/components/ui/button"

interface WhisperModel {
  id: string
  label: string
  size_mb: number
  installed: boolean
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

  return (
    <div className="flex flex-col gap-2">
      <label className="text-xs font-medium uppercase tracking-wider text-muted-foreground">
        Offline speech model
      </label>
      {models.map((m) => (
        <div key={m.id} className="flex items-center gap-3 rounded-lg border p-3">
          <p className="flex-1 text-xs">
            {m.label} ({m.size_mb} MB)
          </p>
          <Button
            size="sm"
            disabled={m.installed || busy !== null}
            onClick={() => void install(m.id)}
          >
            {m.installed ? "Installed" : busy === m.id ? `${percent}%` : "Install"}
          </Button>
        </div>
      ))}
      {error && <p className="text-xs text-red-500">{error}</p>}
      <p className="text-[0.625rem] text-muted-foreground">
        Needs internet once. After that, listening works without it.
      </p>
    </div>
  )
}
