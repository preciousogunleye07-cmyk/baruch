import { Dashboard } from "@/components/layout/dashboard"
import { useBroadcastOutputs } from "@/hooks/use-broadcast-outputs"
import { useRemoteControl } from "@/hooks/use-remote-control"
import { TutorialOverlay } from "@/components/tutorial/tutorial-overlay"
import { QuickFind } from "@/components/operator/quick-find"
import { UpdatePrompt } from "@/components/operator/update-prompt"
import { useOperatorKeys } from "@/hooks/use-operator-keys"
import { Toaster } from "sonner"

export function App() {
  useRemoteControl()
  useBroadcastOutputs()
  useOperatorKeys()
  return (
    <>
      <Dashboard />
      <QuickFind />
      <UpdatePrompt />
      <TutorialOverlay />
      <Toaster
        position="bottom-right"
        toastOptions={{
          descriptionClassName: "text-muted-foreground!",
          style: {
            background: "var(--popover)",
            color: "var(--popover-foreground)",
            border: "1px solid var(--border)",
            borderRadius: "var(--radius)",
            padding: "0.875rem 1rem",
            gap: "0.625rem",
            fontFamily: "inherit",
            fontSize: "0.875rem",
          },
        }}
      />
    </>
  )
}

export default App
