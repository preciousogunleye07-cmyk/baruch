import type { useSettingsStore } from "@/stores/settings-store"

export type CloudServiceId = "groq" | "openai" | "mistral" | "other"

/** What the operator typed for one online service. */
export interface CloudKey {
  apiKey: string
  model: string
  baseUrl: string
}

/** Online services that share OpenAI's way of turning speech into text. */
export const CLOUD_SERVICES: Record<
  CloudServiceId,
  { name: string; site: string; model: string; baseUrl: string }
> = {
  groq: {
    name: "Groq",
    site: "console.groq.com",
    model: "whisper-large-v3-turbo",
    baseUrl: "https://api.groq.com/openai/v1",
  },
  openai: {
    name: "OpenAI",
    site: "platform.openai.com",
    model: "gpt-4o-mini-transcribe",
    baseUrl: "https://api.openai.com/v1",
  },
  mistral: {
    name: "Mistral",
    site: "console.mistral.ai",
    model: "voxtral-mini-latest",
    baseUrl: "https://api.mistral.ai/v1",
  },
  other: { name: "Another service", site: "", model: "", baseUrl: "" },
}

export function cloudKey(
  service: CloudServiceId,
  keys: Partial<Record<CloudServiceId, CloudKey>>
): CloudKey {
  const { model, baseUrl } = CLOUD_SERVICES[service]
  return keys[service] ?? { apiKey: "", model, baseUrl }
}

type Settings = ReturnType<typeof useSettingsStore.getState>

/** The online service that still needs a key, or null when ready to listen. */
export function missingKeyFor(s: Settings): string | null {
  if (s.sttProvider === "deepgram") return s.deepgramApiKey ? null : "Deepgram"
  if (s.sttProvider !== "cloud") return null
  return cloudKey(s.cloudService, s.cloudKeys).apiKey
    ? null
    : CLOUD_SERVICES[s.cloudService].name
}

/** The part of `start_transcription` that says who does the listening. */
export function listeningArgs(s: Settings) {
  if (s.sttProvider === "cloud") {
    return { provider: "cloud", ...cloudKey(s.cloudService, s.cloudKeys) }
  }
  return {
    provider: s.sttProvider,
    apiKey: s.sttProvider === "deepgram" ? (s.deepgramApiKey ?? "") : "",
  }
}
