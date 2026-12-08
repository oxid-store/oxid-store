<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import { formatCents, orderAction, simulatePixPayment, type OrderDetail } from '../../lib/api'
import { notify } from '../../lib/ui'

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

function cancel() {
  if (!window.confirm('Cancelar este pedido?')) return
  run(() => orderAction(props.order.id, 'cancel'), 'Pedido cancelado')
}
</script>

<template>
  <section class="bg-white rounded-3xl border border-amber-300 p-6 space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h2 class="font-semibold text-stone-900">Pagamento pendente · {{ formatCents(order.total_cents) }}</h2>
      <span v-if="secondsLeft !== null && !expired" class="text-xs font-mono text-amber-800">
        Estoque reservado por {{ countdown }}
      </span>
    </div>

    <p v-if="expired" class="text-sm text-stone-600">
      O prazo de pagamento terminou. O pedido será cancelado em instantes; não pague o código anterior.
    </p>

    <template v-else>
      <template v-if="pixCode">
        <img v-if="qrImage" :src="qrImage" alt="QR code do Pix" width="200" height="200" class="mx-auto rounded-xl border border-stone-200" />
        <pre class="bg-stone-100 border border-stone-200 rounded-xl p-3.5 text-xs font-mono whitespace-pre-wrap break-all">{{ pixCode }}</pre>
        <div class="flex flex-wrap gap-3">
          <button type="button" class="rounded-xl bg-stone-900 text-white px-5 py-2.5 text-sm font-semibold cursor-pointer" @click="copy">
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
      </template>
      <template v-else-if="boletoUrl || digitableLine">
        <pre v-if="digitableLine" class="bg-stone-100 border border-stone-200 rounded-xl p-3.5 text-xs font-mono whitespace-pre-wrap break-all">{{ digitableLine }}</pre>
        <a v-if="boletoUrl" :href="boletoUrl" target="_blank" rel="noopener noreferrer" class="inline-block rounded-xl bg-stone-900 text-white px-5 py-2.5 text-sm font-semibold">
          Abrir o boleto
        </a>
      </template>
      <a
        v-else-if="paymentUrl"
        :href="paymentUrl"
        target="_blank"
        rel="noopener noreferrer"
        class="inline-block rounded-xl bg-stone-900 text-white px-5 py-2.5 text-sm font-semibold"
      >
        Ir para o pagamento
      </a>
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

    <button type="button" :disabled="busy" class="text-xs font-semibold text-red-700 hover:underline cursor-pointer" @click="cancel">
      Cancelar pedido
    </button>
  </section>
</template>
