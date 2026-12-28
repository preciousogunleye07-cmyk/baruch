export const DOWNLOAD_SITE = "https://baruch-app.vercel.app"

export interface AppInfo {
  version: string
  /** Key in the site's versions.json, such as "macIntel". */
  platform: string
}

export interface Update {
  version: string
  url: string
}

/** Is `a` a later release than `b`? Compares 0.10.0 above 0.9.9. */
export function isNewer(a: string, b: string): boolean {
  const parts = (v: string) => v.split(".").map((n) => parseInt(n, 10) || 0)
  const [x, y] = [parts(a), parts(b)]
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    if ((x[i] ?? 0) !== (y[i] ?? 0)) return (x[i] ?? 0) > (y[i] ?? 0)
  }
  return false
}

/** The newer release for this computer, or null. The file name is never trusted as a link. */
export function pickUpdate(site: unknown, app: AppInfo): Update | null {
  const entry = (site as Record<string, { file?: unknown; version?: unknown }> | null)?.[app.platform]
  if (typeof entry?.version !== "string" || typeof entry.file !== "string") return null
  if (!/^\d+(\.\d+)+$/.test(entry.version) || !/^[\w.-]+$/.test(entry.file)) return null
  if (!isNewer(entry.version, app.version)) return null
  return { version: entry.version, url: `${DOWNLOAD_SITE}/files/${entry.file}` }
}
