<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue'
import {
  api,
  cart,
  customer,
  ensureCart,
  formatCents,
  type AddressLookup,
  type OrderDetail,
  type PaymentMethod,
} from '../lib/api'

const paymentMethods = ref<PaymentMethod[]>([])
const selectedPayment = ref('pix-mock')
const createdOrder = ref<OrderDetail | null>(null)
const submitting = ref(false)
const simulating = ref(false)
const error = ref('')
const copied = ref(false)

const address = reactive({
  email: customer.value?.email || '',
  street: '',
  number: '',
  neighborhood: '',
  city: '',
  state: '',
  zip: '',
})

// Preenche o endereço quando há um plugin `address` ativo; sem ele, o preenchimento segue manual.
watch(
  () => address.zip.replace(/\D/g, ''),
  async (zip) => {
    if (zip.length !== 8) return
    try {
      const found = await api<AddressLookup>(`/api/v1/storefront/address/${zip}`)
      if (address.zip.replace(/\D/g, '') !== zip) return
      address.street = found.street || address.street
      address.neighborhood = found.neighborhood || address.neighborhood
      address.city = found.city
      address.state = found.state
    } catch {
      // CEP não encontrado ou plugin indisponível
    }
  },
)

const pixCopyPaste = computed(() => {
  const val = createdOrder.value?.payment_payload?.copy_paste
  return typeof val === 'string' ? val : null
})

onMounted(async () => {
  try {
    await ensureCart()
    paymentMethods.value = await api<PaymentMethod[]>('/api/v1/storefront/payment-methods')
    if (paymentMethods.value.length > 0) {
      selectedPayment.value = paymentMethods.value[0].slug
    }
    if (customer.value?.email && !address.email) {
      address.email = customer.value.email
    }
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao inicializar checkout'
  }
})

async function submitCheckout() {
  if (!cart.value) return
  submitting.value = true
  error.value = ''
  try {
    const order = await api<OrderDetail>('/api/v1/storefront/checkout', {
      method: 'POST',
      body: JSON.stringify({
        cart_id: cart.value.id,
        payment_plugin_id: selectedPayment.value,
        customer_email: address.email || null,
        shipping_cents: 0,
        shipping_address: {
          street: address.street,
          number: address.number,
          neighborhood: address.neighborhood,
          city: address.city,
          state: address.state,
          zip: address.zip,
        },
      }),
    })
    createdOrder.value = order
    await ensureCart()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao finalizar pedido'
  } finally {
    submitting.value = false
  }
}

async function simulatePixPaid() {
  if (!createdOrder.value?.payment_external_id) return
  simulating.value = true
  error.value = ''
  try {
    await api('/api/v1/webhooks/plugins/pix-mock', {
      method: 'POST',
      body: JSON.stringify({
        external_id: createdOrder.value.payment_external_id,
        event: 'payment.paid',
      }),
    })
    createdOrder.value = { ...createdOrder.value, status: 'paid' }
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao simular pagamento'
  } finally {
    simulating.value = false
  }
}

async function copyPix() {
  if (!pixCopyPaste.value) return
  await navigator.clipboard.writeText(pixCopyPaste.value)
  copied.value = true
  setTimeout(() => {
    copied.value = false
  }, 1800)
}
</script>

<template>
  <div class="max-w-3xl mx-auto space-y-8">
    <h1 class="text-3xl font-bold tracking-tight text-stone-900">Checkout</h1>

    <div v-if="error" class="rounded-xl bg-red-50 border border-red-200 text-red-700 px-4 py-3 text-sm">
      {{ error }}
    </div>

    <!-- Pedido criado: tela de confirmação + Pix -->
    <section
      v-if="createdOrder"
      class="bg-white rounded-2xl border border-stone-200 p-6 sm:p-8 space-y-6"
    >
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <p class="text-xs font-mono uppercase text-stone-400">Pedido registrado</p>
          <h2 class="text-2xl font-mono font-bold text-stone-900 mt-1">
            {{ createdOrder.order_number }}
          </h2>
        </div>
        <span
          class="px-3 py-1 rounded-full text-xs font-mono font-semibold"
          :class="
            createdOrder.status === 'paid'
              ? 'bg-emerald-100 text-emerald-800'
              : 'bg-amber-100 text-amber-800'
          "
        >
          {{ createdOrder.status }}
        </span>
      </div>

      <div class="text-sm text-stone-600 flex justify-between pt-4 border-t border-stone-100">
        <span>Total do pedido</span>
        <span class="font-mono font-bold text-stone-900 text-lg">
          {{ formatCents(createdOrder.total_cents) }}
        </span>
      </div>

      <div v-if="pixCopyPaste && createdOrder.status === 'pending_payment'" class="space-y-3 pt-4 border-t border-stone-100">
        <div class="flex items-center justify-between">
          <span class="text-xs font-mono uppercase text-stone-500">Pix Copia e Cola</span>
          <button type="button" class="text-xs font-semibold underline cursor-pointer" @click="copyPix">
            {{ copied ? 'Copiado!' : 'Copiar código' }}
          </button>
        </div>
        <pre class="bg-stone-100 border border-stone-200 rounded-lg p-3 text-xs font-mono whitespace-pre-wrap break-all">{{ pixCopyPaste }}</pre>

        <button
          v-if="createdOrder.payment_plugin_id === 'pix-mock'"
          type="button"
          :disabled="simulating"
          class="w-full rounded-lg bg-emerald-700 hover:bg-emerald-800 text-white font-semibold py-2.5 text-sm cursor-pointer"
          @click="simulatePixPaid"
        >
          {{ simulating ? 'Confirmando...' : 'Simular Pagamento Pix Confirmado (Webhook Mock)' }}
        </button>
      </div>

      <div v-else-if="createdOrder.status === 'paid'" class="rounded-xl bg-emerald-50 border border-emerald-200 text-emerald-800 p-4 text-sm">
        Pagamento confirmado! O estoque foi baixado e o pedido já aparece como <strong>Pago</strong> no Painel Admin.
      </div>

      <div class="flex gap-3 pt-2">
        <router-link to="/" class="rounded-lg border border-stone-300 px-4 py-2 text-sm font-medium">
          Continuar comprando
        </router-link>
        <router-link to="/account" class="rounded-lg bg-stone-900 text-white px-4 py-2 text-sm font-medium">
          Ver meus pedidos
        </router-link>
      </div>
    </section>

    <!-- Formulário de Checkout -->
    <form v-else class="bg-white rounded-2xl border border-stone-200 p-6 sm:p-8 space-y-6" @submit.prevent="submitCheckout">
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
        <div class="sm:col-span-2">
          <label class="block text-xs font-mono uppercase text-stone-500 mb-1">E-mail para recibo</label>
          <input v-model="address.email" type="email" required placeholder="voce@exemplo.com" class="w-full rounded-lg border border-stone-300 px-3 py-2 text-sm" />
        </div>
        <div class="sm:col-span-2">
          <label class="block text-xs font-mono uppercase text-stone-500 mb-1">Rua / Avenida</label>
          <input v-model="address.street" required placeholder="Av. Paulista" class="w-full rounded-lg border border-stone-300 px-3 py-2 text-sm" />
        </div>
        <div>
          <label class="block text-xs font-mono uppercase text-stone-500 mb-1">Número</label>
          <input v-model="address.number" required placeholder="1000" class="w-full rounded-lg border border-stone-300 px-3 py-2 text-sm" />
        </div>
        <div>
          <label class="block text-xs font-mono uppercase text-stone-500 mb-1">CEP</label>
          <input v-model="address.zip" required placeholder="01310-100" class="w-full rounded-lg border border-stone-300 px-3 py-2 text-sm" />
        </div>
        <div class="sm:col-span-2">
          <label class="block text-xs font-mono uppercase text-stone-500 mb-1">Bairro</label>
          <input v-model="address.neighborhood" placeholder="Bela Vista" class="w-full rounded-lg border border-stone-300 px-3 py-2 text-sm" />
        </div>
        <div>
          <label class="block text-xs font-mono uppercase text-stone-500 mb-1">Cidade</label>
          <input v-model="address.city" required placeholder="São Paulo" class="w-full rounded-lg border border-stone-300 px-3 py-2 text-sm" />
        </div>
        <div>
          <label class="block text-xs font-mono uppercase text-stone-500 mb-1">Estado</label>
          <input v-model="address.state" required placeholder="SP" class="w-full rounded-lg border border-stone-300 px-3 py-2 text-sm" />
        </div>
      </div>

      <div class="space-y-2 pt-4 border-t border-stone-100">
        <label class="block text-xs font-mono uppercase text-stone-500">Forma de Pagamento</label>
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <label
            v-for="m in paymentMethods"
            :key="m.slug"
            class="flex items-center gap-3 rounded-xl border p-3.5 cursor-pointer"
            :class="selectedPayment === m.slug ? 'border-stone-900 bg-stone-50' : 'border-stone-200'"
          >
            <input v-model="selectedPayment" type="radio" :value="m.slug" />
            <div>
              <div class="text-sm font-semibold text-stone-900">{{ m.name }}</div>
              <div class="text-xs font-mono text-stone-400">{{ m.slug }}</div>
            </div>
          </label>
        </div>
      </div>

      <div v-if="cart" class="flex items-center justify-between pt-4 border-t border-stone-100">
        <span class="text-sm text-stone-600">Total ({{ cart.items_count }} item(ns))</span>
        <span class="text-xl font-mono font-bold text-stone-900">{{ formatCents(cart.subtotal_cents) }}</span>
      </div>

      <button
        type="submit"
        :disabled="submitting || !cart || cart.items.length === 0"
        class="w-full rounded-lg bg-stone-900 hover:bg-stone-800 disabled:opacity-40 text-white font-semibold py-3 text-sm cursor-pointer"
      >
        {{ submitting ? 'Reservando estoque e gerando pedido...' : 'Finalizar Pedido' }}
      </button>
    </form>
  </div>
</template>
