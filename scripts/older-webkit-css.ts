import cascadeLayers from "@csstools/postcss-cascade-layers"
import { formatHex, formatRgb, parse, toGamut } from "culori"
import { transform } from "lightningcss"
import postcss, { type Declaration, type Root, type Rule } from "postcss"
import type { Plugin } from "vite"

/**
 * Rewrites the built CSS for macOS 11 (Safari 14.1 engine), which has no
 * cascade layers, oklch() or color-mix(). Without this Big Sur ignores almost
 * the whole Tailwind stylesheet.
 */
export function olderWebkitCss(): Plugin {
  return {
    name: "older-webkit-css",
    apply: "build",
    enforce: "post",
    async generateBundle(_, bundle) {
      for (const file of Object.values(bundle)) {
        if (file.type !== "asset" || !file.fileName.endsWith(".css")) continue
        file.source = await convertCss(String(file.source))
      }
    },
  }
}

const toRgb = toGamut("rgb", "oklch")
const MIX =
  /color-mix\(in oklab,\s*var\((--[\w-]+)\)\s*([\d.]+)%,\s*transparent\)/g
const safe = (percent: string) => percent.replace(".", "_")

export async function convertCss(css: string): Promise<string> {
  const root = postcss.parse(css)

  root.walkDecls((d) => {
    d.value = d.value.replace(/oklch\([^()]*\)/g, (c) => {
      const color = toRgb(c)
      return color ? (color.alpha ?? 1) < 1 ? formatRgb(color) : formatHex(color) : c
    })
  })
  precomputeMixes(root)
  addTranslateFallback(root)
  expandLogicalPairs(root)

  const flat = await postcss([
    cascadeLayers({ onRevertLayerKeyword: false, onConditionalRulesChangingLayerOrder: false }),
  ]).process(root, { from: undefined })

  const { code } = transform({
    filename: "app.css",
    code: Buffer.from(flat.css),
    minify: true,
    targets: { safari: (14 << 16) | (1 << 8) },
  })
  return code.toString()
}

const SIDES: Record<string, string[]> = {
  "padding-inline": ["padding-left", "padding-right"],
  "padding-block": ["padding-top", "padding-bottom"],
  "margin-inline": ["margin-left", "margin-right"],
  "margin-block": ["margin-top", "margin-bottom"],
  "inset-inline": ["left", "right"],
  "inset-block": ["top", "bottom"],
  "scroll-padding-block": ["scroll-padding-top", "scroll-padding-bottom"],
  "scroll-margin-block": ["scroll-margin-top", "scroll-margin-bottom"],
}

/**
 * padding-inline and friends become left/right and top/bottom. Safari 14.1
 * drops these shorthands when the value holds a var(), which is every Tailwind
 * px-*, py-*, mx-* and inset-*, so text ended up touching the edges.
 */
function expandLogicalPairs(root: Root): void {
  root.walkDecls((d) => {
    const parts = postcss.list.space(d.value)
    const sides = SIDES[d.prop]
    if (sides) {
      sides.forEach((prop, i) => d.cloneBefore({ prop, value: parts[i] ?? parts[0] }))
      d.remove()
    } else if (d.prop === "inset") {
      const [top, right = top, bottom = top, left = right] = parts
      Object.entries({ top, right, bottom, left }).forEach(([prop, value]) => d.cloneBefore({ prop, value }))
      d.remove()
    }
  })
}

/** Engines without the `translate` property get the same move as a transform. */
function addTranslateFallback(root: Root): void {
  const found: Declaration[] = []
  root.walkDecls("translate", (d) => void found.push(d))
  for (const d of found) {
    const rule = d.parent
    if (rule?.type !== "rule" || d.value === "none") continue
    const moved = postcss.rule({ selector: (rule as Rule).selector })
    moved.append({ prop: "transform", value: `translate(${postcss.list.space(d.value).join(", ")})` })
    rule.after(postcss.atRule({ name: "supports", params: "not (translate: 0)", nodes: [moved] }))
  }
}

/** color-mix(var(--x) 50%, transparent) becomes var(--x--50), defined beside every --x. */
function precomputeMixes(root: Root): void {
  const wanted = new Map<string, Set<string>>()
  const want = (name: string, percent: string) => {
    const set = wanted.get(name) ?? new Set()
    const isNew = !set.has(percent)
    wanted.set(name, set.add(percent))
    return isNew
  }
  root.walkDecls((d) => {
    d.value = d.value.replace(MIX, (_, name, percent) => {
      want(name, percent)
      return `var(${name}--${safe(percent)})`
    })
  })

  // Follow aliases such as --color-chart-2: var(--chart-2).
  const alias = (d: Declaration) => /^var\((--[\w-]+)\)$/.exec(d.value.trim())?.[1]
  for (let changed = true; changed; ) {
    changed = false
    root.walkDecls(/^--/, (d) => {
      const target = alias(d)
      if (!target) return
      for (const p of wanted.get(d.prop) ?? []) changed = want(target, p) || changed
    })
  }
  root.walkDecls(/^--/, (d) => {
    const target = alias(d)
    for (const p of wanted.get(d.prop) ?? []) {
      const color = parse(d.value.trim())
      const value = target
        ? `var(${target}--${safe(p)})`
        : color && formatRgb({ ...color, alpha: ((color.alpha ?? 1) * Number(p)) / 100 })
      if (value) d.cloneBefore({ prop: `${d.prop}--${safe(p)}`, value })
    }
  })

  // These blocks no longer need color-mix(), so apply them everywhere.
  root.walkAtRules("supports", (rule) => {
    if (rule.params.includes("color-mix") && !rule.toString().replace(rule.params, "").includes("color-mix("))
      rule.replaceWith(rule.nodes ?? [])
  })
}
