import goldLineBand from "@/assets/lower-thirds/gold-line.png?inline"
import glassBand from "@/assets/lower-thirds/glass.png?inline"
import ribbonBand from "@/assets/lower-thirds/ribbon.png?inline"
import lightBand from "@/assets/lower-thirds/light.png?inline"
import royalBand from "@/assets/lower-thirds/royal.png?inline"
import softFadeBand from "@/assets/lower-thirds/soft-fade.png?inline"
import type { BroadcastTheme, ThemeImageFill } from "@/types/broadcast"

const baseTheme: Omit<BroadcastTheme, "id" | "name" | "background" | "verseText" | "reference" | "layout" | "transition" | "textBox"> = {
  builtin: true,
  pinned: false,
  createdAt: 0,
  updatedAt: 0,
  resolution: { width: 1920, height: 1080 },
  verseNumbers: {
    visible: true,
    fontSize: 14,
    color: "#ffffff",
    superscript: true,
  },
}

const CLASSIC_DARK: BroadcastTheme = {
  ...baseTheme,
  id: "builtin-classic-dark",
  name: "Classic Dark",
  background: {
    type: "gradient",
    color: "#1a1a3e",
    gradient: {
      type: "radial",
      angle: 0,
      stops: [
        { color: "#1a1a3e", position: 0 },
        { color: "#0a0a1a", position: 100 },
      ],
    },
    image: null,
  },
  textBox: {
    enabled: false,
    color: "#000000",
    opacity: 0,
    borderRadius: 0,
    padding: 0,
    image: null,
  },
  verseText: {
    fontFamily: "Source Serif 4 Variable",
    fontSize: 72,
    fontWeight: 400,
    color: "#ffffff",
    horizontalAlign: "center",
    verticalAlign: "middle",
    textTransform: "none",
    textDecoration: "none",
    lineHeight: 1.5,
    letterSpacing: 0,
    shadow: null,
    outline: null,
  },
  verseNumbers: {
    visible: true,
    fontSize: 20,
    color: "#d4a574",
    superscript: true,
  },
  reference: {
    fontFamily: "Geist Variable",
    fontSize: 48,
    fontWeight: 500,
    color: "#d4a574",
    horizontalAlign: "center",
    verticalAlign: "middle",
    textTransform: "none",
    textDecoration: "none",
    uppercase: true,
    letterSpacing: 2,
    position: "above",
  },
  layout: {
    anchor: "center",
    offsetX: 0,
    offsetY: 0,
    padding: { top: 60, right: 80, bottom: 60, left: 80 },
    textAlign: "center",
    backgroundWidth: 100,
    backgroundHeight: 100,
    textAreaWidth: 80,
    textAreaHeight: 80,
    referenceGap: 32,
  },
  transition: {
    type: "fade",
    duration: 500,
    easing: "ease-in-out",
    direction: "up",
  },
}

const MODERN_LIGHT: BroadcastTheme = {
  ...baseTheme,
  id: "builtin-modern-light",
  name: "Modern Light",
  background: {
    type: "solid",
    color: "#f5f5f0",
    gradient: null,
    image: null,
  },
  textBox: {
    enabled: false,
    color: "#000000",
    opacity: 0,
    borderRadius: 0,
    padding: 0,
    image: null,
  },
  verseText: {
    fontFamily: "Geist Variable",
    fontSize: 68,
    fontWeight: 400,
    color: "#1a1a1a",
    horizontalAlign: "left",
    verticalAlign: "middle",
    textTransform: "none",
    textDecoration: "none",
    lineHeight: 1.6,
    letterSpacing: 0,
    shadow: null,
    outline: null,
  },
  verseNumbers: {
    visible: true,
    fontSize: 18,
    color: "#666666",
    superscript: true,
  },
  reference: {
    fontFamily: "Geist Variable",
    fontSize: 45,
    fontWeight: 500,
    color: "#666666",
    horizontalAlign: "left",
    verticalAlign: "middle",
    textTransform: "none",
    textDecoration: "none",
    uppercase: false,
    letterSpacing: 0,
    position: "above",
  },
  layout: {
    anchor: "center",
    offsetX: 0,
    offsetY: 0,
    padding: { top: 60, right: 80, bottom: 60, left: 80 },
    textAlign: "left",
    backgroundWidth: 100,
    backgroundHeight: 100,
    textAreaWidth: 80,
    textAreaHeight: 80,
    referenceGap: 30,
  },
  transition: {
    type: "slide",
    duration: 400,
    easing: "ease-out",
    direction: "up",
  },
}

// Lower third: transparent background for NDI keying, a text band across the
// bottom, reference top-left with the verse text underneath it.
const PLAIN_LOWER_THIRDS: BroadcastTheme = {
  ...baseTheme,
  // Id keeps its original spelling on purpose — it is persisted in every
  // output's themeId and in user themes derived from it, so renaming it would
  // orphan existing selections. Only the display name changed.
  id: "builtin-broadcast-overlay",
  name: "Lower Thirds",
  background: {
    type: "transparent",
    color: "transparent",
    gradient: null,
    image: null,
  },
  // The container: the band the reference and verse both live in. Swap its
  // colour for an image in the designer to use band artwork.
  textBox: {
    enabled: true,
    color: "#000000",
    opacity: 0.7,
    borderRadius: 12,
    padding: 24,
    image: null,
  },
  verseText: {
    fontFamily: "Geist Variable",
    fontSize: 64,
    fontWeight: 500,
    color: "#ffffff",
    horizontalAlign: "left",
    verticalAlign: "top",
    textTransform: "none",
    textDecoration: "none",
    lineHeight: 1.5,
    letterSpacing: 0,
    shadow: { color: "rgba(0,0,0,0.8)", blur: 8, x: 0, y: 2 },
    outline: null,
  },
  verseNumbers: {
    visible: true,
    fontSize: 18,
    color: "#fbbf24",
    superscript: true,
  },
  reference: {
    fontFamily: "Geist Variable",
    fontSize: 36,
    fontWeight: 600,
    color: "#fbbf24",
    horizontalAlign: "left",
    verticalAlign: "top",
    textTransform: "none",
    textDecoration: "none",
    uppercase: false,
    letterSpacing: 1,
    position: "above",
  },
  layout: {
    anchor: "bottom-center",
    offsetX: 0,
    offsetY: 0,
    padding: { top: 40, right: 60, bottom: 40, left: 60 },
    textAlign: "left",
    backgroundWidth: 100,
    backgroundHeight: 100,
    // Full-bleed: a lower third spans the frame, so no side margins.
    textAreaWidth: 100,
    // Bottom-anchored, so shrinking this lowers the band's top edge and
    // leaves it sitting on the bottom of the frame.
    textAreaHeight: 32,
    referenceGap: 24,
  },
  transition: {
    type: "fade",
    duration: 300,
    easing: "ease-in-out",
    direction: "up",
  },
}

// Free-positioning example: reference in a top-left banner, verse block
// detached below it (the layout requested in issue #100).
const BANNER_SPLIT: BroadcastTheme = {
  ...baseTheme,
  id: "builtin-banner-split",
  name: "Banner Split",
  background: {
    type: "solid",
    color: "#312e81",
    gradient: null,
    image: null,
  },
  textBox: {
    enabled: false,
    color: "#000000",
    opacity: 0,
    borderRadius: 0,
    padding: 0,
    image: null,
  },
  verseText: {
    fontFamily: "Geist Variable",
    fontSize: 72,
    fontWeight: 600,
    color: "#ffffff",
    horizontalAlign: "left",
    verticalAlign: "middle",
    textTransform: "none",
    textDecoration: "none",
    lineHeight: 1.4,
    letterSpacing: 0,
    shadow: null,
    outline: null,
  },
  verseNumbers: {
    visible: true,
    fontSize: 32,
    color: "#fde047",
    superscript: true,
  },
  reference: {
    fontFamily: "Geist Variable",
    fontSize: 40,
    fontWeight: 600,
    color: "#ffffff",
    horizontalAlign: "left",
    verticalAlign: "middle",
    textTransform: "none",
    textDecoration: "none",
    uppercase: true,
    letterSpacing: 1,
    position: "above",
  },
  layout: {
    anchor: "center",
    offsetX: 0,
    offsetY: 0,
    padding: { top: 0, right: 0, bottom: 0, left: 0 },
    textAlign: "left",
    backgroundWidth: 100,
    backgroundHeight: 100,
    textAreaWidth: 90,
    textAreaHeight: 80,
    mode: "free",
    referenceBox: { x: 5, y: 4, width: 55, height: 9 },
    verseBox: { x: 5, y: 22, width: 62, height: 55 },
  },
  transition: {
    type: "fade",
    duration: 400,
    easing: "ease-in-out",
    direction: "up",
  },
}

// Lower-third templates. All see-through behind, for OBS and NDI, and each
// with a place for the church logo. The bands are drawn pictures, made by
// scripts/make-lower-thirds.py, kept inside the app so OBS gets them too.
const lowerThird = (
  id: string,
  name: string,
  change: (t: BroadcastTheme) => Partial<BroadcastTheme>
): BroadcastTheme => ({ ...PLAIN_LOWER_THIRDS, id: `builtin-lt-${id}`, name, ...change(PLAIN_LOWER_THIRDS) })

const band = (url: string): ThemeImageFill => ({ url, fit: "stretch", blur: 0, brightness: 100, tint: null })
const bandBox = (url: string, padding: number, borderRadius = 0) => ({
  enabled: true,
  color: "#000000",
  opacity: 1,
  borderRadius,
  padding,
  image: band(url),
})
const inset = { top: 24, right: 24, bottom: 24, left: 24 }

const LT_GOLD_LINE = lowerThird("gold-line", "Lower third · Gold line", (t) => ({
  textBox: bandBox(goldLineBand, 40),
  verseText: { ...t.verseText, color: "#fdf8ec", shadow: null },
  verseNumbers: { ...t.verseNumbers, color: "#e8b34b" },
  reference: { ...t.reference, color: "#e8b34b", textTransform: "uppercase", letterSpacing: 4, fontSize: 30 },
  layout: { ...t.layout, padding: { top: 70, right: 80, bottom: 30, left: 100 } },
  logo: { visible: true, position: "band-right", size: 12, opacity: 1 },
  transition: { type: "wipe", duration: 700, easing: "ease-out", direction: "right" },
}))

// The look every lower third starts with. It keeps the first lower third's id,
// which outputs and saved looks still point at.
const LOWER_THIRDS: BroadcastTheme = {
  ...LT_GOLD_LINE,
  id: "builtin-broadcast-overlay",
  name: "Lower third · Gold line",
}

const LT_GLASS = lowerThird("glass", "Lower third · Glass", (t) => ({
  textBox: bandBox(glassBand, 32, 30),
  reference: { ...t.reference, color: "#bfdbfe", letterSpacing: 2 },
  layout: { ...t.layout, textAreaWidth: 92, textAreaHeight: 30, offsetY: -40, padding: inset },
  logo: { visible: true, position: "band-left", size: 10, opacity: 1 },
  transition: { type: "blur", duration: 600, easing: "ease-out", direction: "up" },
}))

const LT_RIBBON = lowerThird("ribbon", "Lower third · Ribbon", (t) => ({
  textBox: bandBox(ribbonBand, 30),
  reference: { ...t.reference, color: "#1c1917", fontWeight: 700, textTransform: "uppercase", letterSpacing: 2, fontSize: 30 },
  verseText: { ...t.verseText, color: "#ffffff", fontSize: 56 },
  layout: { ...t.layout, padding: { top: 2, right: 240, bottom: 24, left: 40 }, referenceGap: 34 },
  logo: { visible: true, position: "top-right", size: 9, opacity: 0.95 },
  transition: { type: "slide", duration: 600, easing: "ease-out", direction: "right" },
}))

const LT_LIGHT = lowerThird("light", "Lower third · Light", (t) => ({
  textBox: bandBox(lightBand, 32, 20),
  verseText: { ...t.verseText, color: "#1c1917", shadow: null },
  verseNumbers: { ...t.verseNumbers, color: "#b45309" },
  reference: { ...t.reference, color: "#b45309", letterSpacing: 2 },
  layout: { ...t.layout, textAreaWidth: 92, textAreaHeight: 30, offsetY: -40, padding: { ...inset, left: 40 } },
  logo: { visible: true, position: "band-right", size: 10, opacity: 1 },
  transition: { type: "rise", duration: 500, easing: "ease-out", direction: "up" },
}))

const LT_ROYAL = lowerThird("royal", "Lower third · Royal", (t) => ({
  textBox: bandBox(royalBand, 36),
  verseText: { ...t.verseText, color: "#ffffff" },
  verseNumbers: { ...t.verseNumbers, color: "#f6d28b" },
  reference: { ...t.reference, color: "#f6d28b", textTransform: "uppercase", letterSpacing: 4, fontSize: 30 },
  layout: { ...t.layout, padding: { top: 60, right: 300, bottom: 30, left: 60 } },
  logo: { visible: true, position: "band-left", size: 12, opacity: 1 },
  transition: { type: "lines", duration: 1000, easing: "ease-out", direction: "down" },
}))

const LT_SOFT = lowerThird("soft", "Lower third · Soft fade", (t) => ({
  textBox: bandBox(softFadeBand, 36),
  verseText: { ...t.verseText, fontWeight: 600, shadow: { color: "rgba(0,0,0,0.7)", blur: 14, x: 0, y: 2 } },
  reference: { ...t.reference, color: "#ffffff", fontSize: 30, textTransform: "uppercase", letterSpacing: 4 },
  layout: { ...t.layout, padding: { top: 90, right: 120, bottom: 30, left: 120 } },
  logo: { visible: true, position: "band-left", size: 11, opacity: 1 },
  transition: { type: "fade", duration: 600, easing: "ease-out", direction: "up" },
}))

const LT_CLEAN = lowerThird("clean", "Lower third · Words only", (t) => ({
  textBox: { ...t.textBox, enabled: false },
  verseText: {
    ...t.verseText,
    fontWeight: 600,
    shadow: { color: "rgba(0,0,0,0.85)", blur: 18, x: 0, y: 3 },
    outline: { color: "#000000", width: 2 },
  },
  reference: { ...t.reference, color: "#ffffff", fontSize: 30, textTransform: "uppercase", letterSpacing: 4 },
  logo: { visible: true, position: "band-left", size: 12, opacity: 1 },
  transition: { type: "rise", duration: 600, easing: "ease-out", direction: "up" },
}))

const PLAIN_LOWER_THIRDS_LIST: BroadcastTheme = {
  ...PLAIN_LOWER_THIRDS,
  id: "builtin-lt-plain",
  name: "Lower third · Plain box",
}

export const BUILTIN_THEMES: BroadcastTheme[] = [
  CLASSIC_DARK,
  MODERN_LIGHT,
  LOWER_THIRDS,
  LT_RIBBON,
  LT_GLASS,
  LT_LIGHT,
  LT_ROYAL,
  LT_SOFT,
  LT_CLEAN,
  PLAIN_LOWER_THIRDS_LIST,
  BANNER_SPLIT,
]

export { CLASSIC_DARK, LOWER_THIRDS }
