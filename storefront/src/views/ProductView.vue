<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { addToCart, api, formatCents, type ProductDetail } from '../lib/api'

const route = useRoute()
const router = useRouter()

const product = ref<ProductDetail | null>(null)
const selectedVariantId = ref<string>('')
const selectedImageUrl = ref<string>('')
const quantity = ref(1)
const loading = ref(true)
const adding = ref(false)
const error = ref('')
const feedback = ref('')

const selectedVariant = computed(
  () => product.value?.variants.find((v) => v.id === selectedVariantId.value) ?? null,
)

function selectVariant(variantId: string) {
  selectedVariantId.value = variantId
  const v = product.value?.variants.find((x) => x.id === variantId)
  if (v?.image_url) {
    selectedImageUrl.value = v.image_url
  } else if (product.value?.images[0]?.url) {
    selectedImageUrl.value = product.value.images[0].url
  }
}

onMounted(async () => {
  loading.value = true
  try {
    const slug = String(route.params.slug)
    const p = await api<ProductDetail>(`/api/v1/storefront/products/${slug}`)
    product.value = p
    selectedVariantId.value = p.variants[0]?.id ?? ''
    selectedImageUrl.value = p.variants[0]?.image_url || p.images[0]?.url || ''
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Produto não encontrado'
  } finally {
    loading.value = false
  }
})

async function handleAddToCart() {
  if (!selectedVariant.value) return
  adding.value = true
  error.value = ''
  feedback.value = ''
  try {
    await addToCart(selectedVariant.value.id, quantity.value)
    feedback.value = 'Produto adicionado ao carrinho!'
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Não foi possível adicionar'
  } finally {
    adding.value = false
  }
}
</script>

<template>
  <div class="space-y-6">
    <router-link to="/" class="inline-block text-sm text-stone-500 hover:text-stone-900">
      ← Voltar para a vitrine
    </router-link>

    <div v-if="loading" class="text-sm text-stone-500">Carregando produto...</div>

    <div v-else-if="!product" class="rounded-xl bg-red-50 border border-red-200 text-red-700 p-4 text-sm">
      {{ error || 'Produto não encontrado.' }}
    </div>

    <div v-else class="grid grid-cols-1 lg:grid-cols-2 gap-10 items-start">
      <div class="space-y-3">
        <div class="aspect-square rounded-2xl bg-white border border-stone-200 overflow-hidden flex items-center justify-center">
          <img
            v-if="selectedImageUrl"
            :src="selectedImageUrl"
            :alt="product.title"
            class="w-full h-full object-cover"
          />
          <span v-else class="text-xs font-mono text-stone-400 uppercase">Sem imagem</span>
        </div>

        <div v-if="product.images.length > 1" class="flex gap-2 overflow-x-auto">
          <button
            v-for="img in product.images"
            :key="img.id"
            type="button"
            class="w-16 h-16 rounded-lg overflow-hidden border-2 cursor-pointer shrink-0"
            :class="selectedImageUrl === img.url ? 'border-stone-900' : 'border-stone-200'"
            @click="selectedImageUrl = img.url"
          >
            <img :src="img.url" alt="" class="w-full h-full object-cover" />
          </button>
        </div>
      </div>

      <div class="bg-white rounded-2xl border border-stone-200 p-6 sm:p-8 space-y-6">
        <div>
          <h1 class="text-2xl sm:text-3xl font-bold text-stone-900">{{ product.title }}</h1>
          <p v-if="product.description" class="text-stone-600 text-sm mt-3 leading-relaxed">
            {{ product.description }}
          </p>
        </div>

        <div v-if="selectedVariant" class="flex items-baseline justify-between pt-4 border-t border-stone-100">
          <span class="text-3xl font-mono font-bold text-stone-900">
            {{ formatCents(selectedVariant.price_cents) }}
          </span>
          <span
            class="text-xs font-mono"
            :class="selectedVariant.available_stock > 0 ? 'text-emerald-700' : 'text-red-600'"
          >
            {{
              selectedVariant.available_stock > 0
                ? `${selectedVariant.available_stock} em estoque`
                : 'Sem estoque'
            }}
          </span>
        </div>

        <div v-if="product.variants.length > 0" class="space-y-2">
          <label class="block text-xs font-mono uppercase text-stone-500">Opção / SKU</label>
          <div class="flex flex-wrap gap-2">
            <button
              v-for="v in product.variants"
              :key="v.id"
              type="button"
              class="px-3.5 py-2 rounded-lg border text-sm font-medium transition-colors cursor-pointer"
              :class="
                selectedVariantId === v.id
                  ? 'border-stone-900 bg-stone-900 text-white'
                  : 'border-stone-300 bg-white text-stone-700 hover:border-stone-900'
              "
              @click="selectVariant(v.id)"
            >
              {{ v.title }}
            </button>
          </div>
        </div>

        <div class="flex items-center gap-3">
          <input
            v-model.number="quantity"
            type="number"
            min="1"
            :max="selectedVariant?.available_stock || 1"
            class="w-20 rounded-lg border border-stone-300 px-3 py-2.5 text-sm font-mono text-center"
          />
          <button
            type="button"
            :disabled="adding || !selectedVariant || selectedVariant.available_stock <= 0"
            class="flex-1 rounded-lg bg-stone-900 hover:bg-stone-800 disabled:opacity-40 text-white font-semibold py-2.5 px-5 text-sm transition-colors cursor-pointer"
            @click="handleAddToCart"
          >
            {{ adding ? 'Adicionando...' : 'Adicionar ao Carrinho' }}
          </button>
        </div>

        <div v-if="error" class="rounded-lg bg-red-50 border border-red-200 text-red-700 px-3 py-2 text-sm">
          {{ error }}
        </div>
        <div
          v-if="feedback"
          class="rounded-lg bg-emerald-50 border border-emerald-200 text-emerald-800 px-3 py-2.5 text-sm flex items-center justify-between"
        >
          <span>{{ feedback }}</span>
          <button
            type="button"
            class="font-semibold underline cursor-pointer"
            @click="router.push('/cart')"
          >
            Ver carrinho →
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
