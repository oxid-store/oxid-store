<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import FavoriteButton from '../components/FavoriteButton.vue'
import ProductCard from '../components/ProductCard.vue'
import ProductShelf from '../components/ProductShelf.vue'
import SubscribeBox from '../components/SubscribeBox.vue'
import {
  addToCart,
  discountPercent,
  formatCents,
  getProduct,
  listProducts,
  onSale,
  resolveMediaUrl,
  swatchColor,
  type ProductDetail,
  priceRequestLink,
  isWebLink,
  isWhatsAppLink,
} from '../lib/api'
import { recent, rememberViewed } from '../lib/saved'
import { notify, openCartDrawer } from '../lib/ui'

const route = useRoute()

const product = ref<ProductDetail | null>(null)
const related = ref<ProductDetail[]>([])
const selectedVariantId = ref<string>('')
const selectedImageUrl = ref<string>('')
const quantity = ref(1)
const loading = ref(true)
const adding = ref(false)
const error = ref('')

const selectedVariant = computed(
  () => product.value?.variants.find((v) => v.id === selectedVariantId.value) ?? null,
)

const galleryImages = computed(() => {
  if (!product.value) return []
  const urls = new Set<string>()
  const list: string[] = []
  for (const img of product.value.images) {
    const u = resolveMediaUrl(img.url)
    if (u && !urls.has(u)) {
      urls.add(u)
      list.push(u)
    }
  }
  for (const v of product.value.variants) {
    const u = resolveMediaUrl(v.image_url)
    if (u && !urls.has(u)) {
      urls.add(u)
      list.push(u)
    }
  }
  return list
})

const viewedBefore = computed(() => recent.value.filter((slug) => slug !== product.value?.slug).slice(0, 3))

const salePct = computed(() => discountPercent(selectedVariant.value))

function selectVariant(variantId: string) {
  selectedVariantId.value = variantId
  quantity.value = 1
  const v = product.value?.variants.find((x) => x.id === variantId)
  if (v?.image_url) {
    selectedImageUrl.value = resolveMediaUrl(v.image_url)
  } else if (product.value?.images[0]?.url) {
    selectedImageUrl.value = resolveMediaUrl(product.value.images[0].url)
  }
}

const previewToken = computed(() =>
  typeof route.query.preview === 'string' ? route.query.preview : '',
)

async function loadProduct(slug: string) {
  loading.value = true
  error.value = ''
  product.value = null
  related.value = []
  quantity.value = 1
  try {
    const p = await getProduct(slug, previewToken.value || undefined)
    if (!previewToken.value) rememberViewed(p.slug)
    product.value = p
    const firstInStock = p.variants.find((v) => v.available_stock > 0) ?? p.variants[0]
    selectedVariantId.value = firstInStock?.id ?? ''
    selectedImageUrl.value = resolveMediaUrl(firstInStock?.image_url || p.images[0]?.url || '')

    const colSlug = p.collections?.[0]?.slug
    listProducts({ collection: colSlug, perPage: 4 })
      .then((res) => {
        related.value = res.items.filter((item) => item.id !== p.id).slice(0, 3)
      })
      .catch(() => {})
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Produto não encontrado'
  } finally {
    loading.value = false
  }
}

watch(
  () => route.params.slug,
  (slug) => {
    if (typeof slug === 'string' && slug) {
      loadProduct(slug)
    }
  },
  { immediate: true },
)

async function handleAddToCart() {
  if (!selectedVariant.value || !product.value) return
  adding.value = true
  error.value = ''
  try {
    await addToCart(selectedVariant.value.id, quantity.value)
    notify(`${product.value.title} adicionado ao carrinho`, 'success')
    openCartDrawer()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Não foi possível adicionar'
    notify(error.value, 'error')
  } finally {
    adding.value = false
  }
}
</script>

<template>
  <div class="space-y-14">
    <p
      v-if="previewToken && product"
      class="rounded border border-amber-300 bg-amber-50 px-4 py-3 text-sm text-amber-900"
      role="status"
    >
      Pré-visualização: só quem tem este link vê esta página. Ela fica ativa por 1 hora e não vale para compra.
    </p>
    <!-- Breadcrumb -->
    <nav class="flex flex-wrap items-center gap-2 text-xs font-mono text-stone-400">
      <router-link to="/" class="hover:text-stone-900 transition-colors">Início</router-link>
      <span>/</span>
      <router-link
        v-if="product?.collections?.[0]"
        :to="`/c/${product.collections[0].slug}`"
        class="hover:text-stone-900 transition-colors"
      >
        {{ product.collections[0].name }}
      </router-link>
      <router-link v-else to="/catalog" class="hover:text-stone-900 transition-colors">
        Catálogo
      </router-link>
      <span v-if="product">/</span>
      <span v-if="product" class="text-stone-700 truncate max-w-xs">{{ product.title }}</span>
    </nav>

    <!-- Loading skeleton -->
    <div v-if="loading" class="grid grid-cols-1 lg:grid-cols-2 gap-10 animate-pulse">
      <div class="aspect-square rounded-3xl bg-stone-200/70" />
      <div class="bg-white rounded-3xl border border-stone-200 p-8 space-y-5">
        <div class="h-4 w-24 bg-stone-200 rounded" />
        <div class="h-8 w-2/3 bg-stone-200 rounded" />
        <div class="h-16 w-full bg-stone-100 rounded" />
        <div class="h-10 w-36 bg-stone-200 rounded" />
        <div class="h-12 w-full bg-stone-200 rounded-xl" />
      </div>
    </div>

    <!-- Error / Not Found -->
    <div
      v-else-if="!product"
      class="rounded-2xl bg-white border border-stone-200 p-12 text-center space-y-4"
    >
      <p class="font-semibold text-stone-900">{{ error || 'Produto não encontrado.' }}</p>
      <router-link
        to="/catalog"
        class="inline-block rounded-xl bg-stone-900 text-white px-5 py-2.5 text-sm font-semibold"
      >
        Voltar para o catálogo
      </router-link>
    </div>

    <!-- Product Layout -->
    <div v-else class="grid grid-cols-1 lg:grid-cols-12 gap-8 lg:gap-12 items-start">
      <!-- Gallery -->
      <div class="lg:col-span-7 space-y-3">
        <div class="relative aspect-square rounded-3xl bg-white border border-stone-200 overflow-hidden flex items-center justify-center">
          <img
            v-if="selectedImageUrl"
            :src="selectedImageUrl"
            :alt="product.title"
            class="w-full h-full object-cover"
          />
          <span v-else class="text-xs font-mono text-stone-400 uppercase">Sem imagem</span>

          <span
            v-if="salePct > 0"
            class="absolute top-4 left-4 px-3 py-1 rounded-full bg-red-700 text-white text-xs font-mono font-semibold"
          >
            -{{ salePct }}% OFF
          </span>
        </div>

        <div v-if="galleryImages.length > 1" class="flex gap-2.5 overflow-x-auto pb-1">
          <button
            v-for="imgUrl in galleryImages"
            :key="imgUrl"
            type="button"
            class="w-20 h-20 rounded-xl overflow-hidden border-2 cursor-pointer shrink-0 bg-white transition-all"
            :class="
              selectedImageUrl === imgUrl
                ? 'border-stone-900 ring-2 ring-stone-900/15'
                : 'border-stone-200 hover:border-stone-400 opacity-75 hover:opacity-100'
            "
            @click="selectedImageUrl = imgUrl"
          >
            <img :src="imgUrl" alt="" class="w-full h-full object-cover" />
          </button>
        </div>
      </div>

      <!-- Purchase Card -->
      <div class="lg:col-span-5 lg:sticky lg:top-28 bg-white rounded-3xl border border-stone-200 p-6 sm:p-8 space-y-6">
        <div class="space-y-2">
          <div class="flex flex-wrap items-center gap-2 text-xs font-mono uppercase tracking-wider text-stone-400">
            <router-link
              v-if="product.manufacturer"
              :to="{ path: '/catalog', query: { manufacturer: product.manufacturer.slug } }"
              class="inline-flex items-center gap-1.5 text-stone-600 hover:text-red-700 transition-colors"
            >
              <img
                v-if="product.manufacturer.logo_url"
                :src="resolveMediaUrl(product.manufacturer.logo_url)"
                :alt="product.manufacturer.name"
                class="w-4 h-4 object-contain rounded-sm"
              />
              <span>{{ product.manufacturer.name }}</span>
            </router-link>
            <span v-else-if="product.brand">{{ product.brand }}</span>
            <a
              v-if="product.manufacturer?.website"
              :href="product.manufacturer.website"
              target="_blank"
              rel="noopener noreferrer"
              class="text-stone-400 hover:text-stone-700 transition-colors"
              title="Site do fabricante"
            >
              ↗
            </a>
            <span v-if="(product.manufacturer || product.brand) && product.collections?.[0]">·</span>
            <router-link
              v-if="product.collections?.[0]"
              :to="`/c/${product.collections[0].slug}`"
              class="hover:text-red-700 transition-colors"
            >
              {{ product.collections[0].name }}
            </router-link>
          </div>
          <div class="flex items-start justify-between gap-3">
            <h1 class="text-2xl sm:text-3xl font-bold tracking-tight text-stone-900 leading-tight">
              {{ product.title }}
            </h1>
            <FavoriteButton :slug="product.slug" :title="product.title" />
          </div>
          <p v-if="product.description" class="text-stone-600 text-sm leading-relaxed pt-1">
            {{ product.description }}
          </p>
        </div>

        <!-- Price & Stock -->
        <div v-if="selectedVariant && !product.subscription_only && !product.price_on_request" class="flex flex-wrap items-baseline justify-between gap-3 pt-5 border-t border-stone-100">
          <div class="flex items-baseline gap-2.5">
            <span class="text-3xl font-mono font-bold text-stone-900 tabular-nums">
              {{ formatCents(selectedVariant.price_cents) }}
            </span>
            <span
              v-if="onSale(selectedVariant) && selectedVariant.compare_at_price_cents"
              class="text-sm font-mono text-stone-400 line-through tabular-nums"
            >
              {{ formatCents(selectedVariant.compare_at_price_cents) }}
            </span>
          </div>

          <span
            class="inline-flex items-center gap-1.5 text-xs font-mono px-2.5 py-1 rounded-full border"
            :class="
              selectedVariant.available_stock > 0
                ? 'bg-emerald-50 text-emerald-800 border-emerald-200'
                : 'bg-red-50 text-red-700 border-red-200'
            "
          >
            <span
              class="w-1.5 h-1.5 rounded-full"
              :class="selectedVariant.available_stock > 0 ? 'bg-emerald-600' : 'bg-red-600'"
            />
            {{
              selectedVariant.available_stock > 0
                ? `${selectedVariant.available_stock} em estoque`
                : 'Sem estoque'
            }}
          </span>
        </div>

        <!-- Variant Selector -->
        <div v-if="product.variants.length > 0" class="space-y-2.5">
          <div class="flex items-center justify-between text-xs font-mono">
            <span class="uppercase tracking-wider text-stone-500">Opção</span>
            <span v-if="selectedVariant" class="text-stone-400">
              SKU: {{ selectedVariant.sku }}<template v-if="selectedVariant.gtin"> · EAN: {{ selectedVariant.gtin }}</template>
            </span>
          </div>
          <div class="flex flex-wrap gap-2">
            <button
              v-for="v in product.variants"
              :key="v.id"
              type="button"
              class="inline-flex items-center gap-2 px-3.5 py-2 rounded-xl border text-sm font-medium transition-all cursor-pointer"
              :class="[
                selectedVariantId === v.id
                  ? 'border-stone-900 bg-stone-900 text-white'
                  : 'border-stone-300 bg-white text-stone-700 hover:border-stone-900',
                v.available_stock <= 0 ? 'opacity-50 line-through' : '',
              ]"
              @click="selectVariant(v.id)"
            >
              <span
                v-if="swatchColor(v)"
                class="w-3.5 h-3.5 rounded-full border border-stone-300 shrink-0"
                :style="{ backgroundColor: swatchColor(v)! }"
              />
              <span>{{ v.title }}</span>
            </button>
          </div>
        </div>

        <!-- Quantity + CTA -->
        <div v-if="product.price_on_request" class="space-y-3 pt-1">
          <p class="text-2xl font-semibold text-stone-900">Preço sob consulta</p>
          <a
            v-if="priceRequestLink(product)"
            :href="priceRequestLink(product)!"
            :target="isWebLink(priceRequestLink(product)!) ? '_blank' : undefined"
            :rel="isWebLink(priceRequestLink(product)!) ? 'noopener noreferrer' : undefined"
            class="block text-center rounded-xl bg-emerald-700 hover:bg-emerald-800 text-white font-semibold py-3 px-5 text-sm transition-colors"
          >
            {{ isWhatsAppLink(priceRequestLink(product)!) ? 'Consultar no WhatsApp' : 'Consultar o preço' }}
          </a>
        </div>

        <div v-else-if="!product.subscription_only" class="flex items-stretch gap-3 pt-1">
          <div class="inline-flex items-center border border-stone-300 rounded-xl bg-stone-50 overflow-hidden">
            <button
              type="button"
              :disabled="quantity <= 1"
              class="w-10 h-full flex items-center justify-center text-stone-700 hover:bg-stone-200/70 disabled:opacity-35 cursor-pointer transition-colors"
              @click="quantity = Math.max(1, quantity - 1)"
            >
              −
            </button>
            <span class="w-10 text-center text-sm font-mono font-semibold">{{ quantity }}</span>
            <button
              type="button"
              :disabled="!selectedVariant || quantity >= selectedVariant.available_stock"
              class="w-10 h-full flex items-center justify-center text-stone-700 hover:bg-stone-200/70 disabled:opacity-35 cursor-pointer transition-colors"
              @click="quantity = Math.min(selectedVariant?.available_stock || 1, quantity + 1)"
            >
              +
            </button>
          </div>

          <button
            type="button"
            :disabled="!!previewToken || adding || !selectedVariant || selectedVariant.available_stock <= 0"
            class="flex-1 rounded-xl bg-stone-900 hover:bg-stone-800 disabled:opacity-40 text-white font-semibold py-3 px-5 text-sm transition-colors cursor-pointer"
            @click="handleAddToCart"
          >
            {{
              adding
                ? 'Adicionando...'
                : selectedVariant && selectedVariant.available_stock <= 0
                  ? 'Produto esgotado'
                  : 'Adicionar ao Carrinho'
            }}
          </button>
        </div>

        <SubscribeBox :variant-ids="product.variants.map((v) => v.id)" :only="product.subscription_only" />

        <div v-if="error" class="rounded-xl bg-red-50 border border-red-200 text-red-700 px-3.5 py-2.5 text-sm">
          {{ error }}
        </div>

        <!-- Mini info strip -->
        <div class="pt-4 border-t border-stone-100 grid grid-cols-2 gap-3 text-xs text-stone-500">
          <div class="flex items-center gap-2">
            <span class="w-1.5 h-1.5 rounded-full bg-red-600" />
            <span>Pagamento via Pix</span>
          </div>
          <div class="flex items-center gap-2">
            <span class="w-1.5 h-1.5 rounded-full bg-stone-400" />
            <span>Reserva garantida</span>
          </div>
        </div>
      </div>
    </div>

    <!-- Related products -->
    <section v-if="related.length > 0" class="space-y-6 pt-6 border-t border-stone-200">
      <div class="flex items-end justify-between">
        <div>
          <p class="text-xs font-mono uppercase tracking-widest text-stone-400">Continue explorando</p>
          <h2 class="text-xl sm:text-2xl font-bold tracking-tight text-stone-900 mt-1">
            Você também pode gostar
          </h2>
        </div>
        <router-link to="/catalog" class="text-xs font-mono uppercase text-stone-500 hover:text-red-700">
          Ver catálogo →
        </router-link>
      </div>

      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
        <ProductCard v-for="item in related" :key="item.id" :product="item" />
      </div>
    </section>

    <section v-if="product && viewedBefore.length" class="space-y-6 pt-6 border-t border-stone-200">
      <h2 class="text-xl sm:text-2xl font-bold tracking-tight text-stone-900">Vistos recentemente</h2>
      <ProductShelf :slugs="viewedBefore" />
    </section>
  </div>
</template>
