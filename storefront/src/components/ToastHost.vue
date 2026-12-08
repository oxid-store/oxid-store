<script setup lang="ts">
import { dismissToast, toasts } from '../lib/ui'
import ToastCard from './ToastCard.vue'
</script>

<template>
  <!-- Os avisos ficam no topo, à esquerda: o carrinho abre pela direita e não fica coberto. -->
  <div
    class="fixed z-[60] inset-x-3 top-[max(0.75rem,env(safe-area-inset-top))] sm:inset-x-auto sm:top-5 sm:left-5 sm:w-96 flex flex-col gap-2.5 pointer-events-none"
    role="region"
    aria-label="Avisos"
  >
    <TransitionGroup name="toast">
      <ToastCard v-for="t in toasts" :key="t.id" :toast="t" @close="dismissToast(t.id)" />
    </TransitionGroup>
  </div>
</template>
