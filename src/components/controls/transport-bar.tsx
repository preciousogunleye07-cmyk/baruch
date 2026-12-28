import { useState } from "react"
import {
  HandIcon,
  MonitorUpIcon,
  MoonIcon,
  PaletteIcon,
  SearchIcon,
  SunIcon,
  WandSparklesIcon,
} from "lucide-react"
import { Button } from "@/components/ui/button"
import { SettingsDialog } from "@/components/settings-dialog"
import { ThemeDesigner } from "@/components/broadcast/theme-designer"
import { BroadcastOutputsDialog } from "@/components/broadcast/broadcast-outputs-dialog"
import { useQuickFindStore } from "@/components/operator/quick-find"
import { UpdateButton } from "@/components/operator/update-prompt"
import { useBroadcastStore } from "@/stores"
import { useTheme } from "@/components/theme-provider"
import { cn } from "@/lib/utils"

const isMac = /Mac/.test(navigator.userAgent)

function ModeSwitch() {
  const autoLive = useBroadcastStore((s) => s.autoLive)
  const setAutoLive = useBroadcastStore((s) => s.setAutoLive)
  const modes = [
    {
      auto: true,
      label: "Auto",
      icon: WandSparklesIcon,
      title: "Verses Baruch hears go straight to the screen (M)",
    },
    {
      auto: false,
      label: "Manual",
      icon: HandIcon,
      title: "Nothing changes until you choose a verse (M)",
    },
  ]
  return (
    <div
      role="radiogroup"
      aria-label="Who chooses the verse"
      data-tour="mode"
      className="flex rounded-lg bg-muted p-1"
    >
      {modes.map(({ auto, label, icon: Icon, title }) => (
        <button
          key={label}
          role="radio"
          aria-checked={autoLive === auto}
          title={title}
          onClick={() => setAutoLive(auto)}
          className={cn(
            "flex h-8 items-center gap-2 rounded-md px-3 text-sm font-medium transition-colors",
            autoLive === auto
              ? "bg-primary text-primary-foreground"
              : "text-muted-foreground hover:text-foreground"
          )}
        >
          <Icon className="size-4" />
          {label}
        </button>
      ))}
    </div>
  )
}

export function TransportBar() {
  const { theme, setTheme } = useTheme()
  const [broadcastOpen, setBroadcastOpen] = useState(false)

  return (
    <header
      data-slot="transport-bar"
      className="flex h-15 shrink-0 items-center gap-3 border-b border-border bg-card px-4"
    >
      <span className="text-lg font-semibold">Baruch</span>
      <ModeSwitch />

      <button
        data-tour="quick-find"
        onClick={() => useQuickFindStore.getState().setOpen(true)}
        className="mx-auto flex h-10 w-full max-w-md min-w-0 items-center gap-2.5 rounded-lg border border-input bg-background px-3 text-left text-sm text-muted-foreground transition-colors hover:border-ring hover:text-foreground"
      >
        <SearchIcon className="size-4 shrink-0" />
        <span className="min-w-0 flex-1 truncate">Find a verse</span>
        <kbd className="shrink-0 font-sans text-xs">
          {isMac ? "⌘ K" : "Ctrl K"}
        </kbd>
      </button>

      <div className="flex shrink-0 items-center gap-1">
        <UpdateButton />
        <Button
          variant="outline"
          data-tour="broadcast"
          onClick={() => setBroadcastOpen(true)}
        >
          <MonitorUpIcon className="size-4" />
          Projector
        </Button>
        <Button
          variant="ghost"
          size="icon"
          aria-label="Change how verses look"
          title="Change how verses look"
          data-tour="theme"
          onClick={() => useBroadcastStore.getState().setDesignerOpen(true)}
        >
          <PaletteIcon className="size-4.5" />
        </Button>
        <Button
          variant="ghost"
          size="icon"
          aria-label="Light or dark"
          title="Light or dark"
          onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
        >
          {theme === "dark" ? (
            <SunIcon className="size-4.5" />
          ) : (
            <MoonIcon className="size-4.5" />
          )}
        </Button>
        <SettingsDialog />
      </div>
      <BroadcastOutputsDialog open={broadcastOpen} onOpenChange={setBroadcastOpen} />
      <ThemeDesigner />
    </header>
  )
}
