<script setup lang="ts">
import ProductShelf from '../components/ProductShelf.vue'
import { favorites } from '../lib/saved'
</script>

<template>
  <div class="space-y-8">
    <header class="space-y-2">
      <h1 class="text-3xl sm:text-4xl font-bold tracking-tight text-stone-900">Favoritos</h1>
      <p class="text-sm text-stone-500">Guardados neste navegador.</p>
    </header>
    <ProductShelf v-if="favorites.length" :slugs="favorites" />
    <div v-else class="rounded-2xl bg-white border border-stone-200 p-12 text-center space-y-3">
      <p class="text-stone-600">Toque no coração de um produto para guardá-lo aqui.</p>
      <router-link to="/catalog" class="inline-block rounded-xl bg-red-700 text-on-primary px-5 py-2.5 text-sm font-semibold">Ver o catálogo</router-link>
    </div>
  </div>
</template>
