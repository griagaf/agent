import { invoke } from "@tauri-apps/api/core"
import type { StepId } from "./generated/ts-rs/StepId"
import type { View } from "./generated/ts-rs/View"

export function currentView(stepId: StepId | null): Promise<View> {
  return invoke<View>("current_view", { stepId })
}
