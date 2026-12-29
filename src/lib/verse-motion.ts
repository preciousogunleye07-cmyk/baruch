import type { BroadcastTheme, Motion } from "@/types/broadcast"

export type Transition = BroadcastTheme["transition"]
export type MotionStyle = Transition["type"]

/** Gentle start and finish; `pop` overshoots a little before settling. */
const easeOut = (p: number) => 1 - Math.pow(1 - p, 3)
const easeIn = (p: number) => p * p * p
const easeOutBack = (p: number) => 1 + 2.2 * Math.pow(p - 1, 3) + 1.2 * Math.pow(p - 1, 2)

/** Styles that move one way or another, so the direction matters. */
export const DIRECTED: MotionStyle[] = ["slide", "rise", "wipe"]

/**
 * How far the words are along their entrance: `shown` runs from 0 (not yet
 * there) to 1 (fully in place). Leaving runs the same way backwards, faster.
 */
export function motionAt(t: Transition, progress: number, entering: boolean, width: number, height: number): Motion {
  const p = Math.min(1, Math.max(0, progress))
  const v = entering ? (t.type === "pop" ? easeOutBack(p) : easeOut(p)) : 1 - easeIn(p)
  const shown = Math.min(1, Math.max(0, v))
  const still: Motion = { opacity: 1, dx: 0, dy: 0, scale: 1, blur: 0 }
  const towards = (distance: number) => {
    const d = (1 - v) * distance
    switch (t.direction) {
      case "up":
        return { dx: 0, dy: d }
      case "down":
        return { dx: 0, dy: -d }
      case "left":
        return { dx: d, dy: 0 }
      default:
        return { dx: -d, dy: 0 }
    }
  }
  switch (t.type) {
    case "none":
      return { ...still, opacity: shown >= 0.5 ? 1 : 0 }
    case "fade":
      return { ...still, opacity: shown }
    case "rise":
      return { ...still, opacity: shown, ...towards(height * 0.06) }
    case "slide":
      return { ...still, opacity: Math.min(1, shown * 1.6), ...towards(width * 0.3) }
    case "scale":
      return { ...still, opacity: shown, scale: 0.85 + 0.15 * shown }
    case "pop":
      return { ...still, opacity: Math.min(1, shown * 2), scale: 0.6 + 0.4 * v }
    case "blur":
      return { ...still, opacity: shown, blur: (1 - shown) * 24, scale: 1.04 - 0.04 * shown }
    case "wipe": {
      const edge = shown
      const clip =
        t.direction === "left"
          ? { x0: 1 - edge, y0: 0, x1: 1, y1: 1 }
          : t.direction === "up"
            ? { x0: 0, y0: 1 - edge, x1: 1, y1: 1 }
            : t.direction === "down"
              ? { x0: 0, y0: 0, x1: 1, y1: edge }
              : { x0: 0, y0: 0, x1: edge, y1: 1 }
      return { ...still, clip }
    }
    case "lines":
      // Read like a page: the words appear from the top line down.
      return { ...still, opacity: Math.min(1, shown * 3), clip: { x0: 0, y0: 0, x1: 1, y1: shown } }
  }
}

/** Leaving takes half as long as arriving, so the next verse is not kept waiting. */
export const leaveTime = (t: Transition) => (t.type === "none" ? 0 : t.duration * 0.5)
export const enterTime = (t: Transition) => (t.type === "none" ? 0 : t.duration)
