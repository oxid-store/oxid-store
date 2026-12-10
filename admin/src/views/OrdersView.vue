<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { apiRequest, formatCents, type Paginated } from '../lib/api'
import { formatDateTime, statusLabel, t } from '../lib/i18n'
import { confirmStatusChange, orderCustomer, ORDER_STATUSES, SETTABLE_STATUSES, type AdminOrder, type SortOrder } from '../lib/orderStatus'
import { downloadCsv, fetchAll, money } from '../lib/csv'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import SortTh from '../components/SortTh.vue'
import PagerBar from '../components/PagerBar.vue'

const PER_PAGE = 20

const orders = ref<AdminOrder[]>([])
const counts = ref<Record<string, number>>({})
const total = ref(0)
const page = ref(1)
const route = useRoute()
const statusFilter = ref(String(route.query.status ?? ''))
const search = ref('')
const awaitingOnly = ref(false)
const sort = ref('created_at')
const order = ref<SortOrder>('desc')
const loading = ref(true)
const { error, feedback, showError, showSuccess, clear } = useFeedback()

let seq = 0
let debounce: ReturnType<typeof setTimeout> | null = null

function filters(): URLSearchParams {
  const qs = new URLSearchParams({ sort: sort.value, order: order.value })
  if (statusFilter.value) qs.set('status', statusFilter.value)
  if (awaitingOnly.value) qs.set('awaiting_reply', 'true')
  if (search.value.trim()) qs.set('search', search.value.trim())
  return qs
}

const exporting = ref(false)
async function exportCsv() {
  exporting.value = true
  clear()
  try {
    const all = await fetchAll<AdminOrder>('/api/v1/admin/orders', filters())
    downloadCsv(
      'orders',
      ['orders.colNumber', 'orders.colDate', 'orders.colStatus', 'orders.colCustomer', 'csv.email', 'csv.items', 'csv.subtotal', 'csv.shipping', 'csv.discount', 'orders.colTotal', 'csv.externalId'].map((k) => t(k)),
      all.map((o) => [
        o.order_number,
        formatDateTime(o.created_at),
        statusLabel(o.status),
        orderCustomer(o).name,
        orderCustomer(o).email,
        o.items.map((i) => `${i.quantity}x ${i.title_snapshot}`).join(' | '),
        money(o.subtotal_cents),
        money(o.shipping_cents),
        money(o.discount_cents),
        money(o.total_cents),
        o.external_id,
      ]),
    )
  } catch (err) {
    showError(err)
  } finally {
    exporting.value = false
  }
}

async function loadOrders() {
  const mine = ++seq
  loading.value = true
  try {
    const qs = filters()
    qs.set('per_page', String(PER_PAGE))
    qs.set('page', String(page.value))
    const res = await apiRequest<Paginated<AdminOrder>>(`/api/v1/admin/orders?${qs}`)
    if (mine !== seq) return
    orders.value = res.items
    total.value = res.total
  } catch (err) {
    if (mine === seq) showError(err)
  } finally {
    if (mine === seq) loading.value = false
  }
}

async function loadCounts() {
  try {
    counts.value = await apiRequest<Record<string, number>>('/api/v1/admin/orders/counts')
  } catch {
    // counts are decoration; the list still works without them
  }
}

function selectTab(status: string) {
  statusFilter.value = status
  page.value = 1
  loadOrders()
}

function toggleAwaiting() {
  awaitingOnly.value = !awaitingOnly.value
  page.value = 1
  loadOrders()
}

function toggleSort(column: string) {
  if (sort.value === column) {
    order.value = order.value === 'asc' ? 'desc' : 'asc'
  } else {
    sort.value = column
    order.value = column === 'created_at' || column === 'total_cents' ? 'desc' : 'asc'
  }
  page.value = 1
  loadOrders()
}

function changePage(p: number) {
  page.value = p
  loadOrders()
}

watch(search, () => {
  if (debounce) clearTimeout(debounce)
  debounce = setTimeout(() => {
    page.value = 1
    loadOrders()
  }, 300)
})

async function changeStatus(row: AdminOrder, event: Event) {
  const select = event.target as HTMLSelectElement
  const status = select.value
  if (!(await confirmStatusChange(row.status, status))) {
    select.value = row.status
    return
  }
  clear()
  try {
    await apiRequest(`/api/v1/admin/orders/${row.id}/status`, {
      method: 'PATCH',
      body: JSON.stringify({ status }),
    })
    showSuccess(t('orders.statusUpdated', { status: statusLabel(status) }))
    await Promise.all([loadOrders(), loadCounts()])
  } catch (err) {
    select.value = row.status
    showError(err)
  }
}

onMounted(() => {
  loadOrders()
  loadCounts()
})
onBeforeUnmount(() => {
  if (debounce) clearTimeout(debounce)
})
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('orders.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('orders.title') }}</h1>
      </div>
      <div class="ob-row" style="align-items: center">
        <span class="label mono">{{ total }} {{ t('common.records') }}</span>
        <button type="button" class="btn btn--sm" :disabled="exporting || !total" @click="exportCsv">{{ t('common.exportCsv') }}</button>
      </div>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <section class="card">
      <div class="ord-tools">
        <div class="tabs" role="tablist">
          <button type="button" role="tab" class="tab" :aria-selected="statusFilter === ''" @click="selectTab('')">
            {{ t('common.all') }}<template v-if="counts.all !== undefined"> ({{ counts.all }})</template>
          </button>
          <button
            v-for="s in ORDER_STATUSES"
            :key="s"
            type="button"
            role="tab"
            class="tab"
            :aria-selected="statusFilter === s"
            @click="selectTab(s)"
          >
            {{ statusLabel(s) }}<template v-if="counts[s] !== undefined"> ({{ counts[s] }})</template>
          </button>
        </div>
        <button type="button" class="btn btn--sm" :aria-pressed="awaitingOnly" @click="toggleAwaiting">
          {{ awaitingOnly ? '✓ ' : '' }}{{ t('orders.awaitingOnly') }}
        </button>
        <input
          v-model="search"
          type="search"
          class="field"
          :placeholder="t('orders.search')"
          :aria-label="t('orders.search')"
        />
      </div>

      <div v-if="loading && orders.length === 0" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>

      <div v-else-if="orders.length === 0" class="ob-ma">
        <span class="label">{{ t('orders.emptyTitle') }}</span>
        <span class="muted">{{ t('orders.emptyDesc') }}</span>
      </div>

      <div v-else class="ord-scroll" :aria-busy="loading">
        <table class="table">
          <thead>
            <tr>
              <SortTh :label="t('orders.colNumber')" column="order_number" :sort="sort" :order="order" @sort="toggleSort" />
              <SortTh :label="t('orders.colDate')" column="created_at" :sort="sort" :order="order" @sort="toggleSort" />
              <th>{{ t('orders.colCustomer') }}</th>
              <th class="num">{{ t('dash.colItems') }}</th>
              <SortTh :label="t('orders.colTotal')" column="total_cents" :sort="sort" :order="order" num @sort="toggleSort" />
              <SortTh :label="t('orders.colStatus')" column="status" :sort="sort" :order="order" @sort="toggleSort" />
              <th></th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="row in orders" :key="row.id">
              <td class="mono">
                <router-link :to="`/orders/${row.id}`" class="ord-link">{{ row.order_number }}</router-link>
                <span v-if="row.awaiting_reply" class="tag tag--primary" style="margin-left: 8px">
                  {{ t('messages.awaiting') }}
                </span>
                <div v-if="row.external_id" class="muted mono ord-sub">{{ row.external_id }}</div>
              </td>
              <td class="mono muted ord-date">{{ formatDateTime(row.created_at) }}</td>
              <td>
                <template v-if="orderCustomer(row).name || orderCustomer(row).email">
                  <div>{{ orderCustomer(row).name || orderCustomer(row).email }}</div>
                  <div v-if="orderCustomer(row).name && orderCustomer(row).email" class="muted mono ord-sub">
                    {{ orderCustomer(row).email }}
                  </div>
                </template>
                <span v-else class="muted">{{ t('orderDetail.guest') }}</span>
              </td>
              <td class="num">{{ row.items.reduce((n, i) => n + i.quantity, 0) }}</td>
              <td class="num">{{ formatCents(row.total_cents) }}</td>
              <td>
                <select
                  :value="row.status"
                  class="field ord-status"
                  :aria-label="t('orders.changeStatus', { order: row.order_number })"
                  @change="changeStatus(row, $event)"
                >
                  <option v-for="s in row.status === 'returned' ? ORDER_STATUSES : SETTABLE_STATUSES" :key="s" :value="s">{{ statusLabel(s) }}</option>
                </select>
              </td>
              <td>
                <div class="ord-actions">
                  <router-link :to="`/orders/${row.id}`" class="btn btn--sm" :title="t('orders.detailsBtn')" :aria-label="`${t('orders.detailsBtn')} ${row.order_number}`">→</router-link>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <PagerBar :page="page" :per-page="PER_PAGE" :total="total" @update:page="changePage" />
    </section>
  </div>
</template>

<style scoped>
/* Tight cells so every column fits beside the menu on a laptop. */
.ord-scroll .table th, .ord-scroll .table td { padding-left: 8px; padding-right: 8px; }
.ord-scroll .table select { width: 168px; min-width: 0; padding: 0 28px 0 10px; font-size: 13px; }
.ord-scroll .table td.ord-date { white-space: normal; min-width: 11ch; }
.ord-tools { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 16px; margin-bottom: 12px; }
.ord-tools .field { max-width: 320px; }
.ord-scroll { overflow-x: auto; }
.ord-link { color: var(--color-white); text-decoration: none; }
.ord-link:hover { color: var(--color-primary); }
.ord-date { font-size: 12px; white-space: nowrap; }
.ord-sub { font-size: 12px; margin-top: 2px; }
.ord-status { width: auto; height: 36px; font-size: 13px; }
.ord-actions { display: flex; justify-content: flex-end; }
.table th.num, .table td.num { padding-right: 28px; white-space: nowrap; }
@media (max-width: 640px) { .ord-tools .field { max-width: none; width: 100%; } }
</style>
