<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import {
  applyCoupon,
  cart,
  cartTotalCents,
  ensureCart,
  formatCents,
  removeCartItem,
  removeCoupon,
  resolveMediaUrl,
  updateCartItemQty,
} from '../lib/api'
import { notify } from '../lib/ui'

const error = ref('')
const loading = ref(true)
const couponCode = ref('')
const couponBusy = ref(false)
const couponError = ref('')

const total = computed(() => cartTotalCents(cart.value))

onMounted(async () => {
  try {
    await ensureCart()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao carregar carrinho'
  } finally {
    loading.value = false
  }
})

async function setQty(itemId: string, qty: number) {
  error.value = ''
  try {
    await updateCartItemQty(itemId, qty)
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao atualizar quantidade'
  }
}

async function remove(itemId: string) {
  error.value = ''
  try {
    await removeCartItem(itemId)
    notify('Item removido do carrinho')
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao remover item'
  }
}

async function handleApplyCoupon() {
  if (!couponCode.value.trim()) return
  couponBusy.value = true
  couponError.value = ''
  try {
    await applyCoupon(couponCode.value)
    notify(`Cupom ${couponCode.value.trim().toUpperCase()} aplicado`, 'success')
    couponCode.value = ''
  } catch (err) {
    couponError.value = err instanceof Error ? err.message : 'Cupom inválido'
  } finally {
    couponBusy.value = false
  }
}

async function handleRemoveCoupon() {
  couponBusy.value = true
  couponError.value = ''
  try {
    await removeCoupon()
    notify('Cupom removido')
  } catch (err) {
    couponError.value = err instanceof Error ? err.message : 'Erro ao remover cupom'
  } finally {
    couponBusy.value = false
  }
}
</script>

<template>
  <div class="space-y-8">
    <div class="flex flex-wrap items-end justify-between gap-4 pb-5 border-b border-stone-200">
      <div>
        <p class="text-xs font-mono uppercase tracking-widest text-stone-400">Sacola</p>
        <h1 class="text-3xl font-bold tracking-tight text-stone-900 mt-1">Seu Carrinho</h1>
      </div>
      <router-link to="/catalog" class="text-xs font-mono uppercase text-stone-500 hover:text-stone-900">
        ← Continuar comprando
      </router-link>
    </div>

    <div v-if="error" class="rounded-2xl bg-red-50 border border-red-200 text-red-700 px-4 py-3 text-sm">
      {{ error }}
    </div>

    <div v-if="loading" class="text-sm text-stone-500">Carregando carrinho...</div>

    <div
      v-else-if="!cart || cart.items.length === 0"
      class="bg-white rounded-3xl border border-stone-200 p-14 text-center space-y-4"
    >
      <p class="font-semibold text-stone-900">Seu carrinho está vazio.</p>
      <p class="text-sm text-stone-500">Adicione produtos do catálogo para iniciar o pedido.</p>
      <router-link
        to="/catalog"
        class="inline-block rounded-xl bg-stone-900 hover:bg-stone-800 text-white px-6 py-2.5 text-sm font-semibold transition-colors"
      >
        Explorar catálogo
      </router-link>
    </div>

    <div v-else class="grid grid-cols-1 lg:grid-cols-3 gap-8 items-start">
      <div class="lg:col-span-2 bg-white rounded-3xl border border-stone-200 divide-y divide-stone-100">
        <div
          v-for="item in cart.items"
          :key="item.id"
          class="p-5 sm:p-6 flex flex-wrap items-center justify-between gap-4"
        >
          <div class="flex items-center gap-4 min-w-0">
            <router-link
              :to="`/p/${item.product_slug}`"
              class="w-16 h-16 rounded-xl bg-stone-100 border border-stone-200/80 overflow-hidden shrink-0 flex items-center justify-center"
            >
              <img
                v-if="item.image_url"
                :src="resolveMediaUrl(item.image_url)"
                :alt="item.product_title"
                class="w-full h-full object-cover"
              />
              <svg
                v-else
                class="w-5 h-5 text-stone-300"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
              >
                <rect x="3" y="3" width="18" height="18" rx="2" />
                <circle cx="8.5" cy="8.5" r="1.5" />
                <path d="m21 15-5-5L5 21" />
              </svg>
            </router-link>

            <div class="min-w-0">
              <router-link
                :to="`/p/${item.product_slug}`"
                class="font-semibold text-stone-900 hover:text-red-700 transition-colors"
              >
                {{ item.product_title }}
              </router-link>
              <div class="text-xs text-stone-500 mt-0.5">
                {{ item.variant_title }} · <span class="font-mono">{{ item.sku }}</span>
              </div>
              <div class="text-xs font-mono text-stone-400 mt-1 tabular-nums">
                {{ formatCents(item.unit_price_cents) }} / un.
              </div>
            </div>
          </div>

          <div class="flex items-center gap-4">
            <div class="inline-flex items-center border border-stone-200 bg-stone-50 rounded-xl overflow-hidden">
              <button
                type="button"
                class="w-8 h-8 flex items-center justify-center text-sm hover:bg-stone-200/70 cursor-pointer transition-colors"
                @click="setQty(item.id, item.quantity - 1)"
              >
                −
              </button>
              <span class="px-3 text-sm font-mono font-medium">{{ item.quantity }}</span>
              <button
                type="button"
                :disabled="item.quantity >= item.available_stock"
                class="w-8 h-8 flex items-center justify-center text-sm hover:bg-stone-200/70 disabled:opacity-35 cursor-pointer transition-colors"
                @click="setQty(item.id, item.quantity + 1)"
              >
                +
              </button>
            </div>

            <span class="font-mono font-semibold text-stone-900 w-24 text-right tabular-nums">
              {{ formatCents(item.line_total_cents) }}
            </span>

            <button
              type="button"
              class="text-xs text-stone-400 hover:text-red-700 cursor-pointer transition-colors"
              @click="remove(item.id)"
            >
              Remover
            </button>
          </div>
        </div>
      </div>

      <aside class="lg:sticky lg:top-28 bg-white rounded-3xl border border-stone-200 p-6 space-y-5">
        <h2 class="font-semibold text-stone-900">Resumo do pedido</h2>

        <!-- Coupon -->
        <div class="space-y-2">
          <div
            v-if="cart.discount_code"
            class="flex items-center justify-between rounded-xl bg-emerald-50 border border-emerald-200 px-3.5 py-2 text-xs"
          >
            <span class="font-mono font-semibold text-emerald-800">{{ cart.discount_code }}</span>
            <button
              type="button"
              :disabled="couponBusy"
              class="text-emerald-800 hover:underline font-medium cursor-pointer"
              @click="handleRemoveCoupon"
            >
              Remover
            </button>
          </div>
          <form v-else class="flex gap-2" @submit.prevent="handleApplyCoupon">
            <input
              v-model="couponCode"
              type="text"
              placeholder="Cupom de desconto"
              class="flex-1 rounded-xl border border-stone-300 bg-white px-3 py-2 text-xs font-mono uppercase placeholder:normal-case placeholder:font-sans focus:outline-none focus:ring-2 focus:ring-stone-900"
            />
            <button
              type="submit"
              :disabled="couponBusy || !couponCode.trim()"
              class="rounded-xl border border-stone-300 hover:border-stone-900 disabled:opacity-40 px-3.5 py-2 text-xs font-semibold text-stone-900 cursor-pointer transition-colors"
            >
              Aplicar
            </button>
          </form>
          <p v-if="couponError" class="text-xs text-red-700">{{ couponError }}</p>
        </div>

        <div class="space-y-2 text-sm pt-2 border-t border-stone-100">
          <div class="flex justify-between text-stone-600">
            <span>Subtotal ({{ cart.items_count }} item(ns))</span>
            <span class="font-mono tabular-nums">{{ formatCents(cart.subtotal_cents) }}</span>
          </div>
          <div
            v-if="cart.discount_cents && cart.discount_cents > 0"
            class="flex justify-between text-emerald-700"
          >
            <span>Desconto</span>
            <span class="font-mono tabular-nums">−{{ formatCents(cart.discount_cents) }}</span>
          </div>
          <div class="flex justify-between items-baseline pt-3 border-t border-stone-100">
            <span class="font-semibold text-stone-900">Total</span>
            <span class="font-mono text-xl font-bold text-stone-900 tabular-nums">
              {{ formatCents(total) }}
            </span>
          </div>
        </div>

        <router-link
          to="/checkout"
          class="block text-center rounded-xl bg-stone-900 hover:bg-stone-800 text-white font-semibold py-3 text-sm transition-colors"
        >
          Ir para o Checkout →
        </router-link>
      </aside>
    </div>
  </div>
</template>
