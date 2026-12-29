/**
 * Prepares the files that ship inside the installer: Bible sources, the
 * SQLite database and the verse export. No Python or AI model is needed.
 *
 * Run: bun run setup:bundle [--force]
 */

import { join } from "node:path"
import { existsSync } from "node:fs"
import { PROJECT_ROOT } from "./lib/python-env"

// ── Paths ────────────────────────────────────────────────────────────
const DATA_DIR = join(PROJECT_ROOT, "data")

const KJV_SOURCE = join(DATA_DIR, "sources", "KJV.json")
const BSB_SOURCE = join(DATA_DIR, "sources", "BSB.json")
const ASV_SOURCE = join(DATA_DIR, "sources", "ASV.json")
const CROSS_REFS = join(DATA_DIR, "cross-refs", "cross_references.txt")
const DB_PATH = join(DATA_DIR, "rhema.db")
const VERSES_JSON = join(DATA_DIR, "verses-for-embedding.json")

const force = process.argv.includes("--force")

// ── Helpers ──────────────────────────────────────────────────────────
function shouldSkip(label: string, ...artifacts: string[]): boolean {
  if (force) return false
  const allExist = artifacts.every((p) => existsSync(p))
  if (allExist) {
    console.log(`  ⏭ Skip: ${label} (artifacts already exist)`)
  }
  return allExist
}

async function run(
  cmd: string[],
  cwd?: string,
  extraEnv?: Record<string, string>
): Promise<void> {
  const proc = Bun.spawn(cmd, {
    stdout: "inherit",
    stderr: "inherit",
    cwd: cwd ?? PROJECT_ROOT,
    env: { ...process.env, ...extraEnv },
  })
  const exitCode = await proc.exited
  if (exitCode !== 0) {
    throw new Error(`Command failed (exit ${exitCode}): ${cmd.join(" ")}`)
  }
}

// ── Main ─────────────────────────────────────────────────────────────
async function main() {
  console.log("\n╔══════════════════════════════════════════════╗")
  console.log("║   Baruch – Bundle Setup Pipeline               ║")
  console.log("╚══════════════════════════════════════════════╝")
  if (force) console.log("  (--force: re-running all phases)\n")

  // ── Phase 1: Bible source data (pre-built zip + cross-refs) ────
  console.log("\n━━━ Phase 1/3: Download Bible source data ━━━")
  if (
    !shouldSkip(
      "Bible source data",
      KJV_SOURCE,
      BSB_SOURCE,
      ASV_SOURCE,
      join(DATA_DIR, "sources", "YLT.json"),
      CROSS_REFS
    )
  ) {
    await run(["bun", "run", join(DATA_DIR, "download-sources.ts")])
  }

  // ── Phase 2: Build Bible database ──────────────────────────────
  console.log("\n━━━ Phase 2/3: Build Bible database ━━━")
  if (!shouldSkip("Bible database", DB_PATH)) {
    await run(["bun", "run", join(DATA_DIR, "build-bible-db.ts")])
  }

  // Embedding re-ranking assets (ONNX model + verse embeddings) are
  // deliberately NOT built for release bundles: they are optional, cost
  // ~2.5h of compute, and the app degrades to full-quality FTS + reference
  // search without them. Users opt in locally with
  // `bun run setup:all --with-embedding`.

  // ── Phase 3: Export verses to JSON ─────────────────────────────
  console.log("\n━━━ Phase 3/3: Export verses to JSON ━━━")
  if (!shouldSkip("verses JSON", VERSES_JSON)) {
    if (!existsSync(DB_PATH)) {
      console.error(
        "  ❌ rhema.db not found. Run phases 2-3 first (or remove --force skip)."
      )
      process.exit(1)
    }
    await run(["bun", "run", join(DATA_DIR, "compute-embeddings.ts")])
  }

  // ── Done ───────────────────────────────────────────────────────
  console.log("\n╔══════════════════════════════════════════════╗")
  console.log("║   ✅ Setup complete!                          ║")
  console.log("╚══════════════════════════════════════════════╝\n")
}

main().catch((err) => {
  console.error("\n❌ Pipeline failed:", err.message ?? err)
  process.exit(1)
})
