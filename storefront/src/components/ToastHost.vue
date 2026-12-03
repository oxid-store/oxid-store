<script setup lang="ts">
import { toasts } from '../lib/ui'
</script>

<template>
  <div
    class="fixed bottom-5 right-5 z-50 flex flex-col gap-2 pointer-events-none max-w-sm w-[calc(100vw-2.5rem)]"
    aria-live="polite"
  >
    <TransitionGroup name="toast">
      <div
        v-for="t in toasts"
        :key="t.id"
        class="pointer-events-auto rounded-xl px-4 py-3 text-sm font-medium shadow-lg border flex items-center gap-2.5 backdrop-blur-md"
        :class="{
          'bg-stone-900/95 text-white border-stone-800': t.tone === 'default',
          'bg-stone-900/95 text-white border-emerald-700/60': t.tone === 'success',
          'bg-red-700 text-white border-red-800': t.tone === 'error',
        }"
      >
        <span
          class="w-2 h-2 rounded-full shrink-0"
          :class="{
            'bg-stone-400': t.tone === 'default',
            'bg-emerald-400': t.tone === 'success',
            'bg-white': t.tone === 'error',
          }"
        />
        <span class="leading-snug">{{ t.message }}</span>
      </div>
    </TransitionGroup>
  </div>
</template>
