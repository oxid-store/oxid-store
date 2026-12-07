<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { apiRequest, formatCents, type AfterSales, type Refund, type ReturnRequest, type Shipment, isOwner } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from './FeedbackBar.vue'
import { confirmDanger } from '../lib/confirm'

const props = defineProps<{ orderId: string; orderStatus: string }>()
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

async function load() {
  try {
    const next = await apiRequest<AfterSales>(`/api/v1/admin/orders/${props.orderId}/after-sales`)
    for (const r of next.returns) {
      codes[r.id] = r.return_code ?? ''
      notes[r.id] = r.store_note ?? ''
      restock[r.id] ??= true
    }
    data.value = next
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
  }
}

function saveShipment(s: Shipment) {
  return send('PATCH', `/api/v1/admin/shipments/${s.id}`, {
    carrier: s.carrier,
    tracking_code: s.tracking_code ?? '',
    tracking_url: s.tracking_url ?? '',
    status: s.status,
  })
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
  }
}

function closeRefund(r: Refund, status: 'completed' | 'failed') {
  return send('PATCH', `/api/v1/admin/refunds/${r.id}`, { status })
}

onMounted(load)
</script>

<template>
  <section class="card col-12" style="display: grid; gap: 22px">
    <div class="card__head"><span>{{ t('as.title') }}</span></div>
    <FeedbackBar :error="error" :feedback="feedback" />

    <template v-if="data">
      <div class="ob-page" style="gap: 12px">
        <h3 class="label" style="margin: 0">{{ t('as.shipments') }}</h3>
        <form v-for="s in data.shipments" :key="s.id" class="ob-grid-4" style="align-items: end" @submit.prevent="saveShipment(s)">
          <label class="field-wrap"><span class="label">{{ t('as.carrier') }}</span><input v-model="s.carrier" required maxlength="100" class="field" /></label>
          <label class="field-wrap"><span class="label">{{ t('as.tracking') }}</span><input v-model="s.tracking_code" maxlength="100" class="field mono" /></label>
          <label class="field-wrap"><span class="label">{{ t('as.trackingUrl') }}</span><input v-model="s.tracking_url" type="url" maxlength="500" class="field mono" /></label>
          <label class="field-wrap">
            <span class="label">{{ t('dash.colStatus') }}</span>
            <select v-model="s.status" class="field"><option v-for="v in SHIPMENT_STATUSES" :key="v" :value="v">{{ t(`as.ship.${v}`) }}</option></select>
          </label>
          <div><button type="submit" class="btn btn--sm" :disabled="busy">{{ t('common.save') }}</button></div>
        </form>
        <form v-if="orderStatus !== 'pending_payment' && orderStatus !== 'canceled'" class="ob-grid-4" style="align-items: end" @submit.prevent="addShipment">
          <label class="field-wrap"><span class="label">{{ t('as.carrier') }}</span><input v-model="shipment.carrier" required maxlength="100" class="field" /></label>
          <label class="field-wrap"><span class="label">{{ t('as.tracking') }}</span><input v-model="shipment.tracking_code" maxlength="100" class="field mono" /></label>
          <label class="field-wrap"><span class="label">{{ t('as.trackingUrl') }}</span><input v-model="shipment.tracking_url" type="url" maxlength="500" class="field mono" /></label>
          <label class="field-wrap">
            <span class="label">{{ t('dash.colStatus') }}</span>
            <select v-model="shipment.status" class="field"><option v-for="v in SHIPMENT_STATUSES" :key="v" :value="v">{{ t(`as.ship.${v}`) }}</option></select>
          </label>
          <div><button type="submit" class="btn btn--primary btn--sm" :disabled="busy">{{ t('as.addShipment') }}</button></div>
        </form>
        <p v-else-if="!data.shipments.length" class="muted" style="margin: 0">{{ t('as.noShipments') }}</p>
      </div>

      <div class="ob-page" style="gap: 12px">
        <h3 class="label" style="margin: 0">{{ t('as.returns') }}</h3>
        <p v-if="!data.returns.length" class="muted" style="margin: 0">{{ t('as.noReturns') }}</p>
        <div v-for="r in data.returns" :key="r.id" class="ob-page" style="gap: 10px; border-top: 1px solid var(--color-hairline); padding-top: 12px">
          <div class="ob-row" style="justify-content: space-between; flex-wrap: wrap">
            <span class="status">{{ t(`as.ret.${r.status}`) }}</span>
            <span class="mono muted" style="font-size: 12px">{{ formatDateTime(r.created_at) }}</span>
          </div>
          <p style="margin: 0">{{ r.items.map((i) => `${i.quantity} × ${i.title}`).join(', ') }}</p>
          <p v-if="r.reason" class="muted" style="margin: 0; white-space: pre-line">{{ r.reason }}</p>
          <div class="ob-grid-4" style="align-items: end">
            <label class="field-wrap"><span class="label">{{ t('as.returnCode') }}</span><input v-model="codes[r.id]" maxlength="100" class="field mono" /></label>
            <label class="field-wrap"><span class="label">{{ t('as.customerReply') }}</span><input v-model="notes[r.id]" maxlength="1000" class="field" /></label>
            <label v-if="r.status === 'approved'" class="ob-row" style="gap: 8px; font-size: 14px"><input v-model="restock[r.id]" type="checkbox" />{{ t('as.restock') }}</label>
            <div class="ob-row" style="flex-wrap: wrap">
              <button v-if="r.status === 'requested'" type="button" class="btn btn--primary btn--sm" :disabled="busy" @click="moveReturn(r, 'approved')">{{ t('as.approve') }}</button>
              <button v-if="r.status === 'approved'" type="button" class="btn btn--primary btn--sm" :disabled="busy" @click="moveReturn(r, 'received')">{{ t('as.receive') }}</button>
              <button v-if="r.status === 'requested' || r.status === 'approved'" type="button" class="btn btn--sm" :disabled="busy" @click="moveReturn(r, 'rejected')">{{ t('as.reject') }}</button>
              <button type="button" class="btn btn--sm" :disabled="busy" @click="moveReturn(r)">{{ t('common.save') }}</button>
            </div>
          </div>
        </div>
      </div>

      <div class="ob-page" style="gap: 12px">
        <h3 class="label" style="margin: 0">{{ t('as.refunds') }} · {{ t('as.refunded', { amount: formatCents(data.refunded_cents) }) }}</h3>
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
        <form v-if="isOwner && orderStatus !== 'pending_payment'" class="ob-grid-4" style="align-items: end" @submit.prevent="addRefund">
          <label class="field-wrap"><span class="label">{{ t('as.amount') }}</span><input v-model="refund.amount" required inputmode="decimal" class="field mono" placeholder="0.00" /></label>
          <label class="field-wrap">
            <span class="label">{{ t('as.how') }}</span>
            <select v-model="refund.method" class="field"><option value="manual">{{ t('as.method.manual') }}</option><option value="gateway">{{ t('as.method.gateway') }}</option></select>
          </label>
          <label class="field-wrap"><span class="label">{{ t('as.internalNote') }}</span><input v-model="refund.note" maxlength="500" class="field" /></label>
          <div><button type="submit" class="btn btn--primary btn--sm" :disabled="busy">{{ t('as.addRefund') }}</button></div>
        </form>
      </div>
    </template>
  </section>
</template>
