<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { confirmState, settleConfirm } from '../lib/confirm'
import { t } from '../lib/i18n'

const confirmButton = ref<HTMLButtonElement | null>(null)
const cancelButton = ref<HTMLButtonElement | null>(null)

// Em ação destrutiva o foco começa em "Cancelar": um Enter sem querer não apaga nada.
watch(
  () => confirmState.open,
  async (open) => {
    if (!open) return
    await nextTick()
    ;(confirmState.tone === 'danger' ? cancelButton : confirmButton).value?.focus()
  },
)

function onKey(event: KeyboardEvent) {
  if (event.key === 'Escape') {
    event.stopPropagation()
    settleConfirm(false)
  }
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="confirmState.open"
      class="overlay"
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="confirm-title"
      aria-describedby="confirm-message"
      style="position: fixed; inset: 0; z-index: 90; display: grid; place-items: center; padding: 20px"
      @click.self="settleConfirm(false)"
      @keydown="onKey"
    >
      <section
        class="card enter"
        :style="{
          width: '100%',
          maxWidth: '460px',
          display: 'grid',
          gap: '16px',
          borderColor: confirmState.tone === 'danger' ? 'var(--color-primary)' : 'var(--color-hairline-strong)',
        }"
      >
        <div class="card__head" style="margin-bottom: 0">
          <span id="confirm-title">{{ confirmState.title || t('confirm.title') }}</span>
        </div>
        <p id="confirm-message" style="margin: 0; font-size: 15px; line-height: 1.5; white-space: pre-line">{{ confirmState.message }}</p>
        <div class="ob-row" style="justify-content: flex-end">
          <button ref="cancelButton" type="button" class="btn btn--ghost" @click="settleConfirm(false)">
            {{ confirmState.cancelLabel || t('common.cancel') }}
          </button>
          <button ref="confirmButton" type="button" class="btn btn--primary" @click="settleConfirm(true)">
            {{ confirmState.confirmLabel || t('confirm.ok') }}
          </button>
        </div>
      </section>
    </div>
  </Teleport>
</template>
