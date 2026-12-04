<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { current, needsChoice, preferencesOpen, saveConsent } from '../lib/privacy'

const visible = computed(() => needsChoice.value || preferencesOpen.value)
const detailed = ref(false)
const analytics = ref(false)
const marketing = ref(false)

watch(
  [preferencesOpen, current],
  () => {
    detailed.value = preferencesOpen.value
    analytics.value = current.value?.analytics ?? false
    marketing.value = current.value?.marketing ?? false
  },
  { immediate: true },
)

const choice = 'rounded-xl border border-stone-900 px-4 py-2.5 text-sm font-semibold cursor-pointer transition-colors'
</script>

<template>
  <section
    v-if="visible"
    aria-label="Preferências de cookies"
    class="fixed bottom-3 inset-x-3 z-50 mx-auto max-w-2xl rounded-2xl border border-stone-200 bg-white p-5 shadow-xl space-y-4"
  >
    <p class="text-sm text-stone-700">
      Usamos o armazenamento necessário para o carrinho e a sua conta. Cookies de medição e marketing só com a sua permissão.
      <router-link to="/privacy" class="underline">Política de privacidade</router-link>
    </p>

    <fieldset v-if="detailed" class="space-y-2 text-sm text-stone-700">
      <legend class="sr-only">Categorias</legend>
      <label class="flex gap-2"><input type="checkbox" checked disabled /> Necessários (sempre ativos)</label>
      <label class="flex gap-2"><input v-model="analytics" type="checkbox" /> Medição de visitas</label>
      <label class="flex gap-2"><input v-model="marketing" type="checkbox" /> Marketing</label>
    </fieldset>

    <div class="flex flex-wrap gap-2">
      <button type="button" :class="[choice, 'bg-stone-900 text-white hover:bg-stone-700']" @click="saveConsent(true, true)">Aceitar todos</button>
      <button type="button" :class="[choice, 'bg-stone-900 text-white hover:bg-stone-700']" @click="saveConsent(false, false)">Recusar</button>
      <button v-if="detailed" type="button" :class="[choice, 'bg-white text-stone-900']" @click="saveConsent(analytics, marketing)">Salvar escolhas</button>
      <button v-else type="button" :class="[choice, 'bg-white text-stone-900']" @click="detailed = true">Preferências</button>
    </div>
  </section>
</template>
