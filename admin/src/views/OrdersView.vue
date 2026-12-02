<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, formatCents, type OrderDetail, type Paginated } from '../lib/api'
import { formatDateTime, statusLabel, t } from '../lib/i18n'

const orders = ref<OrderDetail[]>([])
const statusFilter = ref('')
const loading = ref(true)
const error = ref('')
const feedback = ref('')

const statuses = ['pending_payment', 'paid', 'processing', 'shipped', 'delivered', 'canceled']

async function loadOrders() {
  loading.value = true
  error.value = ''
  try {
    const qs = statusFilter.value ? `?status=${statusFilter.value}&per_page=50` : '?per_page=50'
    const res = await apiRequest<Paginated<OrderDetail>>(`/api/v1/admin/orders${qs}`)
    orders.value = res.items
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
}

function selectTab(status: string) {
  statusFilter.value = status
  loadOrders()
}

async function changeStatus(orderId: string, status: string) {
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest(`/api/v1/admin/orders/${orderId}/status`, {
      method: 'PATCH',
      body: JSON.stringify({ status }),
    })
    feedback.value = t('orders.statusUpdated', { status: statusLabel(status) })
    await loadOrders()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

onMounted(loadOrders)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('orders.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('orders.title') }}</h1>
      </div>
      <span class="label mono">{{ orders.length }} {{ t('common.records') }}</span>
    </header>

    <div class="tabs" role="tablist">
      <button type="button" class="tab" :aria-selected="statusFilter === ''" @click="selectTab('')">
        {{ t('common.all') }}
      </button>
      <button
        v-for="s in statuses"
        :key="s"
        type="button"
        class="tab"
        :aria-selected="statusFilter === s"
        @click="selectTab(s)"
      >
        {{ statusLabel(s) }}
      </button>
    </div>

    <div v-if="error" class="toast">
      <span class="toast__key">{{ t('common.error') }}</span>
      <span>{{ error }}</span>
    </div>
    <div v-if="feedback" class="toast">
      <span class="toast__key">{{ t('common.sync') }}</span>
      <span>{{ feedback }}</span>
    </div>

    <div v-if="loading" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <section v-else-if="orders.length === 0" class="card ob-ma">
      <span class="label">{{ t('orders.emptyTitle') }}</span>
      <span class="muted">{{ t('orders.emptyDesc') }}</span>
    </section>

    <template v-else>
      <section v-for="order in orders" :key="order.id" class="card">
        <div class="card__head">
          <div class="ob-row">
            <router-link
              :to="`/orders/${order.id}`"
              class="mono"
              style="color: var(--color-white); text-decoration: none"
            >
              {{ order.order_number }}
            </router-link>
            <span class="status" :class="{ 'status--on': order.status === 'paid' || order.status === 'delivered' }">
              {{ statusLabel(order.status) }}
            </span>
            <span class="muted" style="font-size: 12px">{{ formatDateTime(order.created_at) }}</span>
          </div>

          <div class="ob-row">
            <span class="mono" style="color: var(--color-white); font-size: 16px">
              {{ formatCents(order.total_cents) }}
            </span>
            <select
              :value="order.status"
              class="field"
              style="width: auto; height: 36px; font-size: 13px"
              @change="changeStatus(order.id, ($event.target as HTMLSelectElement).value)"
            >
              <option v-for="s in statuses" :key="s" :value="s">{{ statusLabel(s) }}</option>
            </select>
            <router-link :to="`/orders/${order.id}`" class="btn btn--sm">
              {{ t('orders.detailsBtn') }}
            </router-link>
          </div>
        </div>

        <div class="label" style="margin-bottom: 14px">
          GATEWAY: {{ order.payment_plugin_id || '—' }} · EXTERNAL: {{ order.payment_external_id || '—' }}
        </div>

        <ul class="list">
          <li v-for="item in order.items" :key="item.id">
            <div>
              <span>{{ item.quantity }}× {{ item.title_snapshot }}</span>
              <span class="tag" style="margin-left: 10px">{{ item.sku_snapshot }}</span>
            </div>
            <span class="mono">{{ formatCents(item.unit_price_cents * item.quantity) }}</span>
          </li>
        </ul>
      </section>
    </template>

    <div class="cross">+ + + + + + + + + + + +</div>
  </div>
</template>
