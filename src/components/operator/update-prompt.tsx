import { useEffect } from "react"
import { create } from "zustand"
import { invoke } from "@tauri-apps/api/core"
import { openUrl } from "@tauri-apps/plugin-opener"
import { DownloadIcon } from "lucide-react"
import { toast } from "sonner"
import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/components/ui/dialog"
import { DOWNLOAD_SITE, pickUpdate, type AppInfo, type Update } from "@/lib/updates"
import { useBroadcastStore, useTranscriptStore } from "@/stores"

const CHECK_EVERY = 6 * 60 * 60 * 1000

interface UpdateState {
  update: Update | null
  app: AppInfo | null
  open: boolean
}
const useUpdateStore = create<UpdateState>(() => ({ update: null, app: null, open: false }))

/** During a service the button appears quietly; the window waits until afterwards. */
const inService = () =>
  useBroadcastStore.getState().isLive || useTranscriptStore.getState().isTranscribing

async function check(): Promise<void> {
  const app = await invoke<AppInfo>("app_info")
  const res = await fetch(`${DOWNLOAD_SITE}/versions.json`, { cache: "no-store" })
  if (!res.ok) return
  const update = pickUpdate(await res.json(), app)
  const known = useUpdateStore.getState().update
  if (!update || update.version === known?.version) return
  useUpdateStore.setState({ update, app, open: !inService() })
}

export function UpdateButton() {
  const update = useUpdateStore((s) => s.update)
  if (!update) return null
  return (
    <Button onClick={() => useUpdateStore.setState({ open: true })}>
      <DownloadIcon className="size-4" />
      Update
    </Button>
  )
}

export function UpdatePrompt() {
  const { update, app, open } = useUpdateStore()

  useEffect(() => {
    // Offline is normal in church: stay silent and try again later.
    const run = () => void check().catch(() => {})
    run()
    const timer = setInterval(run, CHECK_EVERY)
    window.addEventListener("online", run)
    return () => {
      clearInterval(timer)
      window.removeEventListener("online", run)
    }
  }, [])

  if (!update) return null
  const close = () => useUpdateStore.setState({ open: false })
  return (
    <Dialog open={open} onOpenChange={(next) => useUpdateStore.setState({ open: next })}>
      <DialogContent showCloseButton={false} className="sm:max-w-md">
        <DialogTitle className="text-xl">Baruch {update.version} is ready</DialogTitle>
        <DialogDescription className="text-base">
          You have {app?.version}. Download the new version, close Baruch, then install it over this
          one. Your settings stay.
        </DialogDescription>
        <div className="mt-2 flex justify-end gap-2">
          <Button variant="ghost" onClick={close}>
            Later
          </Button>
          <Button
            onClick={() => {
              openUrl(update.url)
                .then(close)
                .catch(() =>
                  toast.error("Could not open your browser", {
                    description: `Go to ${DOWNLOAD_SITE} to download it.`,
                  })
                )
            }}
          >
            <DownloadIcon className="size-4" />
            Download update
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  )
}
