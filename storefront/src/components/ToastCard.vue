<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import type { ToastItem } from '../lib/ui'

const props = defineProps<{ toast: ToastItem }>()
const emit = defineEmits<{ close: [] }>()

const paused = ref(false)
let remaining = props.toast.duration
let startedAt = 0
let timer: ReturnType<typeof setTimeout> | undefined

function start() {
  startedAt = Date.now()
  timer = setTimeout(() => emit('close'), remaining)
}

/** Enquanto a pessoa lê (mouse em cima ou foco no aviso), o tempo para. */
function pause() {
  if (paused.value) return
  paused.value = true
  clearTimeout(timer)
  remaining -= Date.now() - startedAt
}

function resume() {
  if (!paused.value) return
  paused.value = false
  start()
}

onMounted(start)
onBeforeUnmount(() => clearTimeout(timer))

const tones = {
  error: { ring: 'bg-red-500/15 text-red-400', bar: 'bg-red-500' },
  success: { ring: 'bg-emerald-500/15 text-emerald-400', bar: 'bg-emerald-500' },
  default: { ring: 'bg-white/10 text-stone-300', bar: 'bg-stone-400' },
} as const
</script>

<template>
  <div
    class="pointer-events-auto relative overflow-hidden rounded-2xl bg-stone-900 text-white shadow-[0_18px_40px_-12px_rgba(12,10,9,0.55)] ring-1 ring-white/10"
    :role="toast.tone === 'error' ? 'alert' : 'status'"
    @mouseenter="pause"
    @mouseleave="resume"
    @focusin="pause"
    @focusout="resume"
  >
    <div class="flex items-start gap-3 pl-3.5 pr-2 py-3.5">
      <span class="mt-0.5 w-8 h-8 shrink-0 rounded-full flex items-center justify-center" :class="tones[toast.tone].ring">
        <svg v-if="toast.tone === 'error'" class="w-[18px] h-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <circle cx="12" cy="12" r="9" />
          <path d="M12 7.5v5.5M12 16.5h.01" />
        </svg>
        <svg v-else-if="toast.tone === 'success'" class="w-[18px] h-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="m5 12.5 4.5 4.5L19 7.5" />
        </svg>
        <svg v-else class="w-[18px] h-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true">
          <circle cx="12" cy="12" r="9" />
          <path d="M12 11v5M12 7.5h.01" />
        </svg>
      </span>

      <div class="min-w-0 flex-1 pt-1">
        <p v-if="toast.title" class="text-sm font-semibold leading-snug">{{ toast.title }}</p>
        <p class="text-[13px] leading-snug" :class="toast.title ? 'text-stone-400 mt-0.5' : 'text-sm font-medium text-white'">
          {{ toast.message }}
        </p>
      </div>

      <button
        type="button"
        class="w-8 h-8 shrink-0 rounded-full flex items-center justify-center text-stone-500 hover:text-white hover:bg-white/10 cursor-pointer transition-colors focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-white"
        aria-label="Fechar aviso"
        @click="emit('close')"
      >
        <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
          <path d="M18 6 6 18M6 6l12 12" />
        </svg>
      </button>
    </div>

    <!-- Tempo restante -->
    <span class="absolute inset-x-0 bottom-0 h-0.5 bg-white/5" aria-hidden="true">
      <span
        class="toast-timer block h-full origin-left"
        :class="tones[toast.tone].bar"
        :style="{ animationDuration: `${toast.duration}ms`, animationPlayState: paused ? 'paused' : 'running' }"
      />
    </span>
  </div>
</template>
