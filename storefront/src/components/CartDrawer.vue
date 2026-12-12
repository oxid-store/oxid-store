<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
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
import { cartDrawerOpen, closeCartDrawer, notify, notifyError } from '../lib/ui'

const router = useRouter()
const couponInput = ref('')
const couponBusy = ref(false)
const couponError = ref('')
const busyItemId = ref<string | null>(null)

const total = computed(() => cartTotalCents(cart.value))

watch(cartDrawerOpen, async (open) => {
  if (open && !cart.value) {
    await ensureCart().catch(() => {})
  }
})

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Escape' && cartDrawerOpen.value) {
    closeCartDrawer()
  }
}

onMounted(() => window.addEventListener('keydown', onKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))

async function setQty(itemId: string, qty: number) {
  busyItemId.value = itemId
  try {
    await updateCartItemQty(itemId, qty)
  } catch (err) {
    notifyError(err, 'Não foi possível atualizar a quantidade')
  } finally {
    busyItemId.value = null
  }
}

async function removeItem(itemId: string) {
  busyItemId.value = itemId
  try {
    await removeCartItem(itemId)
    notify('Item removido do carrinho')
  } catch (err) {
    notifyError(err, 'Não foi possível remover o item')
  } finally {
    busyItemId.value = null
  }
}

async function handleApplyCoupon() {
  if (!couponInput.value.trim()) return
  couponBusy.value = true
  couponError.value = ''
  try {
    await applyCoupon(couponInput.value)
    notify(`Cupom ${couponInput.value.trim().toUpperCase()} aplicado`, 'success')
    couponInput.value = ''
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

function goTo(path: string) {
  closeCartDrawer()
  router.push(path)
}
</script>

<template>
  <Teleport to="body">
    <Transition name="fade">
      <div
        v-if="cartDrawerOpen"
        class="fixed inset-0 z-40 bg-stone-950/45 backdrop-blur-[2px]"
        @click="closeCartDrawer"
      />
    </Transition>

    <Transition name="drawer">
      <aside
        v-if="cartDrawerOpen"
        class="fixed inset-y-0 right-0 z-50 w-full max-w-md bg-white border-l border-stone-200 shadow-2xl flex flex-col"
        role="dialog"
        aria-modal="true"
        aria-label="Carrinho de compras"
      >
        <!-- Header -->
        <div class="px-6 py-5 border-b border-stone-200 flex items-center justify-between">
          <div class="flex items-center gap-2.5">
            <h2 class="text-base font-bold text-stone-900 tracking-tight">Seu Carrinho</h2>
            <span class="text-xs font-mono bg-stone-100 text-stone-600 px-2 py-0.5 rounded-full">
              {{ cart?.items_count ?? 0 }}
            </span>
          </div>
          <button
            type="button"
            class="w-8 h-8 rounded-lg flex items-center justify-center text-stone-500 hover:text-stone-900 hover:bg-stone-100 cursor-pointer transition-colors"
            aria-label="Fechar carrinho"
            @click="closeCartDrawer"
          >
            <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6 6 18M6 6l12 12" />
            </svg>
          </button>
        </div>

        <!-- Body -->
        <div class="flex-1 overflow-y-auto px-6 py-5">
          <div
            v-if="!cart || cart.items.length === 0"
            class="h-full flex flex-col items-center justify-center text-center py-12 space-y-4"
          >
            <div class="w-14 h-14 rounded-2xl bg-stone-100 flex items-center justify-center text-stone-400">
              <svg class="w-6 h-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6">
                <path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z" />
                <path d="M3 6h18" />
                <path d="M16 10a4 4 0 0 1-8 0" />
              </svg>
            </div>
            <div class="space-y-1">
              <p class="font-semibold text-stone-900">Seu carrinho está vazio</p>
              <p class="text-sm text-stone-500 max-w-xs">
                Explore o catálogo e adicione seus produtos favoritos.
              </p>
            </div>
            <button
              type="button"
              class="rounded-xl bg-stone-900 hover:bg-stone-800 text-white px-5 py-2.5 text-sm font-semibold cursor-pointer transition-colors"
              @click="goTo('/catalog')"
            >
              Explorar catálogo
            </button>
          </div>

          <div v-else class="divide-y divide-stone-100">
            <div
              v-for="item in cart.items"
              :key="item.id"
              class="py-4 first:pt-0 flex gap-3.5"
              :class="{ 'opacity-60 pointer-events-none': busyItemId === item.id }"
            >
              <!-- Product thumbnail -->
              <button
                type="button"
                class="w-16 h-16 rounded-xl bg-stone-100 border border-stone-200/80 overflow-hidden shrink-0 flex items-center justify-center cursor-pointer"
                :aria-label="`Ver ${item.product_title}`"
                @click="goTo(`/p/${item.product_slug}`)"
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
              </button>

              <div class="flex-1 min-w-0 space-y-2.5">
                <div class="flex items-start justify-between gap-2">
                  <div class="min-w-0">
                    <button
                      type="button"
                      class="text-left font-semibold text-sm text-stone-900 hover:text-red-700 transition-colors cursor-pointer line-clamp-1"
                      @click="goTo(`/p/${item.product_slug}`)"
                    >
                      {{ item.product_title }}
                    </button>
                    <div class="text-xs text-stone-500 mt-0.5 truncate">
                      {{ item.variant_title }} · <span class="font-mono">{{ item.sku }}</span>
                    </div>
                  </div>
                  <button
                    type="button"
                    class="text-xs text-stone-400 hover:text-red-700 cursor-pointer shrink-0 transition-colors"
                    @click="removeItem(item.id)"
                  >
                    Remover
                  </button>
                </div>

                <div class="flex items-center justify-between gap-3">
                  <div class="inline-flex items-center border border-stone-200 rounded-lg bg-stone-50 overflow-hidden">
                    <button
                      type="button"
                      class="w-7 h-7 flex items-center justify-center text-sm hover:bg-stone-200/70 cursor-pointer transition-colors"
                      @click="setQty(item.id, item.quantity - 1)"
                    >
                      −
                    </button>
                    <span class="px-3 text-xs font-mono font-medium">{{ item.quantity }}</span>
                    <button
                      type="button"
                      :disabled="item.quantity >= item.available_stock"
                      class="w-7 h-7 flex items-center justify-center text-sm hover:bg-stone-200/70 disabled:opacity-35 cursor-pointer transition-colors"
                      @click="setQty(item.id, item.quantity + 1)"
                    >
                      +
                    </button>
                  </div>

                  <div class="text-right">
                    <div class="font-mono text-sm font-semibold text-stone-900 tabular-nums">
                      {{ formatCents(item.line_total_cents) }}
                    </div>
                    <div v-if="item.quantity > 1" class="text-[11px] font-mono text-stone-400 tabular-nums">
                      {{ formatCents(item.unit_price_cents) }} / un.
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- Footer -->
        <div
          v-if="cart && cart.items.length > 0"
          class="border-t border-stone-200 bg-stone-50/70 px-6 py-5 space-y-4"
        >
          <!-- Coupon -->
          <div>
            <div
              v-if="cart.discount_code"
              class="flex items-center justify-between rounded-xl bg-emerald-50 border border-emerald-200 px-3.5 py-2 text-xs"
            >
              <div class="flex items-center gap-2 text-emerald-800">
                <span class="font-mono font-semibold">{{ cart.discount_code }}</span>
                <span>aplicado</span>
              </div>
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
                v-model="couponInput"
                type="text"
                placeholder="Cupom de desconto"
                class="flex-1 rounded-xl border border-stone-300 bg-white px-3 py-2 text-xs font-mono uppercase placeholder:normal-case placeholder:font-sans focus:outline-none focus:ring-2 focus:ring-stone-900"
              />
              <button
                type="submit"
                :disabled="couponBusy || !couponInput.trim()"
                class="rounded-xl border border-stone-300 bg-white hover:border-stone-900 disabled:opacity-40 px-3.5 py-2 text-xs font-semibold text-stone-900 cursor-pointer transition-colors"
              >
                Aplicar
              </button>
            </form>
            <p v-if="cart.discount_code && cart.discount_first_order_only" class="text-xs text-stone-600 mt-1.5">
              Cupom válido apenas na primeira compra. Conferimos ao finalizar o pedido.
            </p>
            <p v-if="couponError" class="text-xs text-red-700 mt-1.5">{{ couponError }}</p>
          </div>

          <!-- Totals -->
          <div class="space-y-1.5 text-sm">
            <div class="flex justify-between text-stone-600">
              <span>Subtotal</span>
              <span class="font-mono tabular-nums">{{ formatCents(cart.subtotal_cents) }}</span>
            </div>
            <div
              v-if="cart.discount_cents && cart.discount_cents > 0"
              class="flex justify-between text-emerald-700"
            >
              <span>Desconto</span>
              <span class="font-mono tabular-nums">−{{ formatCents(cart.discount_cents) }}</span>
            </div>
            <div class="flex justify-between items-baseline pt-2 border-t border-stone-200">
              <span class="font-semibold text-stone-900">Total estimado</span>
              <span class="font-mono text-lg font-bold text-stone-900 tabular-nums">
                {{ formatCents(total) }}
              </span>
            </div>
          </div>

          <!-- Actions -->
          <div class="space-y-2">
            <button
              type="button"
              class="w-full rounded-xl bg-stone-900 hover:bg-stone-800 text-white font-semibold py-3 text-sm cursor-pointer transition-colors"
              @click="goTo('/checkout')"
            >
              Finalizar Pedido →
            </button>
            <button
              type="button"
              class="w-full rounded-xl border border-stone-300 bg-white hover:bg-stone-100 text-stone-700 font-medium py-2.5 text-xs cursor-pointer transition-colors"
              @click="goTo('/cart')"
            >
              Ver carrinho completo
            </button>
          </div>
        </div>
      </aside>
    </Transition>
  </Teleport>
</template>
