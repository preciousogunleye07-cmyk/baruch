import { useEffect, useRef } from "react"
import {
  ArrowDownIcon,
  ArrowLeftIcon,
  ArrowRightIcon,
  ArrowUpFromLineIcon,
  ArrowUpIcon,
  BanIcon,
  BlendIcon,
  DropletIcon,
  GaugeIcon,
  MoveRightIcon,
  PanelLeftOpenIcon,
  RabbitIcon,
  Rows3Icon,
  SparkleIcon,
  TurtleIcon,
  ZoomInIcon,
  type LucideIcon,
} from "lucide-react"
import { Button } from "@/components/ui/button"
import { Slider } from "@/components/ui/slider"
import { useBroadcastStore } from "@/stores/broadcast-store"
import { renderVerse } from "@/lib/verse-renderer"
import { preloadThemeImages, themeImageCache } from "@/lib/theme-image-cache"
import { SAMPLE_VERSE } from "@/lib/theme-migrations"
import { DIRECTED, enterTime, leaveTime, motionAt, type MotionStyle, type Transition } from "@/lib/verse-motion"
import type { BroadcastTheme } from "@/types/broadcast"

const STYLES: { type: MotionStyle; name: string; icon: LucideIcon }[] = [
  { type: "none", name: "Cut, no animation", icon: BanIcon },
  { type: "fade", name: "Fade", icon: BlendIcon },
  { type: "rise", name: "Rise", icon: ArrowUpFromLineIcon },
  { type: "slide", name: "Slide", icon: MoveRightIcon },
  { type: "scale", name: "Zoom", icon: ZoomInIcon },
  { type: "pop", name: "Pop", icon: SparkleIcon },
  { type: "blur", name: "Come into focus", icon: DropletIcon },
  { type: "wipe", name: "Wipe", icon: PanelLeftOpenIcon },
  { type: "lines", name: "Line by line", icon: Rows3Icon },
]

const DIRECTIONS: { value: Transition["direction"]; name: string; icon: LucideIcon }[] = [
  { value: "up", name: "Upwards", icon: ArrowUpIcon },
  { value: "down", name: "Downwards", icon: ArrowDownIcon },
  { value: "left", name: "To the left", icon: ArrowLeftIcon },
  { value: "right", name: "To the right", icon: ArrowRightIcon },
]

const SPEEDS: { ms: number; name: string; icon: LucideIcon }[] = [
  { ms: 300, name: "Fast", icon: RabbitIcon },
  { ms: 600, name: "Normal", icon: GaugeIcon },
  { ms: 1000, name: "Slow", icon: TurtleIcon },
]

/** The look playing over and over: arrive, stay, leave. */
function MotionPreview({ theme }: { theme: BroadcastTheme }) {
  const canvasRef = useRef<HTMLCanvasElement>(null)
  const themeRef = useRef(theme)
  useEffect(() => {
    themeRef.current = theme
    preloadThemeImages(theme, () => {})
  }, [theme])

  useEffect(() => {
    let frame = 0
    const start = performance.now()
    const loop = (now: number) => {
      const canvas = canvasRef.current
      const ctx = canvas?.getContext("2d")
      const t = themeRef.current
      if (canvas && ctx) {
        const w = canvas.clientWidth || 320
        const dpr = window.devicePixelRatio || 1
        const h = (w * t.resolution.height) / t.resolution.width
        if (canvas.width !== Math.round(w * dpr)) {
          canvas.width = Math.round(w * dpr)
          canvas.height = Math.round(h * dpr)
          canvas.style.height = `${h}px`
        }
        const inn = Math.max(enterTime(t.transition), 1)
        const out = Math.max(leaveTime(t.transition), 1)
        const hold = 1400
        const gap = 600
        const at = (now - start) % (inn + hold + out + gap)
        const { width, height } = t.resolution
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
        ctx.clearRect(0, 0, w, h)
        const scale = w / width
        const imageCache = themeImageCache()
        if (at < inn) renderVerse(ctx, t, SAMPLE_VERSE, { scale, imageCache, motion: motionAt(t.transition, at / inn, true, width, height) })
        else if (at < inn + hold) renderVerse(ctx, t, SAMPLE_VERSE, { scale, imageCache })
        else if (at < inn + hold + out)
          renderVerse(ctx, t, SAMPLE_VERSE, { scale, imageCache, motion: motionAt(t.transition, (at - inn - hold) / out, false, width, height) })
        else renderVerse(ctx, t, null, { scale, imageCache })
      }
      frame = requestAnimationFrame(loop)
    }
    frame = requestAnimationFrame(loop)
    return () => cancelAnimationFrame(frame)
  }, [])

  return (
    <canvas
      ref={canvasRef}
      aria-label="Preview of how verses appear"
      className="w-full rounded-md border border-border bg-[repeating-conic-gradient(#3f3f46_0_25%,#27272a_0_50%)] [background-size:16px_16px]"
    />
  )
}

function IconRow<T extends string | number>({
  items,
  value,
  onChange,
}: {
  items: { key: T; name: string; icon: LucideIcon }[]
  value: T
  onChange: (v: T) => void
}) {
  return (
    <div role="radiogroup" className="flex flex-wrap gap-1.5">
      {items.map(({ key, name, icon: Icon }) => {
        const on = key === value
        return (
          <Button
            key={String(key)}
            type="button"
            role="radio"
            aria-checked={on}
            aria-label={name}
            title={name}
            size="icon"
            variant={on ? "default" : "outline"}
            className={on ? "ring-2 ring-primary" : undefined}
            onClick={() => onChange(key)}
          >
            <Icon />
          </Button>
        )
      })}
    </div>
  )
}

export function MotionProperties() {
  const draftTheme = useBroadcastStore((s) => s.draftTheme)
  const update = useBroadcastStore((s) => s.updateDraftNested)
  if (!draftTheme) return null
  const t = draftTheme.transition
  const set = (change: Partial<Transition>) => update("transition", { ...t, ...change })
  const speed = SPEEDS.reduce((a, b) => (Math.abs(b.ms - t.duration) < Math.abs(a.ms - t.duration) ? b : a))

  return (
    <div className="flex flex-col gap-4">
      <MotionPreview theme={draftTheme} />
      <div className="flex flex-col gap-1.5">
        <label className="text-xs font-medium text-muted-foreground">How verses appear</label>
        <IconRow
          items={STYLES.map((s) => ({ key: s.type, name: s.name, icon: s.icon }))}
          value={t.type}
          onChange={(type) => set({ type })}
        />
        <p className="text-xs text-muted-foreground">{STYLES.find((s) => s.type === t.type)?.name}</p>
      </div>
      {DIRECTED.includes(t.type) && (
        <div className="flex flex-col gap-1.5">
          <label className="text-xs font-medium text-muted-foreground">Direction</label>
          <IconRow
            items={DIRECTIONS.map((d) => ({ key: d.value, name: d.name, icon: d.icon }))}
            value={t.direction}
            onChange={(direction) => set({ direction })}
          />
        </div>
      )}
      {t.type !== "none" && (
        <div className="flex flex-col gap-1.5">
          <div className="flex items-center justify-between">
            <label className="text-xs font-medium text-muted-foreground">Speed</label>
            <span className="text-xs tabular-nums text-muted-foreground">{(t.duration / 1000).toFixed(1)} s</span>
          </div>
          <IconRow
            items={SPEEDS.map((s) => ({ key: s.ms, name: s.name, icon: s.icon }))}
            value={speed.ms}
            onChange={(duration) => set({ duration })}
          />
          <Slider min={150} max={2000} step={50} value={[t.duration]} onValueChange={([duration]) => set({ duration })} />
        </div>
      )}
      <p className="text-xs text-muted-foreground">
        The old verse leaves the same way, twice as fast. The background stays still; only the words,
        their box and band move.
      </p>
    </div>
  )
}
