import type { BroadcastTheme } from "@/types/broadcast"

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
const LOWER_THIRDS: BroadcastTheme = {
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
// with a place for the church logo.
const lowerThird = (
  id: string,
  name: string,
  change: (t: BroadcastTheme) => Partial<BroadcastTheme>
): BroadcastTheme => ({ ...LOWER_THIRDS, id: `builtin-lt-${id}`, name, ...change(LOWER_THIRDS) })

const noSurface = { enabled: false, color: "#000000", opacity: 1, borderRadius: 0, padding: 0, image: null }

const LT_CLEAN = lowerThird("clean", "Lower third · Clean", (t) => ({
  textBox: { ...t.textBox, enabled: false },
  verseText: {
    ...t.verseText,
    fontWeight: 600,
    shadow: { color: "rgba(0,0,0,0.85)", blur: 18, x: 0, y: 3 },
    outline: { color: "#000000", width: 2 },
    surface: noSurface,
  },
  reference: { ...t.reference, color: "#ffffff", fontSize: 30, textTransform: "uppercase", letterSpacing: 4, surface: noSurface },
  logo: { visible: true, position: "band-left", size: 12, opacity: 1 },
  transition: { type: "rise", duration: 600, easing: "ease-out", direction: "up" },
}))

const LT_GLASS = lowerThird("glass", "Lower third · Glass", (t) => ({
  textBox: { ...t.textBox, enabled: true, color: "#0b1220", opacity: 0.55, borderRadius: 28, padding: 28 },
  reference: { ...t.reference, color: "#93c5fd" },
  layout: { ...t.layout, textAreaWidth: 92, offsetY: -40, padding: { top: 24, right: 24, bottom: 24, left: 24 } },
  logo: { visible: true, position: "band-left", size: 10, opacity: 1 },
  transition: { type: "fade", duration: 500, easing: "ease-out", direction: "up" },
}))

const LT_NAVY_GOLD = lowerThird("navy-gold", "Lower third · Navy and gold", (t) => ({
  textBox: { ...t.textBox, enabled: true, color: "#0f1e3d", opacity: 0.94, borderRadius: 0, padding: 32 },
  verseText: { ...t.verseText, color: "#fdf6e3" },
  reference: { ...t.reference, color: "#e8b34b", textTransform: "uppercase", letterSpacing: 3, fontSize: 30 },
  logo: { visible: true, position: "band-right", size: 11, opacity: 1 },
  transition: { type: "slide", duration: 600, easing: "ease-out", direction: "right" },
}))

const LT_LIGHT = lowerThird("light", "Lower third · Light", (t) => ({
  textBox: { ...t.textBox, enabled: true, color: "#ffffff", opacity: 0.94, borderRadius: 20, padding: 28 },
  verseText: { ...t.verseText, color: "#1c1917", shadow: null },
  verseNumbers: { ...t.verseNumbers, color: "#b45309" },
  reference: { ...t.reference, color: "#b45309" },
  layout: { ...t.layout, textAreaWidth: 90, offsetY: -36, padding: { top: 24, right: 24, bottom: 24, left: 24 } },
  logo: { visible: true, position: "band-left", size: 10, opacity: 1 },
  transition: { type: "rise", duration: 500, easing: "ease-out", direction: "up" },
}))

const LT_BOLD = lowerThird("bold", "Lower third · Bold", (t) => ({
  textBox: { ...t.textBox, enabled: true, color: "#000000", opacity: 0.8, borderRadius: 0, padding: 30 },
  reference: {
    ...t.reference,
    color: "#1c1917",
    textTransform: "uppercase",
    letterSpacing: 2,
    fontWeight: 700,
    surface: { enabled: true, color: "#e8b34b", opacity: 1, borderRadius: 8, padding: 12, image: null },
  },
  logo: { visible: true, position: "top-right", size: 9, opacity: 0.95 },
  transition: { type: "pop", duration: 500, easing: "ease-out", direction: "up" },
}))

const LT_READING = lowerThird("reading", "Lower third · Line by line", (t) => ({
  textBox: { ...t.textBox, enabled: true, color: "#111827", opacity: 0.78, borderRadius: 16, padding: 28 },
  reference: { ...t.reference, color: "#fca5a5" },
  layout: { ...t.layout, textAreaWidth: 94, offsetY: -30, padding: { top: 24, right: 24, bottom: 24, left: 24 } },
  logo: { visible: true, position: "band-left", size: 10, opacity: 1 },
  transition: { type: "lines", duration: 1000, easing: "ease-out", direction: "down" },
}))

export const BUILTIN_THEMES: BroadcastTheme[] = [
  CLASSIC_DARK,
  MODERN_LIGHT,
  LOWER_THIRDS,
  LT_CLEAN,
  LT_GLASS,
  LT_NAVY_GOLD,
  LT_LIGHT,
  LT_BOLD,
  LT_READING,
  BANNER_SPLIT,
]

export { CLASSIC_DARK, LOWER_THIRDS }
