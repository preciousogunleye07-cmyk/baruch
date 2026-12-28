import { describe, expect, it } from "vitest"
import { convertCss } from "./older-webkit-css"

describe("convertCss", () => {
  it("leaves nothing that macOS 11 cannot read", async () => {
    const css = await convertCss(`
      @layer theme, base, utilities;
      @layer theme { :root { --primary: oklch(0.7 0.2 130); --alias: var(--primary) } }
      @layer utilities {
        .a { color: var(--alias);
          @supports (color: color-mix(in lab, red, red)) {
            color: color-mix(in oklab, var(--alias) 50%, transparent) } }
      }`)
    expect(css).not.toMatch(/@layer|oklch\(|color-mix\(/)
    expect(css).toContain("var(--alias--50)")
    expect(css).toMatch(/--alias--50:\s*var\(--primary--50\)/)
    expect(css).toMatch(/--primary--50:/)
  })

  it("spells out both sides of the spacing Safari 14.1 drops", async () => {
    const css = await convertCss(
      `.px { padding-inline: calc(var(--spacing) * 4) } .i { inset: var(--gap) } .m { margin-block: 1px 2px }`
    )
    expect(css).not.toMatch(/padding-inline|margin-block|inset/)
    expect(css).toMatch(/padding-left:[^;]+;padding-right:/)
    expect(css).toMatch(/top:var\(--gap\)/)
    expect(css).toMatch(/margin-top:1px;margin-bottom:2px/)
  })
})
