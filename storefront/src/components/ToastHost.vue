<script setup lang="ts">
import { dismissToast, toasts } from '../lib/ui'
import ToastCard from './ToastCard.vue'
</script>

<template>
  <!-- No celular os avisos descem do topo, abaixo do recorte da tela; no desktop ficam no canto. -->
  <div
    class="fixed z-[60] inset-x-3 top-[max(0.75rem,env(safe-area-inset-top))] sm:inset-x-auto sm:top-auto sm:bottom-5 sm:right-5 sm:w-96 flex flex-col gap-2.5 pointer-events-none"
    role="region"
    aria-label="Avisos"
  >
    <TransitionGroup name="toast">
      <ToastCard v-for="t in toasts" :key="t.id" :toast="t" @close="dismissToast(t.id)" />
    </TransitionGroup>
  </div>
</template>
