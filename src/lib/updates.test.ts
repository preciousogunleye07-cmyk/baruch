import { describe, expect, it } from "vitest"
import { isNewer, pickUpdate } from "./updates"

const app = { version: "0.4.0", platform: "macIntel" }
const site = (version: string, file = "Baruch-macos-intel.dmg") => ({ macIntel: { version, file } })

describe("updates", () => {
  it("compares versions by number", () => {
    expect(isNewer("0.10.0", "0.9.9")).toBe(true)
    expect(isNewer("0.4.0", "0.4.0")).toBe(false)
    expect(isNewer("0.3.9", "0.4.0")).toBe(false)
  })
  it("offers only a newer build for this computer", () => {
    expect(pickUpdate(site("0.4.1"), app)?.url).toBe(
      "https://baruch-app.vercel.app/files/Baruch-macos-intel.dmg"
    )
    expect(pickUpdate(site("0.4.0"), app)).toBeNull()
    expect(pickUpdate(site("0.4.1"), { ...app, platform: "linux" })).toBeNull()
  })
  it("ignores malformed answers", () => {
    expect(pickUpdate(null, app)).toBeNull()
    expect(pickUpdate(site("0.4.1", "../evil"), app)).toBeNull()
    expect(pickUpdate(site("latest"), app)).toBeNull()
  })
})
