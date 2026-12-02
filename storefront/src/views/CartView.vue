<script setup lang="ts">
import { onMounted, ref } from 'vue'
import {
  cart,
  ensureCart,
  formatCents,
  removeCartItem,
  updateCartItemQty,
} from '../lib/api'

const error = ref('')
const loading = ref(true)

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
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao remover item'
  }
}
</script>

<template>
  <div class="space-y-8">
    <div>
      <h1 class="text-3xl font-bold tracking-tight text-stone-900">Seu Carrinho</h1>
      <p class="text-sm text-stone-500 mt-1">Revise os itens antes de finalizar o pedido.</p>
    </div>

    <div v-if="error" class="rounded-xl bg-red-50 border border-red-200 text-red-700 px-4 py-3 text-sm">
      {{ error }}
    </div>

    <div v-if="loading" class="text-sm text-stone-500">Carregando carrinho...</div>

    <div
      v-else-if="!cart || cart.items.length === 0"
      class="bg-white rounded-2xl border border-stone-200 p-12 text-center space-y-4"
    >
      <p class="text-stone-600">Seu carrinho está vazio.</p>
      <router-link
        to="/"
        class="inline-block rounded-lg bg-stone-900 text-white px-5 py-2.5 text-sm font-medium"
      >
        Explorar produtos
      </router-link>
    </div>

    <div v-else class="grid grid-cols-1 lg:grid-cols-3 gap-8 items-start">
      <div class="lg:col-span-2 bg-white rounded-2xl border border-stone-200 divide-y divide-stone-100">
        <div
          v-for="item in cart.items"
          :key="item.id"
          class="p-5 flex flex-wrap items-center justify-between gap-4"
        >
          <div>
            <router-link :to="`/p/${item.product_slug}`" class="font-semibold text-stone-900 hover:underline">
              {{ item.product_title }}
            </router-link>
            <div class="text-xs text-stone-500 mt-0.5">
              {{ item.variant_title }} · <span class="font-mono">{{ item.sku }}</span>
            </div>
            <div class="text-xs font-mono text-stone-500 mt-1">
              {{ formatCents(item.unit_price_cents) }} / un.
            </div>
          </div>

          <div class="flex items-center gap-3">
            <div class="inline-flex items-center border border-stone-300 rounded-lg overflow-hidden">
              <button
                type="button"
                class="px-2.5 py-1 text-sm hover:bg-stone-100 cursor-pointer"
                @click="setQty(item.id, item.quantity - 1)"
              >
                −
              </button>
              <span class="px-3 py-1 text-sm font-mono">{{ item.quantity }}</span>
              <button
                type="button"
                class="px-2.5 py-1 text-sm hover:bg-stone-100 cursor-pointer"
                @click="setQty(item.id, item.quantity + 1)"
              >
                +
              </button>
            </div>

            <span class="font-mono font-semibold text-stone-900 w-24 text-right">
              {{ formatCents(item.line_total_cents) }}
            </span>

            <button
              type="button"
              class="text-xs text-stone-400 hover:text-red-600 cursor-pointer"
              @click="remove(item.id)"
            >
              Remover
            </button>
          </div>
        </div>
      </div>

      <aside class="bg-white rounded-2xl border border-stone-200 p-6 space-y-5">
        <h2 class="font-semibold text-stone-900">Resumo</h2>
        <div class="flex justify-between text-sm text-stone-600">
          <span>Subtotal ({{ cart.items_count }} item(ns))</span>
          <span class="font-mono font-semibold text-stone-900">{{ formatCents(cart.subtotal_cents) }}</span>
        </div>
        <router-link
          to="/checkout"
          class="block text-center rounded-lg bg-stone-900 hover:bg-stone-800 text-white font-semibold py-3 text-sm transition-colors"
        >
          Ir para o Checkout →
        </router-link>
      </aside>
    </div>
  </div>
</template>
