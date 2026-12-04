<script setup lang="ts">
import { ref, watch } from 'vue'
import ProductCard from './ProductCard.vue'
import { getProduct, type ProductDetail } from '../lib/api'

const props = defineProps<{ slugs: string[] }>()

const products = ref<ProductDetail[]>([])
const loading = ref(true)

watch(
  () => props.slugs.join(','),
  async () => {
    const results = await Promise.allSettled(props.slugs.map((slug) => getProduct(slug)))
    // Produtos que saíram da loja simplesmente não aparecem.
    products.value = results.flatMap((result) => (result.status === 'fulfilled' ? [result.value] : []))
    loading.value = false
  },
  { immediate: true },
)
</script>

<template>
  <p v-if="loading" class="text-sm text-stone-500">Carregando...</p>
  <div v-else class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
    <ProductCard v-for="item in products" :key="item.id" :product="item" />
  </div>
</template>
