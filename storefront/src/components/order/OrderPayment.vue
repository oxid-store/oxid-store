<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { api, formatCents, orderAction, simulatePixPayment, type CardInput, type OrderDetail, type PaymentMethod } from '../../lib/api'
import { askConfirm, notify } from '../../lib/ui'
import CardForm from '../CardForm.vue'

const props = defineProps<{ order: OrderDetail }>()
const emit = defineEmits<{ changed: [] }>()

const busy = ref(false)
const error = ref('')
const now = ref(Date.now())
const timer = setInterval(() => (now.value = Date.now()), 1000)
onBeforeUnmount(() => clearInterval(timer))

const secondsLeft = computed(() => {
  const at = props.order.reservation_expires_at
  return at ? Math.max(0, Math.floor((Date.parse(at) - now.value) / 1000)) : null
})
const expired = computed(() => secondsLeft.value === 0)
const countdown = computed(() => {
  const s = secondsLeft.value ?? 0
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
})

function text(key: string): string {
  const value = props.order.payment_payload?.[key]
  return typeof value === 'string' ? value : ''
}
const pixCode = computed(() => text('copy_paste'))
// The QR code image comes as base64 PNG; only that is accepted, so nothing else can be injected.
const qrImage = computed(() => {
  const data = text('qr_code_image')
  return /^[A-Za-z0-9+/=]+$/.test(data) && data.length > 100 ? `data:image/png;base64,${data}` : ''
})
const METHODS: Record<string, string> = { pix: 'Pix', boleto: 'Boleto', credit_card: 'Cartão de crédito' }
const methodLabel = computed(() => METHODS[text('method')] ?? '')
const notice = computed(() => text('notice'))

// A card paid in the store: shown when the gateway's plugin has its own card form on and the order
// still has no charge (the first card failed, or the page was left before paying).
const card = ref<CardInput | null>(null)
const cardFormOn = ref(false)
onMounted(async () => {
  if (props.order.payment_external_id || !props.order.payment_plugin_id) return
  try {
    const methods = await api<PaymentMethod[]>('/api/v1/storefront/payment-methods')
    cardFormOn.value = !!methods.find((m) => m.slug === props.order.payment_plugin_id)?.card_form
  } catch {
    cardFormOn.value = false
  }
})
const askForCard = computed(() => cardFormOn.value && !props.order.payment_external_id && text('method') === 'credit_card')
// An order without delivery (digital) has no address to give the gateway.
const hasAddress = computed(() => {
  const a = props.order.shipping_address ?? {}
  return typeof a.zip === 'string' && !!a.zip && typeof a.number === 'string' && !!a.number
})
async function payWithCard() {
  if (!card.value) return
  const sent = card.value
  await run(() => orderAction(props.order.id, 'pay', sent), 'Cobrança gerada')
  card.value = null
}
const digitableLine = computed(() => text('digitable_line'))
const boletoUrl = computed(() => (text('boleto_url').startsWith('https://') ? text('boleto_url') : ''))
// Gateways externos costumam devolver um link; só https é seguido.
const paymentUrl = computed(
  () => ['checkout_url', 'payment_url', 'url'].map(text).find((u) => u.startsWith('https://')) ?? '',
)

async function run(action: () => Promise<unknown>, success: string) {
  busy.value = true
  error.value = ''
  try {
    await action()
    notify(success, 'success')
    emit('changed')
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao processar o pedido'
    emit('changed')
  } finally {
    busy.value = false
  }
}

async function copy() {
  await navigator.clipboard.writeText(pixCode.value)
  notify('Código Pix copiado', 'success')
}

async function cancel() {
  const ok = await askConfirm({
    title: 'Cancelar este pedido?',
    message: 'O estoque reservado é liberado. Se você já pagou, não cancele: o pagamento será confirmado em instantes.',
    confirmLabel: 'Cancelar pedido',
    cancelLabel: 'Voltar',
    danger: true,
  })
  if (!ok) return
  run(() => orderAction(props.order.id, 'cancel'), 'Pedido cancelado')
}
</script>

<template>
  <section class="bg-white rounded-3xl border border-stone-200 overflow-hidden">
    <header class="flex flex-wrap items-end justify-between gap-3 bg-amber-50 border-b border-amber-200 px-6 py-5">
      <div>
        <p class="text-sm text-amber-900">Aguardando pagamento{{ methodLabel ? ` · ${methodLabel}` : '' }}</p>
        <p class="text-3xl font-semibold tracking-tight text-stone-900">{{ formatCents(order.total_cents) }}</p>
      </div>
      <p v-if="secondsLeft !== null && !expired" class="rounded-full bg-white border border-amber-300 px-3 py-1 text-sm text-amber-900">
        Reservado por <span class="font-mono tabular-nums font-semibold">{{ countdown }}</span>
      </p>
    </header>

    <div class="px-6 py-6 space-y-5">
      <p v-if="expired" class="text-sm text-stone-600">
        O prazo de pagamento terminou. O pedido será cancelado em instantes; não pague o código anterior.
      </p>

      <template v-else>
        <div v-if="pixCode" class="grid sm:grid-cols-[auto_1fr] gap-6 items-center">
          <img v-if="qrImage" :src="qrImage" alt="QR code do Pix" width="176" height="176" class="mx-auto rounded-2xl border border-stone-200" />
          <div class="space-y-3 min-w-0">
            <p class="text-sm text-stone-700">Abra o app do seu banco, escolha pagar com Pix e leia o código ao lado, ou copie o código abaixo.</p>
            <pre class="bg-stone-100 border border-stone-200 rounded-xl p-3 text-xs font-mono whitespace-pre-wrap break-all max-h-24 overflow-auto">{{ pixCode }}</pre>
            <div class="flex flex-wrap gap-3">
              <button type="button" class="rounded-xl bg-stone-900 hover:bg-stone-800 text-white px-5 py-2.5 text-sm font-semibold cursor-pointer" @click="copy">
                Copiar código Pix
              </button>
              <button
                v-if="order.payment_plugin_id === 'pix-mock' && order.payment_external_id"
                type="button"
                :disabled="busy"
                class="rounded-xl bg-emerald-700 hover:bg-emerald-800 disabled:opacity-40 text-white px-5 py-2.5 text-sm font-semibold cursor-pointer"
                @click="run(() => simulatePixPayment(order.payment_external_id!), 'Pagamento confirmado!')"
              >
                Simular pagamento (demo)
              </button>
            </div>
          </div>
        </div>

        <div v-else-if="boletoUrl || digitableLine" class="space-y-3">
          <p class="text-sm text-stone-700">Pague o boleto no app do banco com o número abaixo, ou abra o boleto para imprimir.</p>
          <pre v-if="digitableLine" class="bg-stone-100 border border-stone-200 rounded-xl p-3 text-xs font-mono whitespace-pre-wrap break-all">{{ digitableLine }}</pre>
          <a v-if="boletoUrl" :href="boletoUrl" target="_blank" rel="noopener noreferrer" class="inline-block rounded-xl bg-stone-900 hover:bg-stone-800 text-white px-5 py-2.5 text-sm font-semibold">
            Abrir o boleto
          </a>
        </div>

        <div v-else-if="paymentUrl" class="space-y-3">
          <p class="text-sm text-stone-700">
            {{ notice ? 'Não foi possível mostrar o código aqui, mas você pode pagar na página segura de pagamento.' : 'Você conclui o pagamento na página segura do provedor e volta para cá.' }}
          </p>
          <a :href="paymentUrl" target="_blank" rel="noopener noreferrer" class="inline-block rounded-xl bg-stone-900 hover:bg-stone-800 text-white px-5 py-2.5 text-sm font-semibold">
            Ir para o pagamento
          </a>
        </div>

        <form v-else-if="askForCard" class="space-y-4 max-w-md" @submit.prevent="payWithCard">
          <p v-if="notice" class="text-sm text-red-700 bg-red-50 border border-red-200 rounded-xl px-3.5 py-2.5">
            O pagamento não passou: {{ notice }} Confira os dados ou use outro cartão.
          </p>
          <CardForm v-model="card" :ask-address="!hasAddress" />
          <button type="submit" :disabled="busy || !card" class="rounded-xl bg-stone-900 disabled:opacity-40 text-white px-5 py-2.5 text-sm font-semibold cursor-pointer">
            {{ busy ? 'Processando...' : `Pagar ${formatCents(order.total_cents)}` }}
          </button>
        </form>

        <button
          v-else-if="!order.payment_external_id"
          type="button"
          :disabled="busy"
          class="rounded-xl bg-stone-900 disabled:opacity-40 text-white px-5 py-2.5 text-sm font-semibold cursor-pointer"
          @click="run(() => orderAction(order.id, 'pay'), 'Cobrança gerada')"
        >
          Gerar pagamento
        </button>
        <p v-else class="text-sm text-stone-600">Siga as instruções do meio de pagamento escolhido.</p>
      </template>

      <p v-if="error" class="text-sm text-red-700 bg-red-50 border border-red-200 rounded-xl px-3.5 py-2.5">{{ error }}</p>
    </div>

    <footer class="border-t border-stone-100 px-6 py-3">
      <button type="button" :disabled="busy" class="text-xs text-stone-500 hover:text-red-700 hover:underline cursor-pointer" @click="cancel">
        Cancelar pedido
      </button>
    </footer>
  </section>
</template>
