import { useRef, useEffect, useState, useCallback, memo } from "react"
import { onThemeFontsLoaded, renderVerse } from "@/lib/verse-renderer"
import { preloadThemeImages, themeImageCache } from "@/lib/theme-image-cache"
import { enterTime, leaveTime, motionAt } from "@/lib/verse-motion"
import type { BroadcastTheme, VerseRenderData } from "@/types"
import type { Motion } from "@/types/broadcast"
import { cn } from "@/lib/utils"
import { useBroadcastStore } from "@/stores/broadcast-store"

interface CanvasVerseProps {
  theme: BroadcastTheme
  verse: VerseRenderData | null
  className?: string
  /** Play the look's animation when the verse changes, as the projector does. */
  animate?: boolean
}

type Frame = { theme: BroadcastTheme; verse: VerseRenderData | null; motion?: Motion }

const words = (v: VerseRenderData | null) =>
  v ? `${v.reference}|${v.segments.map((s) => s.text).join(" ")}` : ""

export const CanvasVerse = memo(function CanvasVerse({
  theme,
  verse,
  className,
  animate = false,
}: CanvasVerseProps) {
  const containerRef = useRef<HTMLDivElement>(null)
  const canvasRef = useRef<HTMLCanvasElement>(null)
  const [containerWidth, setContainerWidth] = useState(0)
  // What is on the canvas right now, mid-animation included.
  const frameRef = useRef<Frame>({ theme, verse })
  const shownRef = useRef<Frame | null>(null)
  const playingRef = useRef(0)

  // Measure container width with ResizeObserver
  useEffect(() => {
    const container = containerRef.current
    if (!container) return

    const observer = new ResizeObserver((entries) => {
      const w = entries[0]?.contentRect.width ?? 0
      if (w > 0) setContainerWidth(w)
    })
    observer.observe(container)
    return () => observer.disconnect()
  }, [])

  const paint = useCallback(() => {
    const canvas = canvasRef.current
    if (!canvas || containerWidth === 0) return
    const ctx = canvas.getContext("2d")
    if (!ctx) return
    const frame = frameRef.current

    const dpr = window.devicePixelRatio || 1
    const aspectRatio = frame.theme.resolution.width / frame.theme.resolution.height
    const displayW = containerWidth
    const displayH = displayW / aspectRatio

    canvas.width = displayW * dpr
    canvas.height = displayH * dpr
    canvas.style.width = `${displayW}px`
    canvas.style.height = `${displayH}px`

    ctx.scale(dpr, dpr)
    const scale = displayW / frame.theme.resolution.width
    renderVerse(ctx, frame.theme, frame.verse, {
      scale,
      imageCache: themeImageCache(),
      motion: frame.motion,
    })
  }, [containerWidth])

  // A new verse or look: animate between them if asked, else show it at once.
  useEffect(() => {
    const next: Frame = { theme, verse }
    const prev = shownRef.current
    shownRef.current = next
    const run = ++playingRef.current
    const out = animate && prev?.verse ? leaveTime(prev.theme.transition) : 0
    const inn = animate && verse ? enterTime(theme.transition) : 0
    if (!animate || words(prev?.verse ?? null) === words(verse) || out + inn === 0) {
      frameRef.current = next
      paint()
      return
    }
    const start = performance.now()
    const step = (now: number) => {
      if (run !== playingRef.current) return
      const t = now - start
      const { width, height } = theme.resolution
      if (t < out && prev) {
        frameRef.current = { ...prev, motion: motionAt(prev.theme.transition, t / out, false, width, height) }
      } else if (t < out + inn) {
        frameRef.current = { ...next, motion: motionAt(theme.transition, (t - out) / inn, true, width, height) }
      } else {
        frameRef.current = next
        paint()
        return
      }
      paint()
      requestAnimationFrame(step)
    }
    requestAnimationFrame(step)
  }, [theme, verse, animate, paint])

  useEffect(() => () => void ++playingRef.current, [])

  // Preload every image the theme uses so the renderer finds them in the cache.
  const churchLogo = useBroadcastStore((s) => s.churchLogo)
  useEffect(() => {
    preloadThemeImages(theme, paint)
    paint()
  }, [theme, paint, churchLogo])

  // Redraw once theme webfonts load so early frames drawn against fallback
  // font metrics are corrected.
  useEffect(() => onThemeFontsLoaded(() => paint()), [paint])

  return (
    <div ref={containerRef} className={cn("w-full", className)}>
      <canvas ref={canvasRef} className="w-full rounded-md" />
    </div>
  )
})
