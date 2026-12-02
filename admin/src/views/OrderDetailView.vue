<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { apiRequest, formatCents, type OrderDetail } from '../lib/api'
import { formatDateTime, statusLabel, t } from '../lib/i18n'

const route = useRoute()
const order = ref<OrderDetail | null>(null)
const loading = ref(true)
const error = ref('')
const feedback = ref('')
const copiedPix = ref(false)

const statuses = ['pending_payment', 'paid', 'processing', 'shipped', 'delivered', 'canceled']

const shippingEntries = computed(() => {
  if (!order.value || !order.value.shipping_address) return []
  return Object.entries(order.value.shipping_address)
})

const pixCopyPaste = computed(() => {
  const payload = order.value?.payment_payload
  if (!payload) return null
  const val = payload.copy_paste
  return typeof val === 'string' && val.length > 0 ? val : null
})

async function loadOrder() {
  loading.value = true
  error.value = ''
  try {
    const id = String(route.params.id)
    order.value = await apiRequest<OrderDetail>(`/api/v1/admin/orders/${id}`)
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
}

async function changeStatus(newStatus: string) {
  if (!order.value) return
  error.value = ''
  feedback.value = ''
  try {
    order.value = await apiRequest<OrderDetail>(`/api/v1/admin/orders/${order.value.id}/status`, {
      method: 'PATCH',
      body: JSON.stringify({ status: newStatus }),
    })
    feedback.value = t('orders.statusUpdated', { status: statusLabel(newStatus) })
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function copyPix() {
  if (!pixCopyPaste.value) return
  try {
    await navigator.clipboard.writeText(pixCopyPaste.value)
    copiedPix.value = true
    setTimeout(() => {
      copiedPix.value = false
    }, 2000)
  } catch {
    // fallback silencioso
  }
}

onMounted(loadOrder)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="ob-row" style="margin-bottom: 10px">
          <router-link to="/orders" class="btn btn--ghost btn--sm" style="padding-left: 0">
            {{ t('common.back') }}
          </router-link>
          <span class="label">{{ t('orderDetail.eyebrow') }}</span>
        </div>
        <h1 class="display display--md">
          {{ order ? order.order_number : '...' }}
        </h1>
      </div>

      <div v-if="order" class="ob-row">
        <span
          class="status"
          :class="{ 'status--on': order.status === 'paid' || order.status === 'delivered' }"
        >
          {{ statusLabel(order.status) }}
        </span>
        <select
          :value="order.status"
          class="field"
          style="width: auto; min-width: 200px"
          @change="changeStatus(($event.target as HTMLSelectElement).value)"
        >
          <option v-for="s in statuses" :key="s" :value="s">{{ statusLabel(s) }}</option>
        </select>
      </div>
    </header>

    <div v-if="error" class="toast">
      <span class="toast__key">{{ t('common.error') }}</span>
      <span>{{ error }}</span>
    </div>
    <div v-if="feedback" class="toast">
      <span class="toast__key">{{ t('common.sync') }}</span>
      <span>{{ feedback }}</span>
    </div>

    <div v-if="loading" class="card">
      <div class="card__head"><span>{{ t('common.loading') }}</span><span>...</span></div>
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <div v-else-if="order" class="bento">
      <!-- Resumo Financeiro -->
      <section class="card col-5">
        <div class="card__head"><span>{{ t('orderDetail.summary') }}</span><span>01</span></div>
        <div class="num-xl">{{ formatCents(order.total_cents) }}</div>
        <ul class="list" style="margin-top: 20px">
          <li>
            <span class="muted">{{ t('orderDetail.subtotal') }}</span>
            <span class="mono">{{ formatCents(order.subtotal_cents) }}</span>
          </li>
          <li>
            <span class="muted">{{ t('orderDetail.shipping') }}</span>
            <span class="mono">{{ formatCents(order.shipping_cents) }}</span>
          </li>
          <li>
            <span class="muted">{{ t('orderDetail.discount') }}</span>
            <span class="mono">- {{ formatCents(order.discount_cents) }}</span>
          </li>
          <li>
            <span style="font-weight: 500">{{ t('orderDetail.total') }}</span>
            <span class="mono" style="color: var(--color-primary)">{{ formatCents(order.total_cents) }}</span>
          </li>
        </ul>
      </section>

      <!-- Metadados & Endereço -->
      <section class="card col-7">
        <div class="card__head"><span>{{ t('orderDetail.shippingCard') }}</span><span>02</span></div>
        <ul class="list">
          <li>
            <span class="muted">{{ t('orderDetail.createdAt') }}</span>
            <span class="mono">{{ formatDateTime(order.created_at) }}</span>
          </li>
          <li>
            <span class="muted">{{ t('orderDetail.updatedAt') }}</span>
            <span class="mono">{{ formatDateTime(order.updated_at) }}</span>
          </li>
          <li v-if="order.reservation_expires_at">
            <span class="muted">{{ t('orderDetail.reservationExpires') }}</span>
            <span class="mono" style="color: var(--color-primary)">
              {{ formatDateTime(order.reservation_expires_at) }}
            </span>
          </li>
          <li>
            <span class="muted">{{ t('orderDetail.customer') }}</span>
            <span class="mono" style="font-size: 13px">
              {{ order.customer_id || t('orderDetail.guest') }}
            </span>
          </li>
          <template v-if="shippingEntries.length > 0">
            <li v-for="[k, v] in shippingEntries" :key="k">
              <span class="label">{{ k }}</span>
              <span class="mono">{{ typeof v === 'object' ? JSON.stringify(v) : String(v) }}</span>
            </li>
          </template>
          <li v-else>
            <span class="muted">{{ t('orderDetail.noShipping') }}</span>
          </li>
        </ul>
      </section>

      <!-- Itens do Pedido -->
      <section class="card col-12">
        <div class="card__head">
          <span>{{ t('orderDetail.itemsCard') }}</span>
          <span>{{ order.items.length }} {{ t('common.items') }}</span>
        </div>

        <table class="table">
          <thead>
            <tr>
              <th>{{ t('prod.colSku') }}</th>
              <th>{{ t('prod.colVariant') }}</th>
              <th class="num">{{ t('orderDetail.colQty') }}</th>
              <th class="num">{{ t('orderDetail.colUnitPrice') }}</th>
              <th class="num">{{ t('orderDetail.colLineTotal') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="item in order.items" :key="item.id">
              <td class="mono">{{ item.sku_snapshot }}</td>
              <td>{{ item.title_snapshot }}</td>
              <td class="num">{{ item.quantity }}</td>
              <td class="num">{{ formatCents(item.unit_price_cents) }}</td>
              <td class="num">{{ formatCents(item.unit_price_cents * item.quantity) }}</td>
            </tr>
          </tbody>
        </table>
      </section>

      <!-- Pagamento & Gateway -->
      <section class="card col-12">
        <div class="card__head"><span>{{ t('orderDetail.paymentCard') }}</span><span>04</span></div>
        <ul class="list" style="margin-bottom: 18px">
          <li>
            <span class="muted">{{ t('orderDetail.gateway') }}</span>
            <span class="tag">{{ order.payment_plugin_id || '—' }}</span>
          </li>
          <li>
            <span class="muted">{{ t('orderDetail.externalId') }}</span>
            <span class="mono">{{ order.payment_external_id || '—' }}</span>
          </li>
        </ul>

        <div v-if="pixCopyPaste" style="margin-bottom: 18px">
          <div class="ob-row" style="justify-content: space-between; margin-bottom: 8px">
            <span class="label">{{ t('orderDetail.pixCode') }}</span>
            <button type="button" class="btn btn--sm" @click="copyPix">
              {{ copiedPix ? t('common.copied') : t('common.copy') }}
            </button>
          </div>
          <pre
            class="mono"
            style="
              margin: 0;
              padding: 14px;
              background: var(--color-surface2);
              border: 1px solid var(--color-hairline);
              border-radius: var(--radius-control);
              font-size: 12px;
              white-space: pre-wrap;
              word-break: break-all;
            "
          >{{ pixCopyPaste }}</pre>
        </div>

        <details>
          <summary class="label" style="cursor: pointer">{{ t('orderDetail.rawPayload') }}</summary>
          <pre
            class="mono"
            style="
              margin: 12px 0 0;
              padding: 16px;
              background: var(--color-surface2);
              border: 1px solid var(--color-hairline);
              border-radius: var(--radius-control);
              font-size: 12px;
              overflow-x: auto;
            "
          >{{ JSON.stringify(order.payment_payload, null, 2) }}</pre>
        </details>
      </section>

      <div class="col-12 cross">+ + + + + + + + + + + +</div>
    </div>
  </div>
</template>
