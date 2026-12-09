<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { apiRequest, formatCents, type AfterSales, type Refund, type ReturnRequest, type Shipment, isOwner } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from './FeedbackBar.vue'
import { confirmDanger } from '../lib/confirm'

const props = defineProps<{ orderId: string; orderStatus: string; totalCents: number }>()
const emit = defineEmits<{ changed: [] }>()

const SHIPMENT_STATUSES = ['preparing', 'shipped', 'delivered', 'failed'] as const

const data = ref<AfterSales | null>(null)
const busy = ref(false)
const { error, feedback, showError, showSuccess, clear } = useFeedback()
const shipment = reactive({ carrier: '', tracking_code: '', tracking_url: '', status: 'shipped' })
const refund = reactive({ amount: '', method: 'manual', note: '' })
const codes = reactive<Record<string, string>>({})
const notes = reactive<Record<string, string>>({})
const restock = reactive<Record<string, boolean>>({})

type Tab = 'shipments' | 'returns' | 'refunds'
const tab = ref<Tab>('shipments')
const editingShipment = ref<string | null>(null)
const addingShipment = ref(false)
const replyOpen = reactive<Record<string, boolean>>({})
const refundOpen = ref(false)
let firstLoad = true

const canShip = computed(() => props.orderStatus !== 'pending_payment' && props.orderStatus !== 'canceled')
const leftCents = computed(() => Math.max(0, props.totalCents - (data.value?.refunded_cents ?? 0)))
const openReturns = computed(() => data.value?.returns.filter((r) => r.status === 'requested' || r.status === 'approved').length ?? 0)
const pendingRefunds = computed(() => data.value?.refunds.filter((r) => r.status === 'pending').length ?? 0)
const https = (url: string | null | undefined) => (url && url.startsWith('https://') ? url : '')

async function load() {
  try {
    const next = await apiRequest<AfterSales>(`/api/v1/admin/orders/${props.orderId}/after-sales`)
    for (const r of next.returns) {
      codes[r.id] = r.return_code ?? ''
      notes[r.id] = r.store_note ?? ''
      restock[r.id] ??= true
    }
    data.value = next
    if (firstLoad) {
      // Open the part that waits for someone.
      firstLoad = false
      const waiting = next.returns.some((r) => r.status === 'requested' || r.status === 'approved')
      tab.value = waiting ? 'returns' : next.refunds.some((r) => r.status === 'pending') ? 'refunds' : 'shipments'
    }
  } catch (err) {
    showError(err)
  }
}

async function send(method: 'POST' | 'PATCH', path: string, body: unknown) {
  clear()
  busy.value = true
  try {
    await apiRequest(path, { method, body: JSON.stringify(body) })
    showSuccess(t('as.saved'))
    await load()
    emit('changed')
    return true
  } catch (err) {
    showError(err)
    return false
  } finally {
    busy.value = false
  }
}

async function addShipment() {
  if (await send('POST', `/api/v1/admin/orders/${props.orderId}/shipments`, shipment)) {
    Object.assign(shipment, { carrier: '', tracking_code: '', tracking_url: '' })
    addingShipment.value = false
  }
}

async function saveShipment(s: Shipment) {
  const saved = await send('PATCH', `/api/v1/admin/shipments/${s.id}`, {
    carrier: s.carrier,
    tracking_code: s.tracking_code ?? '',
    tracking_url: s.tracking_url ?? '',
    status: s.status,
  })
  if (saved) editingShipment.value = null
}

function moveReturn(r: ReturnRequest, status?: string) {
  return send('PATCH', `/api/v1/admin/returns/${r.id}`, {
    status,
    store_note: notes[r.id],
    return_code: codes[r.id],
    restock: status === 'received' && restock[r.id],
  })
}

async function addRefund() {
  const cents = Math.round(Number(refund.amount.replace(',', '.')) * 100)
  if (!Number.isFinite(cents) || cents <= 0) return showError(t('as.badAmount'))
  if (!await confirmDanger(t(refund.method === 'gateway' ? 'as.confirmGateway' : 'as.confirmManual', { amount: formatCents(cents) }))) return
  if (await send('POST', `/api/v1/admin/orders/${props.orderId}/refunds`, { amount_cents: cents, method: refund.method, note: refund.note })) {
    Object.assign(refund, { amount: '', note: '' })
    refundOpen.value = false
  }
}

/** Opens the refund form with what is still left to give back. */
function refundTheRest() {
  refund.amount = (leftCents.value / 100).toFixed(2)
  refundOpen.value = true
}

function closeRefund(r: Refund, status: 'completed' | 'failed') {
  return send('PATCH', `/api/v1/admin/refunds/${r.id}`, { status })
}

onMounted(load)
</script>

<template>
  <section class="card col-12" style="display: grid; gap: 16px">
    <div class="card__head"><span>{{ t('as.title') }}</span></div>
    <FeedbackBar :error="error" :feedback="feedback" />

    <template v-if="data">
      <div class="tabs" role="tablist">
        <button type="button" role="tab" class="tab" :aria-selected="tab === 'shipments'" @click="tab = 'shipments'">
          {{ t('as.shipments') }} ({{ data.shipments.length }})
        </button>
        <button type="button" role="tab" class="tab" :aria-selected="tab === 'returns'" @click="tab = 'returns'">
          {{ t('as.returns') }} ({{ data.returns.length }})<template v-if="openReturns"> · {{ t('as.waiting', { n: openReturns }) }}</template>
        </button>
        <button type="button" role="tab" class="tab" :aria-selected="tab === 'refunds'" @click="tab = 'refunds'">
          {{ t('as.refunds') }}<template v-if="pendingRefunds"> · {{ t('as.waiting', { n: pendingRefunds }) }}</template>
        </button>
      </div>

      <div v-if="tab === 'shipments'" class="ob-page" style="gap: 12px" role="tabpanel">
        <p v-if="!canShip" class="muted" style="margin: 0">{{ t('as.noShipments') }}</p>
        <p v-else-if="!data.shipments.length && !addingShipment" class="muted" style="margin: 0">{{ t('as.shipHint') }}</p>

        <template v-for="s in data.shipments" :key="s.id">
          <form v-if="editingShipment === s.id" class="ob-grid-4" style="align-items: end" @submit.prevent="saveShipment(s)">
            <label class="field-wrap"><span class="label">{{ t('as.carrier') }}</span><input v-model="s.carrier" required maxlength="100" class="field" /></label>
            <label class="field-wrap"><span class="label">{{ t('as.tracking') }}</span><input v-model="s.tracking_code" maxlength="100" class="field mono" /></label>
            <label class="field-wrap"><span class="label">{{ t('as.trackingUrl') }}</span><input v-model="s.tracking_url" type="url" maxlength="500" class="field mono" /></label>
            <label class="field-wrap">
              <span class="label">{{ t('dash.colStatus') }}</span>
              <select v-model="s.status" class="field"><option v-for="v in SHIPMENT_STATUSES" :key="v" :value="v">{{ t(`as.ship.${v}`) }}</option></select>
            </label>
            <div class="ob-row">
              <button type="submit" class="btn btn--primary btn--sm" :disabled="busy">{{ t('common.save') }}</button>
              <button type="button" class="btn btn--sm" @click="editingShipment = null; load()">{{ t('common.cancel') }}</button>
            </div>
          </form>
          <div v-else class="ob-row" style="justify-content: space-between; flex-wrap: wrap; gap: 10px">
            <span class="ob-row" style="gap: 10px; flex-wrap: wrap">
              <strong>{{ s.carrier }}</strong>
              <a v-if="https(s.tracking_url) && s.tracking_code" :href="https(s.tracking_url)" target="_blank" rel="noopener noreferrer" class="mono">{{ s.tracking_code }}</a>
              <span v-else-if="s.tracking_code" class="mono">{{ s.tracking_code }}</span>
            </span>
            <span class="ob-row">
              <span class="status" :class="{ 'status--on': s.status === 'delivered' }">{{ t(`as.ship.${s.status}`) }}</span>
              <button type="button" class="btn btn--sm" @click="editingShipment = s.id">{{ t('as.edit') }}</button>
            </span>
          </div>
        </template>

        <form v-if="canShip && addingShipment" class="ob-grid-4" style="align-items: end" @submit.prevent="addShipment">
          <label class="field-wrap"><span class="label">{{ t('as.carrier') }}</span><input v-model="shipment.carrier" required maxlength="100" class="field" /></label>
          <label class="field-wrap"><span class="label">{{ t('as.tracking') }}</span><input v-model="shipment.tracking_code" maxlength="100" class="field mono" /></label>
          <label class="field-wrap"><span class="label">{{ t('as.trackingUrl') }}</span><input v-model="shipment.tracking_url" type="url" maxlength="500" class="field mono" /></label>
          <label class="field-wrap">
            <span class="label">{{ t('dash.colStatus') }}</span>
            <select v-model="shipment.status" class="field"><option v-for="v in SHIPMENT_STATUSES" :key="v" :value="v">{{ t(`as.ship.${v}`) }}</option></select>
          </label>
          <div class="ob-row">
            <button type="submit" class="btn btn--primary btn--sm" :disabled="busy">{{ t('as.addShipment') }}</button>
            <button type="button" class="btn btn--sm" @click="addingShipment = false">{{ t('common.cancel') }}</button>
          </div>
        </form>
        <div v-else-if="canShip"><button type="button" class="btn btn--sm" @click="addingShipment = true">{{ t('as.addShipment') }}</button></div>
      </div>

      <div v-if="tab === 'returns'" class="ob-page" style="gap: 12px" role="tabpanel">
        <p v-if="!data.returns.length" class="muted" style="margin: 0">{{ t('as.noReturns') }}</p>
        <div v-for="r in data.returns" :key="r.id" class="ob-page" style="gap: 10px; border-top: 1px solid var(--color-hairline); padding-top: 12px">
          <div class="ob-row" style="justify-content: space-between; flex-wrap: wrap">
            <span class="status" :class="{ 'status--on': r.status === 'received' }">{{ t(`as.ret.${r.status}`) }}</span>
            <span class="mono muted" style="font-size: 12px">{{ formatDateTime(r.created_at) }}</span>
          </div>
          <p style="margin: 0">{{ r.items.map((i) => `${i.quantity} × ${i.title}`).join(', ') }}</p>
          <p v-if="r.reason" class="muted" style="margin: 0; white-space: pre-line">{{ r.reason }}</p>

          <div class="ob-row" style="flex-wrap: wrap; gap: 10px">
            <button v-if="r.status === 'requested'" type="button" class="btn btn--primary btn--sm" :disabled="busy" @click="moveReturn(r, 'approved')">{{ t('as.approve') }}</button>
            <template v-if="r.status === 'approved'">
              <label class="ob-row" style="gap: 8px; font-size: 14px"><input v-model="restock[r.id]" type="checkbox" />{{ t('as.restock') }}</label>
              <button type="button" class="btn btn--primary btn--sm" :disabled="busy" @click="moveReturn(r, 'received')">{{ t('as.receive') }}</button>
            </template>
            <button v-if="r.status === 'requested' || r.status === 'approved'" type="button" class="btn btn--sm" :disabled="busy" @click="moveReturn(r, 'rejected')">{{ t('as.reject') }}</button>
            <button type="button" class="btn btn--sm" @click="replyOpen[r.id] = !replyOpen[r.id]">{{ t('as.replyToggle') }}</button>
          </div>
          <div v-if="replyOpen[r.id]" class="ob-grid-4" style="align-items: end">
            <label class="field-wrap"><span class="label">{{ t('as.returnCode') }}</span><input v-model="codes[r.id]" maxlength="100" class="field mono" /></label>
            <label class="field-wrap"><span class="label">{{ t('as.customerReply') }}</span><input v-model="notes[r.id]" maxlength="1000" class="field" /></label>
            <div><button type="button" class="btn btn--sm" :disabled="busy" @click="moveReturn(r)">{{ t('common.save') }}</button></div>
          </div>
        </div>
      </div>

      <div v-if="tab === 'refunds'" class="ob-page" style="gap: 12px" role="tabpanel">
        <p style="margin: 0">{{ t('as.summary', { paid: formatCents(totalCents), refunded: formatCents(data.refunded_cents), left: formatCents(leftCents) }) }}</p>
        <p v-if="!data.refunds.length" class="muted" style="margin: 0">{{ t('as.noRefunds') }}</p>
        <ul v-if="data.refunds.length" class="list">
          <li v-for="r in data.refunds" :key="r.id">
            <span>{{ formatCents(r.amount_cents) }} · {{ t(`as.method.${r.method}`) }}<span v-if="r.note" class="muted"> · {{ r.note }}</span></span>
            <span class="ob-row">
              <span class="status" :class="{ 'status--on': r.status === 'completed' }">{{ t(`as.refund.${r.status}`) }}</span>
              <template v-if="isOwner && r.status === 'pending'">
                <button type="button" class="btn btn--sm" :disabled="busy" @click="closeRefund(r, 'completed')">{{ t('as.markDone') }}</button>
                <button type="button" class="btn btn--sm" :disabled="busy" @click="closeRefund(r, 'failed')">{{ t('as.markFailed') }}</button>
              </template>
            </span>
          </li>
        </ul>

        <template v-if="isOwner && orderStatus !== 'pending_payment' && leftCents > 0">
          <div v-if="!refundOpen" class="ob-row" style="gap: 10px; flex-wrap: wrap">
            <button type="button" class="btn btn--primary btn--sm" @click="refundTheRest">{{ t('as.refundRest') }}</button>
            <button type="button" class="btn btn--sm" @click="refundOpen = true">{{ t('as.newRefund') }}</button>
          </div>
          <form v-else class="ob-page" style="gap: 10px" @submit.prevent="addRefund">
            <div class="ob-grid-4" style="align-items: end">
              <label class="field-wrap"><span class="label">{{ t('as.amount') }}</span><input v-model="refund.amount" required inputmode="decimal" class="field mono" placeholder="0.00" /></label>
              <label class="field-wrap">
                <span class="label">{{ t('as.how') }}</span>
                <select v-model="refund.method" class="field"><option value="manual">{{ t('as.method.manual') }}</option><option value="gateway">{{ t('as.method.gateway') }}</option></select>
              </label>
              <label class="field-wrap"><span class="label">{{ t('as.internalNote') }}</span><input v-model="refund.note" maxlength="500" class="field" /></label>
              <div class="ob-row">
                <button type="submit" class="btn btn--primary btn--sm" :disabled="busy">{{ t('as.addRefund') }}</button>
                <button type="button" class="btn btn--sm" @click="refundOpen = false">{{ t('common.cancel') }}</button>
              </div>
            </div>
            <p class="muted" style="margin: 0; font-size: 13px">{{ t('as.howHint') }}</p>
          </form>
        </template>
      </div>
    </template>
  </section>
</template>
