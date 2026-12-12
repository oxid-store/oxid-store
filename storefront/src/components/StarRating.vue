<script setup lang="ts">
import { computed } from 'vue'
import { formatRating } from '../lib/reviews'

// Read-only stars. Without `value` or with zero reviews nothing is drawn: a card with no
// reviews (or a store with reviews off) shows no empty stars.
const props = withDefaults(
  defineProps<{ value: number | null | undefined; count?: number; size?: number; showValue?: boolean }>(),
  { count: undefined, size: 14, showValue: true },
)

const STAR = 'M12 2.5l2.9 6.1 6.6.8-4.9 4.6 1.3 6.6L12 17.3 6.1 20.6l1.3-6.6L2.5 9.4l6.6-.8z'
const shown = computed(() => props.value != null && (props.count === undefined || props.count > 0))
const percent = computed(() => Math.max(0, Math.min(100, ((props.value ?? 0) / 5) * 100)))
const label = computed(() => {
  const base = `Nota ${formatRating(props.value ?? 0)} de 5`
  return props.count === undefined ? base : `${base}, ${props.count} ${props.count === 1 ? 'avaliação' : 'avaliações'}`
})
</script>

<template>
  <span v-if="shown" class="inline-flex items-center gap-1.5" role="img" :aria-label="label">
    <span class="relative inline-block" :style="{ width: `${size * 5 + 8}px`, height: `${size}px` }" aria-hidden="true">
      <span class="stars absolute inset-0 h-full text-stone-300">
        <svg v-for="n in 5" :key="n" :width="size" :height="size" viewBox="0 0 24 24" fill="currentColor"><path :d="STAR" /></svg>
      </span>
      <span class="absolute inset-y-0 left-0 h-full overflow-hidden text-stone-900" :style="{ width: `${percent}%` }">
        <span class="stars h-full" :style="{ width: `${size * 5 + 8}px` }">
          <svg v-for="n in 5" :key="n" :width="size" :height="size" viewBox="0 0 24 24" fill="currentColor" class="shrink-0"><path :d="STAR" /></svg>
        </span>
      </span>
    </span>
    <span v-if="showValue" class="font-mono text-xs text-stone-600 tabular-nums">
      {{ formatRating(value ?? 0) }}<template v-if="count !== undefined"> ({{ count }})</template>
    </span>
  </span>
</template>
