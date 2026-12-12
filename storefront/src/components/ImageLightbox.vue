<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'

// Full-screen viewer. Keys: Esc closes, arrows move, + and - zoom. Touch: swipe moves,
// double tap or the zoom button zooms, and a zoomed picture scrolls to pan.
const props = defineProps<{ images: string[]; index: number | null; alt: string }>()
const emit = defineEmits<{ close: []; 'update:index': [value: number] }>()

const zoomed = ref(false)
const closeButton = ref<HTMLButtonElement | null>(null)
const scroller = ref<HTMLElement | null>(null)
let opener: HTMLElement | null = null
let startX = 0
let lastTap = 0

function go(step: number) {
  if (props.index === null) return
  const len = props.images.length
  zoomed.value = false
  emit('update:index', (props.index + step + len) % len)
}

function onKey(e: KeyboardEvent) {
  if (props.index === null) return
  if (e.key === 'Escape') emit('close')
  else if (e.key === 'ArrowRight') go(1)
  else if (e.key === 'ArrowLeft') go(-1)
  else if (e.key === '+' || e.key === '=') zoomed.value = true
  else if (e.key === '-') zoomed.value = false
  else if (e.key === 'Tab') {
    // Keep the focus inside the dialog.
    const root = scroller.value?.closest('[role=dialog]')
    const items = Array.from(root?.querySelectorAll<HTMLElement>('button:not([disabled])') ?? [])
    if (!items.length) return
    const first = items[0]
    const last = items[items.length - 1]
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault()
      last.focus()
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault()
      first.focus()
    }
  }
}

watch(
  () => props.index !== null,
  async (open) => {
    if (open) {
      opener = document.activeElement as HTMLElement | null
      document.body.style.overflow = 'hidden'
      window.addEventListener('keydown', onKey)
      zoomed.value = false
      await nextTick()
      closeButton.value?.focus()
    } else {
      document.body.style.overflow = ''
      window.removeEventListener('keydown', onKey)
      opener?.focus?.()
    }
  },
)

onBeforeUnmount(() => {
  document.body.style.overflow = ''
  window.removeEventListener('keydown', onKey)
})

function onTouchStart(e: TouchEvent) {
  startX = e.changedTouches[0]?.clientX ?? 0
}

function onTouchEnd(e: TouchEvent) {
  const dx = (e.changedTouches[0]?.clientX ?? 0) - startX
  const now = Date.now()
  if (Math.abs(dx) < 10) {
    if (now - lastTap < 320) zoomed.value = !zoomed.value
    lastTap = now
  } else if (!zoomed.value && Math.abs(dx) > 50) {
    go(dx < 0 ? 1 : -1)
  }
}
</script>

<template>
  <Teleport to="body">
    <Transition name="fade">
      <div
        v-if="index !== null"
        class="fixed inset-0 z-[70] bg-stone-950/95 flex flex-col"
        role="dialog"
        aria-modal="true"
        :aria-label="`Foto ${index + 1} de ${images.length}: ${alt}`"
      >
        <div class="flex items-center justify-between gap-3 p-3 sm:p-4 border-b border-stone-200">
          <span class="label">Foto {{ index + 1 }} / {{ images.length }}</span>
          <div class="flex items-center gap-2">
            <button type="button" class="btn btn--sm" :aria-pressed="zoomed" @click="zoomed = !zoomed">
              {{ zoomed ? 'Reduzir' : 'Ampliar' }}
            </button>
            <button ref="closeButton" type="button" class="btn btn--sm" @click="emit('close')">Fechar</button>
          </div>
        </div>

        <div
          ref="scroller"
          class="relative flex-1 min-h-0 overflow-auto touch-pan-x touch-pan-y"
          @touchstart.passive="onTouchStart"
          @touchend.passive="onTouchEnd"
          @click.self="emit('close')"
        >
          <div class="min-h-full min-w-full flex items-center justify-center p-3" :class="zoomed ? 'w-[220%]' : ''">
            <img
              :src="images[index]"
              :alt="alt"
              class="select-none"
              :class="zoomed ? 'w-full h-auto cursor-zoom-out' : 'max-h-[calc(100svh-9rem)] max-w-full object-contain cursor-zoom-in'"
              draggable="false"
              @click="zoomed = !zoomed"
            />
          </div>
        </div>

        <div v-if="images.length > 1" class="flex items-center justify-center gap-3 p-3 border-t border-stone-200">
          <button type="button" class="btn btn--sm" @click="go(-1)">Anterior</button>
          <button type="button" class="btn btn--sm" @click="go(1)">Próxima</button>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
