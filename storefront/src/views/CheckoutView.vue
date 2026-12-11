<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  api,
  cart,
  cartTotalCents,
  customer,
  ensureCart,
  formatCents,
  installmentLabel,
  quoteInstallments,
  type InstallmentOption,
  listAddresses,
  lookupZip,
  quoteShipping,
  saveAddress,
  resolveMediaUrl,
  statusMeta,
  type CustomerAddress,
  type OrderDetail,
  type PaymentMethod,
  type CardInput,
  type ShippingRate,
} from '../lib/api'
import CardForm from '../components/CardForm.vue'
import { notify } from '../lib/ui'

const router = useRouter()
const paymentMethods = ref<PaymentMethod[]>([])
const selectedPayment = ref('pix-mock')
const selectedMethod = ref('')
const payerName = ref('')
const payerDocument = ref('')
const card = ref<CardInput | null>(null)
const METHOD_LABELS: Record<string, string> = { pix: 'Pix', boleto: 'Boleto', credit_card: 'Cartão de crédito' }
const currentPayment = computed(() => paymentMethods.value.find((m) => m.slug === selectedPayment.value))
const showCardForm = computed(() => !!currentPayment.value?.card_form && selectedMethod.value === 'credit_card')
watch(
  currentPayment,
  (plugin) => {
    // A plugin with several ways to pay starts on its first one.
    selectedMethod.value = plugin?.methods?.[0] ?? ''
  },
  { immediate: true },
)
/** CPF and CNPJ with the mask as the customer types; the server checks the digits. */
function maskDocument(raw: string): string {
  const d = raw.replace(/\D/g, '').slice(0, 14)
  if (d.length <= 11) {
    return d.replace(/(\d{3})(\d)/, '$1.$2').replace(/(\d{3})(\d)/, '$1.$2').replace(/(\d{3})(\d{1,2})$/, '$1-$2')
  }
  return d
    .replace(/(\d{2})(\d)/, '$1.$2')
    .replace(/(\d{3})(\d)/, '$1.$2')
    .replace(/(\d{3})(\d)/, '$1/$2')
    .replace(/(\d{4})(\d{1,2})$/, '$1-$2')
}
const shippingRates = ref<(ShippingRate & { plugin_slug: string })[]>([])
const selectedShippingCode = ref<string>('')
const createdOrder = ref<OrderDetail | null>(null)
const submitting = ref(false)
// A cart of only digital products needs no address and no shipping.
const allDigital = computed(
  () => !!cart.value && cart.value.items.length > 0 && cart.value.items.every((i) => i.is_digital),
)
const simulating = ref(false)
const lookingUpZip = ref(false)
const zipFound = ref(false)
const error = ref('')
const shippingNotice = ref('')
const copied = ref(false)

const address = reactive({
  email: customer.value?.email || '',
  recipient_name: customer.value?.name || '',
  phone: '',
  street: '',
  number: '',
  complement: '',
  neighborhood: '',
  city: '',
  state: '',
  zip: '',
})

const savedAddresses = ref<CustomerAddress[]>([])
const selectedAddressId = ref('')
const rememberAddress = ref(true)

function useAddress(saved: CustomerAddress | null) {
  selectedAddressId.value = saved?.id ?? ''
  Object.assign(address, {
    recipient_name: saved?.recipient_name ?? customer.value?.name ?? '',
    phone: saved?.phone ?? '',
    zip: saved?.zip ?? '',
    street: saved?.street ?? '',
    number: saved?.number ?? '',
    complement: saved?.complement ?? '',
    neighborhood: saved?.neighborhood ?? '',
    city: saved?.city ?? '',
    state: saved?.state ?? '',
  })
}

const selectedShippingRate = computed(() =>
  shippingRates.value.find((r) => r.service_code === selectedShippingCode.value) ?? null,
)

const selectedShippingCents = computed(() => selectedShippingRate.value?.price_cents ?? 0)

const baseTotal = computed(() => cartTotalCents(cart.value) + selectedShippingCents.value)

// Card installments: the server lists the options; only the chosen number is sent back.
const installmentOptions = ref<InstallmentOption[]>([])
const selectedInstallments = ref(1)
const chosenInstallment = computed(
  () => installmentOptions.value.find((o) => o.installments === selectedInstallments.value) ?? null,
)
const grandTotal = computed(() => chosenInstallment.value?.total_cents ?? baseTotal.value)
watch(
  [() => selectedMethod.value, baseTotal],
  async ([method, total]) => {
    if (method !== 'credit_card' || total <= 0) {
      installmentOptions.value = []
      selectedInstallments.value = 1
      return
    }
    try {
      installmentOptions.value = await quoteInstallments(total)
    } catch {
      installmentOptions.value = []
    }
    if (!installmentOptions.value.some((o) => o.installments === selectedInstallments.value)) {
      selectedInstallments.value = 1
    }
  },
  { immediate: true },
)

watch(
  () => address.zip.replace(/\D/g, ''),
  async (zip) => {
    zipFound.value = false
    if (zip.length !== 8) {
      shippingRates.value = []
      selectedShippingCode.value = ''
      return
    }
    // Endereço salvo já vem completo: a consulta de CEP não deve sobrescrevê-lo.
    lookingUpZip.value = !selectedAddressId.value
    try {
      const found = selectedAddressId.value ? null : await lookupZip(zip)
      if (found && address.zip.replace(/\D/g, '') === zip) {
        address.street = found.street || address.street
        address.neighborhood = found.neighborhood || address.neighborhood
        address.city = found.city
        address.state = found.state
        zipFound.value = true
      }
    } catch {
      // CEP não encontrado ou plugin indisponível
    } finally {
      lookingUpZip.value = false
    }

    shippingNotice.value = ''
    if (cart.value && cart.value.items.length > 0) {
      try {
        const quotes = await quoteShipping(
          zip,
          cart.value.items.filter((i) => !i.is_digital).map((i) => ({
            sku: i.sku,
            quantity: i.quantity,
            weight_grams: i.weight_grams,
          })),
        )
        const allRates = quotes.flatMap((q) =>
          q.rates.map((r) => ({ ...r, plugin_slug: q.plugin_slug })),
        )
        shippingRates.value = allRates
        if (allRates.length === 0) {
          shippingNotice.value = quotes.find((q) => q.message)?.message ?? ''
        }
        selectedShippingCode.value = allRates[0]?.service_code ?? ''
      } catch {
        shippingRates.value = []
        selectedShippingCode.value = ''
      }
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

watch(
  () => customer.value?.id,
  async (id) => {
    savedAddresses.value = []
    selectedAddressId.value = ''
    if (!id) return
    address.email ||= customer.value?.email ?? ''
    address.recipient_name ||= customer.value?.name ?? ''
    try {
      // O frete é cotado a partir dos itens: o carrinho precisa estar carregado.
      await ensureCart()
      savedAddresses.value = await listAddresses()
    } catch {
      return // o formulário manual continua disponível
    }
    const preferred = savedAddresses.value.find((a) => a.is_default)
    if (preferred && !address.zip) useAddress(preferred)
  },
  { immediate: true },
)

async function rememberNewAddress() {
  if (allDigital.value || !customer.value || selectedAddressId.value || !rememberAddress.value) return
  const { email: _email, ...fields } = address
  try {
    await saveAddress({ ...fields, label: null, is_default: false })
  } catch {
    notify('Pedido criado, mas o endereço não foi salvo na conta')
  }
}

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
        payment_method: selectedMethod.value || undefined,
        customer_name: currentPayment.value?.requires_document ? payerName.value || address.recipient_name : undefined,
        customer_document: currentPayment.value?.requires_document ? payerDocument.value : undefined,
        card: showCardForm.value ? card.value : undefined,
        installments: selectedMethod.value === 'credit_card' && selectedInstallments.value > 1 ? selectedInstallments.value : undefined,
        customer_email: address.email || null,
        shipping_service_code: selectedShippingCode.value || undefined,
        shipping_plugin_slug: selectedShippingRate.value?.plugin_slug || undefined,
        shipping_address: allDigital
          ? { recipient_name: address.recipient_name }
          : {
          recipient_name: address.recipient_name,
          phone: address.phone,
          street: address.street,
          number: address.number,
          complement: address.complement,
          neighborhood: address.neighborhood,
          city: address.city,
          state: address.state,
          zip: address.zip,
        },
      }),
    })
    createdOrder.value = order
    card.value = null
    await rememberNewAddress()
    await ensureCart()
    const refused = !order.payment_external_id && typeof order.payment_payload?.notice === 'string'
    if (refused && !(order.customer_id && customer.value)) {
      // Quem não tem conta não volta ao pedido: o motivo aparece aqui.
      error.value = `${order.payment_payload.notice}`
      return
    }
    notify(refused ? `Pedido ${order.order_number} criado, mas o pagamento não passou` : `Pedido ${order.order_number} criado com sucesso`, refused ? 'error' : 'success')
    // Quem tem conta acompanha e paga na página do pedido.
    if (order.customer_id && customer.value) router.push(`/orders/${order.id}`)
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
    notify('Pagamento Pix confirmado!', 'success')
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
  notify('Código Pix copiado', 'success')
  setTimeout(() => {
    copied.value = false
  }, 1800)
}
</script>

<template>
  <div class="space-y-8">
    <div class="flex flex-wrap items-end justify-between gap-4 pb-5 border-b border-stone-200">
      <div>
        <p class="text-xs font-mono uppercase tracking-widest text-stone-400">Finalização</p>
        <h1 class="text-3xl font-bold tracking-tight text-stone-900 mt-1">Checkout</h1>
      </div>
      <router-link v-if="!createdOrder" to="/cart" class="text-xs font-mono uppercase text-stone-500 hover:text-stone-900">
        ← Voltar ao carrinho
      </router-link>
    </div>

    <div v-if="error" class="rounded-2xl bg-red-50 border border-red-200 text-red-700 px-4 py-3 text-sm">
      {{ error }}
    </div>

    <!-- Pedido criado: tela de confirmação + Pix -->
    <section
      v-if="createdOrder"
      class="max-w-2xl mx-auto bg-white rounded-3xl border border-stone-200 p-6 sm:p-8 space-y-6"
    >
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <p class="text-xs font-mono uppercase tracking-wider text-stone-400">Pedido registrado</p>
          <h2 class="text-2xl font-mono font-bold text-stone-900 mt-1">
            {{ createdOrder.order_number }}
          </h2>
        </div>
        <span
          class="px-3 py-1 rounded-full text-xs font-mono font-semibold border"
          :class="statusMeta(createdOrder.status).tone"
        >
          {{ statusMeta(createdOrder.status).label }}
        </span>
      </div>

      <div class="space-y-2 pt-4 border-t border-stone-100 text-sm">
        <div class="flex justify-between text-stone-600">
          <span>Subtotal</span>
          <span class="font-mono tabular-nums">{{ formatCents(createdOrder.subtotal_cents) }}</span>
        </div>
        <div v-if="createdOrder.discount_cents > 0" class="flex justify-between text-emerald-700">
          <span>Desconto</span>
          <span class="font-mono tabular-nums">−{{ formatCents(createdOrder.discount_cents) }}</span>
        </div>
        <div v-if="createdOrder.shipping_cents > 0" class="flex justify-between text-stone-600">
          <span>Frete</span>
          <span class="font-mono tabular-nums">{{ formatCents(createdOrder.shipping_cents) }}</span>
        </div>
        <div v-if="(createdOrder.installment_fee_cents ?? 0) > 0" class="flex justify-between text-stone-600">
          <span>Juros do parcelamento ({{ createdOrder.installments }}x)</span>
          <span class="font-mono tabular-nums">{{ formatCents(createdOrder.installment_fee_cents ?? 0) }}</span>
        </div>
        <div class="flex justify-between items-baseline pt-2 border-t border-stone-100">
          <span class="font-semibold text-stone-900">Total do pedido</span>
          <span class="font-mono font-bold text-stone-900 text-xl tabular-nums">
            {{ formatCents(createdOrder.total_cents) }}
          </span>
        </div>
      </div>

      <div
        v-if="pixCopyPaste && createdOrder.status === 'pending_payment'"
        class="space-y-3 pt-4 border-t border-stone-100"
      >
        <div class="flex items-center justify-between">
          <span class="text-xs font-mono uppercase tracking-wider text-stone-500">Pix Copia e Cola</span>
          <button
            type="button"
            class="text-xs font-semibold text-red-700 hover:underline cursor-pointer"
            @click="copyPix"
          >
            {{ copied ? 'Copiado!' : 'Copiar código' }}
          </button>
        </div>
        <pre class="bg-stone-100 border border-stone-200 rounded-xl p-3.5 text-xs font-mono whitespace-pre-wrap break-all">{{ pixCopyPaste }}</pre>

        <button
          v-if="createdOrder.payment_plugin_id === 'pix-mock'"
          type="button"
          :disabled="simulating"
          class="w-full rounded-xl bg-emerald-700 hover:bg-emerald-800 text-white font-semibold py-3 text-sm cursor-pointer transition-colors"
          @click="simulatePixPaid"
        >
          {{ simulating ? 'Confirmando...' : 'Simular Pagamento Pix Confirmado (Webhook Mock)' }}
        </button>
      </div>

      <div
        v-else-if="createdOrder.status === 'paid'"
        class="rounded-2xl bg-emerald-50 border border-emerald-200 text-emerald-800 p-4 text-sm"
      >
        Pagamento confirmado! O estoque foi baixado e o pedido já aparece como <strong>Pago</strong> no Painel Admin.
      </div>

      <div class="flex flex-wrap gap-3 pt-2">
        <router-link
          to="/"
          class="rounded-xl border border-stone-300 hover:border-stone-900 px-5 py-2.5 text-sm font-medium transition-colors"
        >
          Continuar comprando
        </router-link>
        <router-link
          to="/account"
          class="rounded-xl bg-stone-900 hover:bg-stone-800 text-white px-5 py-2.5 text-sm font-semibold transition-colors"
        >
          Ver meus pedidos
        </router-link>
      </div>
    </section>

    <!-- Formulário de Checkout em 2 colunas -->
    <div v-else class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
      <form
        class="lg:col-span-7 bg-white rounded-3xl border border-stone-200 p-6 sm:p-8 space-y-6"
        @submit.prevent="submitCheckout"
      >
        <div class="space-y-4">
          <h2 class="text-sm font-mono uppercase tracking-wider text-stone-400">
            {{ allDigital ? '1. Contato' : '1. Contato e entrega' }}
          </h2>

          <div v-if="savedAddresses.length > 0 && !allDigital" class="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <label
              v-for="a in savedAddresses"
              :key="a.id"
              class="flex gap-3 rounded-xl border p-3.5 cursor-pointer transition-colors"
              :class="selectedAddressId === a.id ? 'border-stone-900 bg-stone-50' : 'border-stone-200'"
            >
              <input type="radio" name="saved-address" :checked="selectedAddressId === a.id" @change="useAddress(a)" />
              <span class="text-xs text-stone-600">
                <span class="block text-sm font-semibold text-stone-900">{{ a.label || a.recipient_name }}</span>
                {{ [a.street, a.number].filter(Boolean).join(', ') }}<br />
                {{ a.city }} · {{ a.state }} · {{ a.zip }}
              </span>
            </label>
            <label
              class="flex items-center gap-3 rounded-xl border p-3.5 cursor-pointer text-sm font-semibold text-stone-900"
              :class="selectedAddressId === '' ? 'border-stone-900 bg-stone-50' : 'border-stone-200'"
            >
              <input type="radio" name="saved-address" :checked="selectedAddressId === ''" @change="useAddress(null)" />
              Outro endereço
            </label>
          </div>

          <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div class="sm:col-span-2">
              <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5">E-mail para recibo</label>
              <input
                v-model="address.email"
                type="email"
                required
                placeholder="voce@exemplo.com"
                class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900"
              />
            </div>

            <template v-if="!allDigital">
            <div class="sm:col-span-2">
              <div class="flex items-center justify-between mb-1.5">
                <label class="block text-xs font-mono uppercase text-stone-500">CEP</label>
                <span v-if="lookingUpZip" class="text-[11px] font-mono text-stone-400">Buscando...</span>
                <span v-else-if="zipFound" class="text-[11px] font-mono text-emerald-700">Endereço preenchido</span>
              </div>
              <input
                v-model="address.zip"
                required
                @input="selectedAddressId = ''"
                placeholder="01310-100"
                class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-stone-900"
              />
            </div>

            <div class="sm:col-span-2">
              <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Rua / Avenida</label>
              <input
                v-model="address.street"
                required
                placeholder="Av. Paulista"
                class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900"
              />
            </div>

            <div>
              <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Número</label>
              <input
                v-model="address.number"
                required
                placeholder="1000"
                class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900"
              />
            </div>

            <div>
              <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Complemento</label>
              <input v-model="address.complement" maxlength="120" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
            </div>

            <div class="sm:col-span-2">
              <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Bairro</label>
              <input
                v-model="address.neighborhood"
                placeholder="Bela Vista"
                class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900"
              />
            </div>

            <div>
              <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Cidade</label>
              <input
                v-model="address.city"
                required
                placeholder="São Paulo"
                class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900"
              />
            </div>

            <div>
              <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Estado</label>
              <input
                v-model="address.state"
                required
                placeholder="SP"
                class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900"
              />
            </div>

            </template>

            <div>
              <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Destinatário</label>
              <input v-model="address.recipient_name" required maxlength="150" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
            </div>

            <div>
              <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Telefone</label>
              <input v-model="address.phone" type="tel" maxlength="32" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
            </div>
          </div>

          <label v-if="customer && !selectedAddressId && !allDigital" class="flex items-center gap-2 text-sm text-stone-700">
            <input v-model="rememberAddress" type="checkbox" />
            Salvar este endereço na minha conta
          </label>
        </div>

        <!-- Opções de Frete (quando plugin de frete responder) -->
        <div v-if="shippingRates.length > 0" class="space-y-3 pt-5 border-t border-stone-100">
          <h2 class="text-sm font-mono uppercase tracking-wider text-stone-400">
            2. Opções de entrega
          </h2>
          <div class="space-y-2">
            <label
              v-for="r in shippingRates"
              :key="r.service_code"
              class="flex items-center justify-between gap-3 rounded-xl border p-3.5 cursor-pointer transition-colors"
              :class="selectedShippingCode === r.service_code ? 'border-stone-900 bg-stone-50' : 'border-stone-200'"
            >
              <div class="flex items-center gap-3">
                <input v-model="selectedShippingCode" type="radio" :value="r.service_code" />
                <div>
                  <div class="text-sm font-semibold text-stone-900">{{ r.service_name }}</div>
                  <div class="text-xs text-stone-500">{{ r.estimated_days }} dia(s) úteis</div>
                </div>
              </div>
              <span class="font-mono text-sm font-semibold text-stone-900 tabular-nums">
                {{ r.price_cents === 0 ? 'Grátis' : formatCents(r.price_cents) }}
              </span>
            </label>
          </div>
        </div>

        <p v-if="shippingNotice" class="text-sm text-amber-700 pt-5 border-t border-stone-100">
          {{ shippingNotice }}
        </p>

        <!-- Forma de Pagamento -->
        <div class="space-y-3 pt-5 border-t border-stone-100">
          <h2 class="text-sm font-mono uppercase tracking-wider text-stone-400">
            {{ shippingRates.length > 0 ? '3.' : '2.' }} Forma de pagamento
          </h2>
          <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <label
              v-for="m in paymentMethods"
              :key="m.slug"
              class="flex items-center gap-3 rounded-xl border p-3.5 cursor-pointer transition-colors"
              :class="selectedPayment === m.slug ? 'border-stone-900 bg-stone-50' : 'border-stone-200 hover:border-stone-400'"
            >
              <input v-model="selectedPayment" type="radio" :value="m.slug" />
              <div>
                <div class="text-sm font-semibold text-stone-900">{{ m.name }}</div>
                <div class="text-xs font-mono text-stone-400">{{ m.slug }}</div>
              </div>
            </label>
          </div>

          <div v-if="currentPayment?.methods?.length" class="flex flex-wrap gap-2" role="radiogroup" aria-label="Como pagar">
            <label
              v-for="method in currentPayment.methods"
              :key="method"
              class="cursor-pointer rounded-full border px-4 py-2 text-sm font-semibold transition-colors"
              :class="selectedMethod === method ? 'border-stone-900 bg-stone-900 text-white' : 'border-stone-300 text-stone-700 hover:border-stone-500'"
            >
              <input v-model="selectedMethod" type="radio" :value="method" class="sr-only" />
              {{ METHOD_LABELS[method] ?? method }}
            </label>
          </div>

          <CardForm v-if="showCardForm" v-model="card" :has-delivery="!allDigital" />

          <div v-if="selectedMethod === 'credit_card' && installmentOptions.length > 1">
            <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5" for="installments">Parcelas</label>
            <select id="installments" v-model.number="selectedInstallments" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900">
              <option v-for="o in installmentOptions" :key="o.installments" :value="o.installments">{{ installmentLabel(o) }}</option>
            </select>
          </div>

          <div v-if="currentPayment?.requires_document" class="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div>
              <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5" for="payer-name">Nome de quem paga</label>
              <input id="payer-name" v-model="payerName" :placeholder="address.recipient_name" maxlength="150" autocomplete="name" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
            </div>
            <div>
              <label class="block text-xs font-mono uppercase text-stone-500 mb-1.5" for="payer-document">CPF ou CNPJ</label>
              <input id="payer-document" :value="payerDocument" required inputmode="numeric" autocomplete="off" placeholder="000.000.000-00" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-stone-900" @input="payerDocument = maskDocument(($event.target as HTMLInputElement).value)" />
            </div>
          </div>
        </div>

        <button
          type="submit"
          :disabled="submitting || !cart || cart.items.length === 0 || (showCardForm && !card)"
          class="w-full rounded-xl bg-stone-900 hover:bg-stone-800 disabled:opacity-40 text-white font-semibold py-3.5 text-sm cursor-pointer transition-colors"
        >
          {{ submitting ? 'Reservando estoque e gerando pedido...' : `Finalizar Pedido · ${formatCents(grandTotal)}` }}
        </button>
      </form>

      <!-- Order Summary Sidebar -->
      <aside class="lg:col-span-5 lg:sticky lg:top-28 bg-white rounded-3xl border border-stone-200 p-6 space-y-5">
        <div class="flex items-center justify-between">
          <h2 class="font-semibold text-stone-900">Resumo</h2>
          <span class="text-xs font-mono text-stone-500">{{ cart?.items_count ?? 0 }} item(ns)</span>
        </div>

        <div v-if="!cart || cart.items.length === 0" class="text-sm text-stone-500 py-4">
          Seu carrinho está vazio.
        </div>

        <template v-else>
          <div class="divide-y divide-stone-100 max-h-72 overflow-y-auto pr-1">
            <div v-for="item in cart.items" :key="item.id" class="py-3 first:pt-0 flex items-center justify-between gap-3 text-sm">
              <div class="flex items-center gap-3 min-w-0">
                <div class="w-11 h-11 rounded-lg bg-stone-100 border border-stone-200/80 overflow-hidden shrink-0 flex items-center justify-center">
                  <img
                    v-if="item.image_url"
                    :src="resolveMediaUrl(item.image_url)"
                    :alt="item.product_title"
                    class="w-full h-full object-cover"
                  />
                  <svg
                    v-else
                    class="w-4 h-4 text-stone-300"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.5"
                  >
                    <rect x="3" y="3" width="18" height="18" rx="2" />
                    <circle cx="8.5" cy="8.5" r="1.5" />
                    <path d="m21 15-5-5L5 21" />
                  </svg>
                </div>
                <div class="min-w-0">
                  <div class="font-medium text-stone-900 truncate">{{ item.product_title }}</div>
                  <div class="text-xs text-stone-500">
                    {{ item.variant_title }} × {{ item.quantity }}
                  </div>
                </div>
              </div>
              <span class="font-mono font-medium text-stone-900 shrink-0 tabular-nums">
                {{ formatCents(item.line_total_cents) }}
              </span>
            </div>
          </div>

          <div class="space-y-2 text-sm pt-4 border-t border-stone-100">
            <div class="flex justify-between text-stone-600">
              <span>Subtotal</span>
              <span class="font-mono tabular-nums">{{ formatCents(cart.subtotal_cents) }}</span>
            </div>
            <div
              v-if="cart.discount_cents && cart.discount_cents > 0"
              class="flex justify-between text-emerald-700"
            >
              <span>Desconto ({{ cart.discount_code }})</span>
              <span class="font-mono tabular-nums">−{{ formatCents(cart.discount_cents) }}</span>
            </div>
            <div class="flex justify-between text-stone-600">
              <span>Frete</span>
              <span class="font-mono tabular-nums">
                {{ selectedShippingCents > 0 ? formatCents(selectedShippingCents) : 'A calcular / Grátis' }}
              </span>
            </div>
            <div class="flex justify-between items-baseline pt-3 border-t border-stone-100">
              <span class="font-semibold text-stone-900">Total</span>
              <span class="font-mono text-xl font-bold text-stone-900 tabular-nums">
                {{ formatCents(grandTotal) }}
              </span>
            </div>
          </div>
        </template>
      </aside>
    </div>
  </div>
</template>
