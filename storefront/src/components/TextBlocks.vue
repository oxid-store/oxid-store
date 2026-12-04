<script setup lang="ts">
import type { textBlocks } from '../lib/privacy'

defineProps<{ blocks: ReturnType<typeof textBlocks> }>()
</script>

<template>
  <div class="space-y-4 leading-relaxed">
    <template v-for="(block, index) in blocks" :key="index">
      <h2 v-if="block.kind === 'heading'" class="text-lg font-semibold text-stone-900 pt-2">{{ block.lines[0] }}</h2>
      <ul v-else-if="block.kind === 'list'" class="list-disc pl-5 space-y-1">
        <li v-for="(line, i) in block.lines" :key="i">{{ line }}</li>
      </ul>
      <p v-else class="whitespace-pre-line">{{ block.lines[0] }}</p>
    </template>
  </div>
</template>
