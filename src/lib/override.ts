import { create } from "zustand"
import { useQuickFindStore } from "@/components/operator/quick-find"
import { useBroadcastStore } from "@/stores/broadcast-store"

/**
 * The media team takes over (the O key): Baruch keeps listening but stops
 * changing the screen until they press Continue, then goes back to how it was.
 */
interface OverrideState {
  on: boolean
  wasAuto: boolean
}

export const useOverrideStore = create<OverrideState>(() => ({ on: false, wasAuto: false }))

export function takeOver() {
  if (useOverrideStore.getState().on) return
  const broadcast = useBroadcastStore.getState()
  useOverrideStore.setState({ on: true, wasAuto: broadcast.autoLive })
  broadcast.setAutoLive(false)
  useQuickFindStore.getState().setOpen(true)
}

export function giveBack() {
  const { on, wasAuto } = useOverrideStore.getState()
  if (!on) return
  useOverrideStore.setState({ on: false })
  useBroadcastStore.getState().setAutoLive(wasAuto)
}

export function toggleOverride() {
  if (useOverrideStore.getState().on) giveBack()
  else takeOver()
}
