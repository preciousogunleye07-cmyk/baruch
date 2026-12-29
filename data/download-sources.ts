/**
 * Downloads openly licensed Bible sources (KJV, BSB, ASV, NHEB, BBE, YLT) plus the
 * cross-references dataset from openbible.info.
 *
 * Copyrighted versions (NIV, NLT, ESV...) are not downloaded. With written
 * permission from the publisher, put the JSON in data/sources/ and rebuild.
 *
 * Run: bun run data/download-sources.ts
 */

import { mkdir, rm } from "node:fs/promises"
import { existsSync } from "node:fs"
import { join } from "node:path"

const DATA_DIR = import.meta.dir
const SOURCES_DIR = join(DATA_DIR, "sources")
const CROSS_REFS_DIR = join(DATA_DIR, "cross-refs")

const OPEN_BIBLES = ["KJV", "BSB", "ASV", "NHEB", "BBE", "YLT"]
const BIBLE_URL = (name: string) =>
  `https://raw.githubusercontent.com/scrollmapper/bible_databases/master/formats/json/${name}.json`

const CROSS_REFS_URL = "https://a.openbible.info/data/cross-references.zip"

async function downloadFile(url: string, dest: string): Promise<void> {
  console.log(`  Downloading ${url}...`)
  const res = await fetch(url)
  if (!res.ok) throw new Error(`Failed to download ${url}: ${res.status}`)
  const buffer = await res.arrayBuffer()
  await Bun.write(dest, buffer)
  const sizeMB = (buffer.byteLength / 1024 / 1024).toFixed(1)
  console.log(`  ✓ Saved ${dest} (${sizeMB} MB)`)
}

async function unzip(zipPath: string, destDir: string): Promise<void> {
  // Windows has no unzip, but its built-in tar reads zip files. Use the full
  // path: Git's own tar, which cannot, may come first in PATH.
  const args =
    process.platform === "win32"
      ? [join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe"), "-xf", zipPath, "-C", destDir]
      : ["unzip", "-o", zipPath, "-d", destDir]
  const proc = Bun.spawn(args, { stdout: "inherit", stderr: "inherit" })
  const exitCode = await proc.exited
  if (exitCode !== 0) {
    throw new Error(`unzip failed (exit ${exitCode}) for ${zipPath}`)
  }
}

async function downloadBibles(): Promise<void> {
  for (const name of OPEN_BIBLES) {
    const dest = join(SOURCES_DIR, `${name}.json`)
    if (existsSync(dest)) {
      console.log(`  ⏭ ${name} already present`)
      continue
    }
    await downloadFile(BIBLE_URL(name), dest)
    const { books } = await Bun.file(dest).json()
    if (books?.length !== 66) throw new Error(`${name} is incomplete`)
  }
}

async function downloadCrossRefs(): Promise<void> {
  const crossRefFile = join(CROSS_REFS_DIR, "cross_references.txt")
  const existing = Bun.file(crossRefFile)
  if ((await existing.exists()) && existing.size > 1000) {
    console.log("  ⏭ cross_references.txt already exists, skipping")
    return
  }

  const zipDest = join(CROSS_REFS_DIR, "cross-references.zip")
  await downloadFile(CROSS_REFS_URL, zipDest)
  await unzip(zipDest, CROSS_REFS_DIR)
  await rm(zipDest, { force: true })
}

async function main() {
  await mkdir(SOURCES_DIR, { recursive: true })
  await mkdir(CROSS_REFS_DIR, { recursive: true })

  console.log("\n📖 Downloading Bible translations ...\n")
  await downloadBibles()

  console.log("\n🔗 Downloading cross-references...\n")
  await downloadCrossRefs()

  console.log("\n✅ All source data downloaded!\n")
}

main().catch((err) => {
  console.error("❌ Download failed:", err)
  process.exit(1)
})
