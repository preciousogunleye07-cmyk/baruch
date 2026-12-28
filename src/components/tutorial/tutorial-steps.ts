import type { Step } from "react-joyride"

const STEP_DEFAULTS = {
  skipBeacon: true,
} as const satisfies Partial<Step>

const step = (target: string, title: string, content: string, placement: Step["placement"]): Step => ({
  ...STEP_DEFAULTS,
  target,
  title,
  content,
  placement,
})

export const TUTORIAL_STEPS: Step[] = [
  step('[data-slot="transcript-panel"]', "Start here", "Click Start listening and the pastor’s words appear as he speaks.", "right"),
  step('[data-slot="live-output-panel"]', "What people see", "This is the screen. Show or hide it, and move to the previous or next verse.", "bottom"),
  step('[data-tour="mode"]', "Auto or Manual", "In Auto, verses go up as they’re heard. In Manual, nothing changes until you choose. Press M to switch.", "bottom"),
  step('[data-tour="quick-find"]', "If it misses a verse", "Search here. Type John 3 16, or a few words you remember, and press Enter to show it.", "bottom"),
  step('[data-slot="detections-panel"]', "Verses heard", "Click any verse here to put it back on screen.", "right"),
  step('[data-slot="search-panel"]', "The Bible", "Browse a chapter and click a verse to show it. Change the version at the top.", "left"),
  step('[data-slot="queue-panel"]', "Queue", "Line up verses before the service so they’re one click away.", "top"),
  step('[data-tour="broadcast"]', "Projector", "Choose which display shows the verses, or set up NDI.", "bottom"),
  step('[data-tour="theme"]', "Look", "Change the font, size, position and background.", "bottom"),
  step('[data-tour="settings"]', "Settings", "Choose your microphone, and how Baruch listens.", "bottom"),
]
