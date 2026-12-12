<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { api, formatCents, formatDate, type OrderDetail } from '../../lib/api'

interface Shipment {
  id: string
  carrier: string
  tracking_code: string | null
  tracking_url: string | null
  status: string
}

interface ReturnRequest {
  id: string
  status: string
  store_note: string | null
  return_code: string | null
  return_url: string | null
  created_at: string
  items: { order_item_id: string; title: string; quantity: number }[]
}

interface AfterSales {
  shipments: Shipment[]
  returns: ReturnRequest[]
  refunds: { id: string; amount_cents: number; status: string }[]
}

const SHIPMENT: Record<string, string> = { preparing: 'Em preparação', shipped: 'A caminho', delivered: 'Entregue', failed: 'Problema na entrega' }
const RETURN: Record<string, string> = { requested: 'Aguardando a loja', approved: 'Aprovada', rejected: 'Recusada', received: 'Recebida pela loja', canceled: 'Cancelada' }

const props = defineProps<{ order: OrderDetail }>()

const data = ref<AfterSales | null>(null)
const asking = ref(false)
const busy = ref(false)
const error = ref('')
const reason = ref('')
const quantities = reactive<Record<string, number>>({})

/** Unidades que ainda não estão em outra devolução. */
const returnable = computed(() =>
  props.order.items
    .map((item) => {
      const taken = (data.value?.returns ?? [])
        .filter((r) => r.status !== 'rejected' && r.status !== 'canceled')
        .flatMap((r) => r.items)
        .filter((i) => i.order_item_id === item.id)
        .reduce((sum, i) => sum + i.quantity, 0)
      return { id: item.id, title: item.title_snapshot, left: item.quantity - taken }
    })
    .filter((item) => item.left > 0),
)

const refunds = computed(() => data.value?.refunds.filter((r) => r.status !== 'failed') ?? [])

async function load() {
  try {
    data.value = await api<AfterSales>(`/api/v1/storefront/orders/${props.order.id}/after-sales`)
  } catch {
    // A página do pedido continua útil sem esta parte.
  }
}

async function send(path: string, body?: unknown) {
  busy.value = true
  error.value = ''
  try {
    await api(path, { method: 'POST', body: body ? JSON.stringify(body) : undefined })
    await load()
    return true
  } catch {
    error.value = 'Não foi possível concluir. Atualize a página e tente de novo.'
    return false
  } finally {
    busy.value = false
  }
}

async function submit() {
  const items = returnable.value
    .map((item) => ({ order_item_id: item.id, quantity: Number(quantities[item.id] ?? 0) }))
    .filter((item) => item.quantity > 0)
  if (!items.length) {
    error.value = 'Escolha ao menos um item.'
    return
  }
  if (await send(`/api/v1/storefront/orders/${props.order.id}/returns`, { reason: reason.value, items })) {
    asking.value = false
    reason.value = ''
    for (const key of Object.keys(quantities)) delete quantities[key]
  }
}

watch(() => props.order.status, load)
onMounted(load)
</script>

<template>
  <section v-if="data?.shipments.length" class="bg-white rounded-3xl border border-stone-200 p-6 space-y-3 text-sm">
    <h2 class="font-semibold text-stone-900">Rastreio</h2>
    <div v-for="s in data.shipments" :key="s.id" class="flex flex-wrap items-center justify-between gap-3">
      <p class="text-stone-600">
        {{ s.carrier }}
        <span v-if="s.tracking_code" class="font-mono text-stone-900 select-all"> {{ s.tracking_code }}</span>
      </p>
      <p class="flex items-center gap-3">
        <span class="text-stone-900 font-semibold">{{ SHIPMENT[s.status] ?? s.status }}</span>
        <a v-if="s.tracking_url" :href="s.tracking_url" target="_blank" rel="noopener noreferrer" class="underline">Acompanhar</a>
      </p>
    </div>
  </section>

  <section v-if="data && (data.returns.length || refunds.length || (order.status === 'delivered' && returnable.length))" class="bg-white rounded-3xl border border-stone-200 p-6 space-y-4 text-sm">
    <h2 class="font-semibold text-stone-900">Devoluções e reembolsos</h2>

    <div v-for="r in data.returns" :key="r.id" class="space-y-1 border-b border-stone-100 pb-3">
      <div class="flex flex-wrap justify-between gap-3">
        <span class="text-stone-600">{{ r.items.map((i) => `${i.quantity} × ${i.title}`).join(', ') }}</span>
        <span class="font-semibold text-stone-900">{{ RETURN[r.status] ?? r.status }}</span>
      </div>
      <p class="text-xs text-stone-500">Pedida em {{ formatDate(r.created_at) }}</p>
      <p v-if="r.store_note" class="text-stone-600">{{ r.store_note }}</p>
      <p v-if="r.return_code" class="text-stone-600">Código de postagem: <span class="font-mono text-stone-900 select-all">{{ r.return_code }}</span></p>
      <a v-if="r.return_url" :href="r.return_url" target="_blank" rel="noopener noreferrer" class="underline">Instruções de envio</a>
      <button v-if="r.status === 'requested'" type="button" :disabled="busy" class="block underline text-stone-500 cursor-pointer" @click="send(`/api/v1/storefront/returns/${r.id}/cancel`)">Cancelar pedido de devolução</button>
    </div>

    <p v-for="r in refunds" :key="r.id" class="flex justify-between gap-3 text-stone-600">
      <span>{{ r.status === 'completed' ? 'Reembolso feito' : 'Reembolso em processamento' }}</span>
      <span class="font-mono text-stone-900">{{ formatCents(r.amount_cents) }}</span>
    </p>

    <template v-if="order.status === 'delivered' && returnable.length">
      <button v-if="!asking" type="button" class="rounded-xl border border-stone-300 px-5 py-2.5 font-semibold cursor-pointer" @click="asking = true">Pedir devolução</button>
      <form v-else class="space-y-3" @submit.prevent="submit">
        <label v-for="item in returnable" :key="item.id" class="flex items-center justify-between gap-3">
          <span class="text-stone-600">{{ item.title }}</span>
          <select v-model.number="quantities[item.id]" class="rounded-xl border border-stone-300 px-3 py-2">
            <option :value="undefined">0</option>
            <option v-for="n in item.left" :key="n" :value="n">{{ n }}</option>
          </select>
        </label>
        <textarea v-model="reason" required rows="3" maxlength="1000" aria-label="Motivo" placeholder="Por que você quer devolver?" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5" />
        <div class="flex gap-3">
          <button type="submit" :disabled="busy" class="rounded-xl bg-red-700 disabled:opacity-40 text-on-primary px-5 py-2.5 font-semibold cursor-pointer">{{ busy ? 'Enviando...' : 'Enviar pedido' }}</button>
          <button type="button" class="underline text-stone-500 cursor-pointer" @click="asking = false">Voltar</button>
        </div>
      </form>
    </template>

    <p v-if="error" class="text-red-400" role="alert">{{ error }}</p>
  </section>
</template>
