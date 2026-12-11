<script setup lang="ts">
import { ref } from "vue"
import { commands } from "./generated/specta"
import type { View_Serialize } from "./generated/specta"
import type { View } from "./generated/ts-rs/View"
import { sample } from "./generated/sample"
import { currentView } from "./client"

const generated = ref<View_Serialize>(sample)
const manual = ref<View>(sample)

async function loadStep() {
  const [restoredGenerated, restoredManual] = await Promise.all([
    commands.currentView(1),
    currentView(1),
  ])
  generated.value = restoredManual
  manual.value = restoredGenerated
}
</script>

<template>
  <button @click="loadStep">Загрузить шаг</button>
  <p v-if="generated.type === 'step'">{{ generated.step.title }}</p>
  <p v-if="manual.type === 'step'">{{ manual.step.title }}</p>
</template>
