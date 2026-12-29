import { useCallback } from "react"
import { invoke } from "@tauri-apps/api/core"
import { toast } from "sonner"
import { switchVersionByVoice } from "@/lib/voice-version"
import { useAudioStore } from "@/stores/audio-store"
import { useDetectionStore } from "@/stores/detection-store"
import { useSettingsStore } from "@/stores/settings-store"
import { useTranscriptStore } from "@/stores/transcript-store"
import { listeningArgs, missingKeyFor } from "@/lib/cloud-services"
import { openSettings } from "@/lib/settings-dialog"
import { mark } from "@/lib/latency-marks"
import type { DetectionResult } from "@/types"
import { useTauriEvent } from "./use-tauri-event"

interface TranscriptPartialPayload {
  text: string
  is_final: boolean
  confidence: number
}

interface UseTranscriptionOptions {
  /**
   * Called when `start_transcription` fails because the user picked an
   * online service but hasn't set an API key. Panels typically react by
   * opening a key-prompt dialog instead of showing the default toast.
   */
  onMissingApiKey?: () => void
}

const NOT_RUNNING_ERROR = "Transcription is not running"

export const transcriptionActions = {
  async start(onMissingApiKey?: () => void): Promise<void> {
    const transcript = useTranscriptStore.getState()
    transcript.setConnectionStatus("connecting")

    const settings = useSettingsStore.getState()
    try {
      await invoke("start_transcription", {
        ...listeningArgs(settings),
        geminiKey: settings.geminiApiKey,
        deviceId: settings.audioDeviceId,
        gain: settings.gain,
      })
      transcript.setTranscribing(true)
    } catch (e) {
      const msg = String(e)
      transcript.setConnectionStatus("error")
      if (msg.includes("API key") && missingKeyFor(settings) && onMissingApiKey) {
        onMissingApiKey()
      } else {
        toast.error("Could not start transcription", { description: msg })
      }
    }
  },

  async stop(): Promise<void> {
    const transcript = useTranscriptStore.getState()
    try {
      await invoke("stop_transcription")
    } catch (e) {
      if (String(e) !== NOT_RUNNING_ERROR) {
        toast.error("Could not stop transcription", { description: String(e) })
      }
    }
    transcript.setTranscribing(false)
    transcript.setPartial("")
    transcript.setFinderPaused(null)
    transcript.setMediaCalled(false)
    transcript.setConnectionStatus("disconnected")
  },
}

export function useTranscription(options?: UseTranscriptionOptions) {
  const segments = useTranscriptStore((s) => s.segments)
  const isTranscribing = useTranscriptStore((s) => s.isTranscribing)
  const connectionStatus = useTranscriptStore((s) => s.connectionStatus)

  // STT lifecycle events
  useTauriEvent("stt_connected", () => {
    useTranscriptStore.getState().setConnectionStatus("connected")
  })
  useTauriEvent("stt_disconnected", () => {
    useTranscriptStore.getState().setConnectionStatus("disconnected")
  })
  useTauriEvent<string>("stt_error", (msg) => {
    useTranscriptStore.getState().setConnectionStatus("error")
    toast.error("Listening stopped working", { description: msg, id: "stt-error" })
  })

  useTauriEvent<string>("finder_problem", (message) => {
    toast.warning("Finding unnamed verses has paused", {
      id: "finder-problem",
      description: `${message} Verses said by name still work.`,
    })
  })

  useTauriEvent<string | null>("finder_status", (reason) => {
    useTranscriptStore.getState().setFinderPaused(reason)
  })
  useTauriEvent<string | null>("voice_version", (abbreviation) => {
    switchVersionByVoice(abbreviation)
  })
  useTauriEvent("media_called", () => {
    useTranscriptStore.getState().setMediaCalled(true)
  })
  useTauriEvent<DetectionResult[]>("verse_choices", (choices) => {
    useDetectionStore.getState().setChoices(choices)
  })

  useTauriEvent("stt_behind", () => {
    toast.warning("This computer can’t keep up", {
      id: "stt-behind",
      description: "Use a faster offline version, or listen online with Chrome.",
      duration: 12_000,
      action: { label: "Change", onClick: () => openSettings("speech") },
    })
  })

  // Audio source lifecycle: when the OS device disappears (mic unplugged,
  // headset disconnects, app loses access) the watchdog in the Rust fanout
  // thread emits `audio_source_lost`, then `audio_source_recovered` once it
  // sees the device return. The STT provider stays alive across the gap.
  useTauriEvent("audio_source_lost", () => {
    useAudioStore.getState().setSourceLost(true)
    toast.warning("Audio source disconnected", {
      description: "Waiting for the device to come back…",
      id: "audio-source-status",
    })
  })
  useTauriEvent("audio_source_recovered", () => {
    useAudioStore.getState().setSourceLost(false)
    toast.success("Audio source reconnected", {
      id: "audio-source-status",
    })
  })

  useTauriEvent<TranscriptPartialPayload>("transcript_partial", (payload) => {
    mark(`transcript_partial received "${payload.text.slice(0, 30)}"`)
    useTranscriptStore.getState().setPartial(payload.text)
  })

  useTauriEvent<TranscriptPartialPayload>("transcript_final", (payload) => {
    mark(`transcript_final received "${payload.text.slice(0, 30)}"`)
    useTranscriptStore.getState().addSegment({
      id: crypto.randomUUID(),
      text: payload.text,
      is_final: true,
      confidence: payload.confidence,
      words: [],
      timestamp: Date.now(),
    })
  })

  const onMissingApiKey = options?.onMissingApiKey

  const startTranscription = useCallback(
    () => transcriptionActions.start(onMissingApiKey),
    [onMissingApiKey]
  )

  return {
    segments,
    isTranscribing,
    connectionStatus,
    startTranscription,
    stopTranscription: transcriptionActions.stop,
  }
}
