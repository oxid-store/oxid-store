<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import ProductCard from '../components/ProductCard.vue'
import {
  cheapestVariant,
  collections,
  listProducts,
  manufacturers,
  type ProductDetail,
} from '../lib/api'

const route = useRoute()
const router = useRouter()

const products = ref<ProductDetail[]>([])
const total = ref(0)
const page = ref(1)
const perPage = 12
const searchInput = ref('')
const sortBy = ref<'featured' | 'price-asc' | 'price-desc' | 'title'>('featured')
const loading = ref(true)
const error = ref('')

const activeSlug = computed(() =>
  typeof route.params.slug === 'string' ? route.params.slug : '',
)

const activeManufacturerSlug = computed(() =>
  typeof route.query.manufacturer === 'string' ? route.query.manufacturer : '',
)

const activeCollection = computed(
  () => collections.value.find((c) => c.slug === activeSlug.value) ?? null,
)

const activeManufacturer = computed(
  () => manufacturers.value.find((m) => m.slug === activeManufacturerSlug.value) ?? null,
)

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / perPage)))

const sortedProducts = computed(() => {
  const list = [...products.value]
  if (sortBy.value === 'price-asc') {
    list.sort((a, b) => (cheapestVariant(a)?.price_cents ?? 0) - (cheapestVariant(b)?.price_cents ?? 0))
  } else if (sortBy.value === 'price-desc') {
    list.sort((a, b) => (cheapestVariant(b)?.price_cents ?? 0) - (cheapestVariant(a)?.price_cents ?? 0))
  } else if (sortBy.value === 'title') {
    list.sort((a, b) => a.title.localeCompare(b.title))
  }
  return list
})

async function fetchCatalog() {
  loading.value = true
  error.value = ''
  try {
    const q = typeof route.query.q === 'string' ? route.query.q : ''
    searchInput.value = q
    const res = await listProducts({
      search: q || undefined,
      collection: activeSlug.value || undefined,
      manufacturer: activeManufacturerSlug.value || undefined,
      page: page.value,
      perPage,
    })
    products.value = res.items
    total.value = res.total
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao carregar catálogo'
  } finally {
    loading.value = false
  }
}

watch(
  () => [route.params.slug, route.query.q, route.query.manufacturer],
  () => {
    page.value = 1
    fetchCatalog()
  },
  { immediate: true },
)

watch(page, fetchCatalog)

function applySearch() {
  const q = searchInput.value.trim()
  const query: Record<string, string> = {}
  if (q) query.q = q
  if (activeManufacturerSlug.value) query.manufacturer = activeManufacturerSlug.value
  router.push({
    path: activeSlug.value ? `/c/${activeSlug.value}` : '/catalog',
    query,
  })
}

function selectManufacturer(event: Event) {
  const slug = (event.target as HTMLSelectElement).value
  const query: Record<string, string> = {}
  if (typeof route.query.q === 'string' && route.query.q.trim()) query.q = route.query.q.trim()
  if (slug) query.manufacturer = slug
  router.push({
    path: activeSlug.value ? `/c/${activeSlug.value}` : '/catalog',
    query,
  })
}

function clearFilters() {
  searchInput.value = ''
  router.push('/catalog')
}
</script>

<template>
  <div class="space-y-8">
    <!-- Breadcrumb -->
    <nav class="flex items-center gap-2 text-xs font-mono text-stone-400">
      <router-link to="/" class="hover:text-stone-900 transition-colors">Início</router-link>
      <span>/</span>
      <router-link
        v-if="activeCollection"
        to="/catalog"
        class="hover:text-stone-900 transition-colors"
      >
        Catálogo
      </router-link>
      <span v-if="activeCollection">/</span>
      <span class="text-stone-700">{{ activeCollection ? activeCollection.name : 'Catálogo' }}</span>
    </nav>

    <!-- Header -->
    <section class="flex flex-col lg:flex-row lg:items-end justify-between gap-6 pb-6 border-b border-stone-200">
      <div class="space-y-2">
        <div class="flex items-center gap-2.5">
          <h1 class="text-3xl sm:text-4xl font-bold tracking-tight text-stone-900">
            {{ activeCollection ? activeCollection.name : 'Catálogo completo' }}
          </h1>
          <span class="text-xs font-mono bg-stone-200/70 text-stone-600 px-2.5 py-0.5 rounded-full">
            {{ total }}
          </span>
        </div>
        <p v-if="activeCollection?.description" class="text-sm text-stone-500 max-w-xl">
          {{ activeCollection.description }}
        </p>
        <p v-else-if="activeManufacturer" class="text-sm text-stone-500">
          Fabricante: <strong class="text-stone-900">{{ activeManufacturer.name }}</strong>
        </p>
        <p v-else-if="route.query.q" class="text-sm text-stone-500">
          Resultados para <strong class="text-stone-900">"{{ route.query.q }}"</strong>
        </p>
      </div>

      <form class="flex gap-2 w-full lg:w-96" @submit.prevent="applySearch">
        <input
          v-model="searchInput"
          type="search"
          placeholder="Buscar por nome ou SKU..."
          class="flex-1 rounded-xl border border-stone-300 bg-white px-3.5 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900"
        />
        <button
          type="submit"
          class="rounded-xl bg-stone-900 hover:bg-stone-800 text-white px-4 py-2 text-sm font-semibold cursor-pointer transition-colors"
        >
          Buscar
        </button>
      </form>
    </section>

    <!-- Filter bar -->
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex flex-wrap items-center gap-1.5">
        <router-link
          to="/catalog"
          class="px-3.5 py-1.5 rounded-full text-xs font-medium transition-colors border"
          :class="
            !activeSlug
              ? 'bg-stone-900 text-white border-stone-900'
              : 'bg-white text-stone-600 border-stone-200 hover:border-stone-400'
          "
        >
          Todos
        </router-link>
        <router-link
          v-for="col in collections"
          :key="col.id"
          :to="`/c/${col.slug}`"
          class="px-3.5 py-1.5 rounded-full text-xs font-medium transition-colors border"
          :class="
            activeSlug === col.slug
              ? 'bg-stone-900 text-white border-stone-900'
              : 'bg-white text-stone-600 border-stone-200 hover:border-stone-400'
          "
        >
          {{ col.name }}
        </router-link>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <select
          v-if="manufacturers.length > 0"
          :value="activeManufacturerSlug"
          aria-label="Filtrar por fabricante"
          class="rounded-full border border-stone-200 bg-white px-3.5 py-1.5 text-xs font-medium text-stone-700 focus:outline-none focus:ring-2 focus:ring-stone-900 cursor-pointer"
          @change="selectManufacturer"
        >
          <option value="">Todos os fabricantes</option>
          <option v-for="m in manufacturers" :key="m.id" :value="m.slug">{{ m.name }}</option>
        </select>

        <select
          v-model="sortBy"
          aria-label="Ordenar produtos"
          class="rounded-full border border-stone-200 bg-white px-3.5 py-1.5 text-xs font-medium text-stone-700 focus:outline-none focus:ring-2 focus:ring-stone-900 cursor-pointer"
        >
          <option value="featured">Destaques</option>
          <option value="price-asc">Menor preço</option>
          <option value="price-desc">Maior preço</option>
          <option value="title">Nome (A–Z)</option>
        </select>
      </div>
    </div>

    <div v-if="error" class="rounded-2xl bg-red-50 border border-red-200 text-red-700 px-5 py-4 text-sm">
      {{ error }}
    </div>

    <!-- Loading skeletons -->
    <div v-if="loading" class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
      <div
        v-for="n in 6"
        :key="n"
        class="bg-white rounded-2xl border border-stone-200 overflow-hidden animate-pulse"
      >
        <div class="aspect-[4/3] bg-stone-200/70" />
        <div class="p-5 space-y-3">
          <div class="h-3 w-20 bg-stone-200 rounded" />
          <div class="h-5 w-3/4 bg-stone-200 rounded" />
          <div class="h-4 w-full bg-stone-100 rounded" />
        </div>
      </div>
    </div>

    <div
      v-else-if="sortedProducts.length === 0"
      class="rounded-2xl bg-white border border-stone-200 p-14 text-center space-y-4"
    >
      <p class="font-semibold text-stone-900">Nenhum produto encontrado</p>
      <p class="text-sm text-stone-500">
        Tente ajustar os termos da busca ou explorar outra coleção.
      </p>
      <button
        type="button"
        class="rounded-xl bg-stone-900 hover:bg-stone-800 text-white px-5 py-2.5 text-xs font-semibold cursor-pointer"
        @click="clearFilters"
      >
        Limpar filtros
      </button>
    </div>

    <template v-else>
      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
        <ProductCard v-for="product in sortedProducts" :key="product.id" :product="product" />
      </div>

      <!-- Pagination -->
      <div v-if="totalPages > 1" class="flex items-center justify-center gap-3 pt-4">
        <button
          type="button"
          :disabled="page <= 1"
          class="rounded-xl border border-stone-300 bg-white hover:border-stone-900 disabled:opacity-40 px-4 py-2 text-xs font-semibold text-stone-800 cursor-pointer transition-colors"
          @click="page--"
        >
          ← Anterior
        </button>
        <span class="text-xs font-mono text-stone-500">
          Página {{ page }} de {{ totalPages }}
        </span>
        <button
          type="button"
          :disabled="page >= totalPages"
          class="rounded-xl border border-stone-300 bg-white hover:border-stone-900 disabled:opacity-40 px-4 py-2 text-xs font-semibold text-stone-800 cursor-pointer transition-colors"
          @click="page++"
        >
          Próxima →
        </button>
      </div>
    </template>
  </div>
</template>
