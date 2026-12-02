<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { api, formatCents, type Paginated, type ProductDetail } from '../lib/api'

const products = ref<ProductDetail[]>([])
const search = ref('')
const loading = ref(true)
const error = ref('')

function minPrice(product: ProductDetail): number | null {
  if (!product.variants.length) return null
  return Math.min(...product.variants.map((v) => v.price_cents))
}

function totalStock(product: ProductDetail): number {
  return product.variants.reduce((acc, v) => acc + v.available_stock, 0)
}

async function loadProducts() {
  loading.value = true
  error.value = ''
  try {
    const qs = search.value.trim()
      ? `?search=${encodeURIComponent(search.value.trim())}&per_page=40`
      : '?per_page=40'
    const res = await api<Paginated<ProductDetail>>(`/api/v1/storefront/products${qs}`)
    products.value = res.items
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao carregar catálogo'
  } finally {
    loading.value = false
  }
}

onMounted(loadProducts)
</script>

<template>
  <div class="space-y-10">
    <section class="flex flex-col md:flex-row md:items-end justify-between gap-6 pb-8 border-b border-stone-200">
      <div>
        <p class="text-xs font-mono uppercase tracking-widest text-stone-400">Catálogo Oficial</p>
        <h1 class="text-3xl sm:text-4xl font-bold tracking-tight text-stone-900 mt-2">
          Produtos em destaque
        </h1>
      </div>

      <form class="flex gap-2 w-full md:w-80" @submit.prevent="loadProducts">
        <input
          v-model="search"
          type="search"
          placeholder="Buscar produto..."
          class="flex-1 rounded-lg border border-stone-300 bg-white px-3.5 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900"
        />
        <button
          type="submit"
          class="rounded-lg bg-stone-900 hover:bg-stone-800 text-white px-4 py-2 text-sm font-medium cursor-pointer"
        >
          Buscar
        </button>
      </form>
    </section>

    <div v-if="error" class="rounded-xl bg-red-50 border border-red-200 text-red-700 px-4 py-3 text-sm">
      {{ error }}
    </div>

    <div v-if="loading" class="text-sm text-stone-500">Carregando vitrine...</div>

    <div
      v-else-if="products.length === 0"
      class="rounded-2xl bg-white border border-stone-200 p-12 text-center space-y-2"
    >
      <p class="font-medium text-stone-900">Nenhum produto ativo encontrado.</p>
      <p class="text-sm text-stone-500">Cadastre e ative produtos no Painel Admin para vê-los aqui.</p>
    </div>

    <div v-else class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
      <router-link
        v-for="product in products"
        :key="product.id"
        :to="`/p/${product.slug}`"
        class="group bg-white rounded-2xl border border-stone-200 overflow-hidden hover:border-stone-400 transition-all flex flex-col"
      >
        <div class="aspect-[4/3] bg-stone-100 overflow-hidden flex items-center justify-center">
          <img
            v-if="product.images[0]"
            :src="product.images[0].url"
            :alt="product.title"
            class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-300"
          />
          <span v-else class="text-xs font-mono text-stone-400 uppercase">Sem imagem</span>
        </div>

        <div class="p-5 flex-1 flex flex-col justify-between gap-4">
          <div>
            <h2 class="font-semibold text-stone-900 group-hover:text-red-700 transition-colors">
              {{ product.title }}
            </h2>
            <p v-if="product.description" class="text-sm text-stone-500 mt-1 line-clamp-2">
              {{ product.description }}
            </p>
          </div>

          <div class="flex items-center justify-between pt-3 border-t border-stone-100">
            <span class="font-mono font-semibold text-stone-900">
              {{ minPrice(product) !== null ? formatCents(minPrice(product)!) : 'Sob consulta' }}
            </span>
            <span
              class="text-xs font-mono"
              :class="totalStock(product) > 0 ? 'text-emerald-700' : 'text-stone-400'"
            >
              {{ totalStock(product) > 0 ? `${totalStock(product)} disp.` : 'Esgotado' }}
            </span>
          </div>
        </div>
      </router-link>
    </div>
  </div>
</template>
