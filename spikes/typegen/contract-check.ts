import type { Action_Deserialize, Action_Serialize, Key as SpectaKey } from "./generated/specta"
import type { Action } from "./generated/ts-rs/Action"
import type { Key } from "./generated/ts-rs/Key"

export const beforeSerde = {
  kind: { type: "press_key", key: { char: "Ж" } },
  success: { type: "all", of: [{ type: "any", of: [{ type: "answered" }] }] },
  card: { title: "Нажмите Ж", body: "" },
  certainty: "exact",
} satisfies Action_Deserialize

// @ts-expect-error Rust fills target and hold before sending the action back.
export const rejectedSpectaOutput: Action_Serialize = beforeSerde
// @ts-expect-error ts-rs emits one type with required target and hold.
export const rejectedTsRsInput: Action = beforeSerde

export const uncheckedCharLength = { char: "ЖЖ" } satisfies SpectaKey & Key
