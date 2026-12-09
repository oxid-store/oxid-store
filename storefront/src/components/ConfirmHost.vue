<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { answerConfirm, confirmState } from '../lib/ui'

const confirmButton = ref<HTMLButtonElement | null>(null)
let opener: HTMLElement | null = null

watch(confirmState, async (state) => {
  if (state) {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null
    await nextTick()
    // Em ação sem volta o foco começa em "Voltar", para Enter não apagar sem querer.
    const buttons = document.querySelectorAll<HTMLButtonElement>('[data-confirm-dialog] button')
    ;(state.danger ? buttons[0] : confirmButton.value)?.focus()
  } else {
    opener?.focus()
    opener = null
  }
})

function onKey(e: KeyboardEvent) {
  if (confirmState.value && e.key === 'Escape') answerConfirm(false)
}
onMounted(() => window.addEventListener('keydown', onKey))
onBeforeUnmount(() => window.removeEventListener('keydown', onKey))
</script>

<template>
  <Transition name="confirm">
    <div
      v-if="confirmState"
      class="fixed inset-0 z-[70] flex items-end sm:items-center justify-center p-4 bg-stone-900/50"
      @click.self="answerConfirm(false)"
    >
      <div
        data-confirm-dialog
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="confirm-title"
        :aria-describedby="confirmState.message ? 'confirm-message' : undefined"
        class="confirm-card w-full max-w-sm rounded-3xl bg-white p-6 shadow-xl space-y-4"
      >
        <div class="space-y-1.5">
          <h2 id="confirm-title" class="text-lg font-semibold text-stone-900">{{ confirmState.title }}</h2>
          <p v-if="confirmState.message" id="confirm-message" class="text-sm text-stone-600 break-words">{{ confirmState.message }}</p>
        </div>
        <div class="flex flex-col-reverse sm:flex-row sm:justify-end gap-2.5">
          <button
            type="button"
            class="rounded-xl border border-stone-300 hover:border-stone-500 px-5 py-2.5 text-sm font-semibold text-stone-700 cursor-pointer transition-colors"
            @click="answerConfirm(false)"
          >
            {{ confirmState.cancelLabel ?? 'Cancelar' }}
          </button>
          <button
            ref="confirmButton"
            type="button"
            class="rounded-xl px-5 py-2.5 text-sm font-semibold text-white cursor-pointer transition-colors"
            :class="confirmState.danger ? 'bg-red-700 hover:bg-red-800' : 'bg-stone-900 hover:bg-stone-800'"
            @click="answerConfirm(true)"
          >
            {{ confirmState.confirmLabel ?? 'Confirmar' }}
          </button>
        </div>
      </div>
    </div>
  </Transition>
</template>
