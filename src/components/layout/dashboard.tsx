import { TransportBar } from "@/components/controls/transport-bar"
import { TranscriptPanel } from "@/components/panels/transcript-panel"
import { DetectionsPanel } from "@/components/panels/detections-panel"
import { OnScreenPanel } from "@/components/panels/on-screen-panel"
import { QueuePanel } from "@/components/panels/queue-panel"
import { SearchPanel } from "@/components/panels/search-panel"
import { EmbeddingWarningBanner } from "@/components/ui/embedding-warning-banner"

/** Three columns, read left to right: what it hears, what is on screen, the Bible. */
export function Dashboard() {
  return (
    <div className="fixed top-0 right-0 bottom-0 left-0 flex flex-col overflow-hidden bg-background">
      <TransportBar />
      <EmbeddingWarningBanner />
      <main
        className="grid min-h-0 flex-1 gap-3 p-3"
        style={{
          gridTemplateColumns:
            "minmax(230px, 0.8fr) minmax(0, 1.7fr) minmax(270px, 1fr)",
          gridTemplateRows: "minmax(0, 1fr)",
        }}
      >
        <div className="grid min-h-0 grid-rows-2 gap-3">
          <TranscriptPanel />
          <DetectionsPanel />
        </div>
        <div className="flex min-h-0 flex-col gap-3">
          <OnScreenPanel />
          <QueuePanel />
        </div>
        <SearchPanel />
      </main>
    </div>
  )
}
