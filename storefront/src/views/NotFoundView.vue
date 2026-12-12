<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { useRouter } from 'vue-router'
import { openSearch } from '../lib/ui'

const router = useRouter()
const term = ref('')

// O servidor não conhece as rotas do tema: pede aos buscadores para não guardar esta tela.
const robots = document.createElement('meta')
robots.name = 'robots'
robots.content = 'noindex'
document.head.appendChild(robots)
onBeforeUnmount(() => robots.remove())

function search() {
  router.push({ path: '/catalog', query: term.value.trim() ? { q: term.value.trim() } : {} })
}
</script>

<template>
  <div class="max-w-xl mx-auto text-center space-y-6 py-12">
    <p class="text-7xl font-bold tracking-tight text-stone-300">404</p>
    <h1 class="text-2xl font-bold text-stone-900">Não encontramos esta página</h1>
    <p class="text-sm text-stone-500">O endereço pode ter mudado. Procure o produto ou volte para o início.</p>
    <form class="flex gap-2" @submit.prevent="search">
      <input v-model="term" type="search" aria-label="Buscar produtos" placeholder="Buscar produtos" class="flex-1 rounded-xl border border-stone-300 bg-white px-3.5 py-2.5 text-sm" />
      <button type="submit" class="rounded-xl bg-red-700 text-on-primary px-5 text-sm font-semibold cursor-pointer">Buscar</button>
    </form>
    <div class="flex justify-center gap-5 text-sm">
      <router-link to="/" class="underline underline-offset-4">Ir para o início</router-link>
      <button type="button" class="underline underline-offset-4 cursor-pointer" @click="openSearch">Busca rápida</button>
    </div>
  </div>
</template>
