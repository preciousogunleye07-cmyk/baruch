import { useState } from "react"
import { invoke } from "@tauri-apps/api/core"
import { CheckIcon, LoaderCircleIcon } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { VerseFinderSection } from "@/components/settings/verse-finder-section"
import { WhisperModels } from "@/components/settings/whisper-models"
import { CLOUD_SERVICES, cloudKey, type CloudServiceId } from "@/lib/cloud-services"
import { cn } from "@/lib/utils"
import { useSettingsStore } from "@/stores/settings-store"

type ServiceId = CloudServiceId | "deepgram"

// Not :has(), which macOS 11 does not understand.
const choiceClass = (chosen: boolean) =>
  cn(
    "flex cursor-pointer items-start gap-3 rounded-lg border p-4",
    chosen && "border-primary bg-primary/5"
  )

function KeyForm({ service }: { service: ServiceId }) {
  const { cloudKeys, setCloudKeys, deepgramApiKey, setDeepgramApiKey } = useSettingsStore()
  const [form, setForm] = useState(() =>
    service === "deepgram"
      ? { apiKey: deepgramApiKey ?? "", model: "", baseUrl: "" }
      : cloudKey(service, cloudKeys)
  )
  const [status, setStatus] = useState<"idle" | "checking" | "works" | "saved">("idle")
  const [error, setError] = useState<string | null>(null)

  const edit = (change: Partial<typeof form>) => {
    setForm({ ...form, ...change })
    setStatus("idle")
    setError(null)
  }

  const save = async () => {
    setError(null)
    if (service === "deepgram") {
      setDeepgramApiKey(form.apiKey.trim() || null)
      setStatus("saved")
      return
    }
    setCloudKeys({ ...cloudKeys, [service]: form })
    if (!form.apiKey.trim()) {
      setStatus("saved")
      return
    }
    setStatus("checking")
    try {
      await invoke("check_cloud_key", { ...form })
      setStatus("works")
    } catch (e) {
      setStatus("idle")
      setError(String(e))
    }
  }

  const site = service === "deepgram" ? "deepgram.com" : CLOUD_SERVICES[service].site

  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={(e) => {
        e.preventDefault()
        void save()
      }}
    >
      {service === "other" && (
        <label className="flex flex-col gap-1.5 text-sm">
          Service address
          <Input
            placeholder="https://api.example.com/v1"
            value={form.baseUrl}
            onChange={(e) => edit({ baseUrl: e.target.value })}
          />
        </label>
      )}
      <label className="flex flex-col gap-1.5 text-sm">
        API key
        <Input
          type="password"
          autoComplete="off"
          placeholder="Paste the key here"
          value={form.apiKey}
          onChange={(e) => edit({ apiKey: e.target.value })}
        />
      </label>
      {service !== "deepgram" && (
        <label className="flex flex-col gap-1.5 text-sm">
          Speech model
          <Input value={form.model} onChange={(e) => edit({ model: e.target.value })} />
        </label>
      )}
      <div className="flex items-center gap-3">
        <Button type="submit" disabled={status === "checking"}>
          {status === "checking" && <LoaderCircleIcon className="size-4 animate-spin" />}
          {service === "deepgram" ? "Save" : "Save and test"}
        </Button>
        {(status === "works" || status === "saved") && (
          <span className="flex items-center gap-1.5 text-sm">
            <CheckIcon className="size-4" />
            {status === "works" ? "Saved. The key works." : "Saved"}
          </span>
        )}
      </div>
      {error && <p className="text-sm text-destructive">Saved, but the test failed. {error}</p>}
      <p className="text-sm text-muted-foreground">
        {site
          ? `Get a key at ${site}. It is kept on this computer.`
          : "Works with services that offer an OpenAI-compatible speech endpoint. The key is kept on this computer."}
      </p>
    </form>
  )
}

export function ListeningSection() {
  const { sttProvider, setSttProvider, cloudService, setCloudService } = useSettingsStore()
  const choice =
    sttProvider === "browser" || sttProvider === "whisper" ? sttProvider : "key"
  const service: ServiceId = sttProvider === "deepgram" ? "deepgram" : cloudService

  const pickService = (id: ServiceId) => {
    if (id === "deepgram") return setSttProvider("deepgram")
    setCloudService(id)
    setSttProvider("cloud")
  }

  return (
    <div className="flex flex-col gap-5">
      <RadioGroup
        value={choice}
        onValueChange={(v) =>
          v === "key" ? pickService(cloudService) : setSttProvider(v as "browser" | "whisper")
        }
        className="gap-3"
      >
        <label className={choiceClass(choice === "browser")}>
          <RadioGroupItem value="browser" className="mt-0.5" />
          <span className="text-sm">
            <span className="block font-medium">Online with Chrome, no key</span>
            <span className="text-muted-foreground">
              Free, and light on your computer. Opens a Chrome tab that must stay open.
            </span>
          </span>
        </label>
        <label className={choiceClass(choice === "whisper")}>
          <RadioGroupItem value="whisper" className="mt-0.5" />
          <span className="text-sm">
            <span className="block font-medium">Offline, on this computer</span>
            <span className="text-muted-foreground">Free. Needs one download, then no internet.</span>
          </span>
        </label>
        <label className={choiceClass(choice === "key")}>
          <RadioGroupItem value="key" className="mt-0.5" />
          <span className="text-sm">
            <span className="block font-medium">Online, with your own API key</span>
            <span className="text-muted-foreground">
              For Deepgram, Groq, OpenAI and others. The service may charge you.
            </span>
          </span>
        </label>
      </RadioGroup>

      {choice === "browser" && (
        <p className="text-sm text-muted-foreground">
          Needs Google Chrome and the internet. Chrome uses the microphone chosen in its own
          settings and sends the sound to Google to turn it into words.
        </p>
      )}
      {choice === "whisper" && <WhisperModels />}
      {choice === "key" && (
        <>
          <div className="flex flex-col gap-1.5">
            <label htmlFor="listening-service" className="text-sm">
              Service
            </label>
            <Select value={service} onValueChange={(v) => pickService(v as ServiceId)}>
              <SelectTrigger id="listening-service" className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="deepgram">Deepgram (words appear as they are spoken)</SelectItem>
                {Object.entries(CLOUD_SERVICES).map(([id, s]) => (
                  <SelectItem key={id} value={id}>
                    {s.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
          <KeyForm key={service} service={service} />
        </>
      )}

      <VerseFinderSection />
    </div>
  )
}
