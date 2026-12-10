<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { apiRequest, formatCents, type CustomerSummary, type Paginated } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import type { SortOrder } from '../lib/orderStatus'
import { downloadCsv, fetchAll, money } from '../lib/csv'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import SortTh from '../components/SortTh.vue'
import PagerBar from '../components/PagerBar.vue'

const PER_PAGE = 25

const customers = ref<CustomerSummary[]>([])
const total = ref(0)
const page = ref(1)
const search = ref('')
const sort = ref('created_at')
const order = ref<SortOrder>('desc')
const loading = ref(true)
const { error, feedback, showError, showSuccess, clear } = useFeedback()

let seq = 0
let debounce: ReturnType<typeof setTimeout> | null = null

function filters(): URLSearchParams {
  const qs = new URLSearchParams({ sort: sort.value, order: order.value })
  if (search.value.trim()) qs.set('search', search.value.trim())
  return qs
}

const exporting = ref(false)
async function exportCsv() {
  exporting.value = true
  clear()
  try {
    const all = await fetchAll<CustomerSummary>('/api/v1/admin/customers', filters())
    downloadCsv(
      'customers',
      ['csv.name', 'csv.email', 'csv.document', 'csv.phone', 'csv.active', 'csv.orders', 'csv.spent', 'csv.since', 'csv.externalId'].map((k) => t(k)),
      all.map((c) => [
        c.name,
        c.email,
        c.document,
        c.phone,
        t(c.is_active ? 'csv.yes' : 'csv.no'),
        c.orders_count,
        money(c.total_spent_cents),
        formatDateTime(c.created_at),
        c.external_id,
      ]),
    )
  } catch (err) {
    showError(err)
  } finally {
    exporting.value = false
  }
}

async function loadCustomers() {
  const mine = ++seq
  loading.value = true
  try {
    const qs = filters()
    qs.set('per_page', String(PER_PAGE))
    qs.set('page', String(page.value))
    const res = await apiRequest<Paginated<CustomerSummary>>(`/api/v1/admin/customers?${qs}`)
    if (mine !== seq) return
    customers.value = res.items
    total.value = res.total
  } catch (err) {
    if (mine === seq) showError(err)
  } finally {
    if (mine === seq) loading.value = false
  }
}

function toggleSort(column: string) {
  if (sort.value === column) {
    order.value = order.value === 'asc' ? 'desc' : 'asc'
  } else {
    sort.value = column
    order.value = column === 'name' || column === 'email' ? 'asc' : 'desc'
  }
  page.value = 1
  loadCustomers()
}

function changePage(p: number) {
  page.value = p
  loadCustomers()
}

watch(search, () => {
  if (debounce) clearTimeout(debounce)
  debounce = setTimeout(() => {
    page.value = 1
    loadCustomers()
  }, 300)
})

async function toggleActive(c: CustomerSummary) {
  clear()
  try {
    await apiRequest(`/api/v1/admin/customers/${c.id}/toggle`, {
      method: 'PATCH',
      body: JSON.stringify({ is_active: !c.is_active }),
    })
    showSuccess(t(c.is_active ? 'customers.deactivated' : 'customers.activated', { name: c.name }))
    await loadCustomers()
  } catch (err) {
    showError(err)
  }
}

onMounted(loadCustomers)
onBeforeUnmount(() => {
  if (debounce) clearTimeout(debounce)
})
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('customers.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('nav.customers') }}</h1>
      </div>
      <div class="ob-row" style="align-items: center">
        <span class="label mono">{{ total }} {{ t('common.records') }}</span>
        <button type="button" class="btn btn--sm" :disabled="exporting || !total" @click="exportCsv">{{ t('common.exportCsv') }}</button>
      </div>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <section class="card">
      <div class="cus-tools">
        <input
          v-model="search"
          type="search"
          class="field"
          :placeholder="t('customers.search')"
          :aria-label="t('customers.search')"
        />
      </div>

      <div v-if="loading && customers.length === 0" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>

      <div v-else-if="customers.length === 0" class="ob-ma">
        <span class="label">{{ t('customers.empty') }}</span>
      </div>

      <div v-else class="cus-scroll" :aria-busy="loading">
        <table class="table">
          <thead>
            <tr>
              <SortTh :label="t('customers.colName')" column="name" :sort="sort" :order="order" @sort="toggleSort" />
              <SortTh :label="t('customers.colEmail')" column="email" :sort="sort" :order="order" @sort="toggleSort" />
              <th>{{ t('customers.colDocument') }}</th>
              <th>{{ t('customers.colPhone') }}</th>
              <SortTh :label="t('customers.colOrders')" column="orders_count" :sort="sort" :order="order" num @sort="toggleSort" />
              <SortTh :label="t('customers.colSpent')" column="total_spent_cents" :sort="sort" :order="order" num @sort="toggleSort" />
              <SortTh :label="t('customers.colCreated')" column="created_at" :sort="sort" :order="order" @sort="toggleSort" />
              <th>{{ t('common.active') }}</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="c in customers" :key="c.id">
              <td>
                <router-link :to="`/customers/${c.id}`" class="cus-link">{{ c.name }}</router-link>
                <div v-if="c.external_id" class="mono muted cus-small">{{ c.external_id }}</div>
              </td>
              <td class="mono muted cus-small">{{ c.email }}</td>
              <td class="mono muted cus-small">{{ c.document || '—' }}</td>
              <td class="mono muted cus-small">{{ c.phone || '—' }}</td>
              <td class="num">{{ c.orders_count }}</td>
              <td class="num">{{ formatCents(c.total_spent_cents) }}</td>
              <td class="mono muted cus-small">{{ formatDateTime(c.created_at) }}</td>
              <td>
                <button
                  type="button"
                  class="toggle"
                  role="switch"
                  :aria-checked="c.is_active"
                  :aria-label="t('customers.toggleActive', { name: c.name })"
                  @click="toggleActive(c)"
                ></button>
              </td>
              <td class="num">
                <router-link :to="`/customers/${c.id}`" class="btn btn--sm">{{ t('customers.view') }}</router-link>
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
.cus-tools { margin-bottom: 12px; }
.cus-tools .field { max-width: 320px; }
.cus-scroll { overflow-x: auto; }
.cus-link { color: var(--color-white); text-decoration: none; }
.cus-link:hover { color: var(--color-primary); }
.cus-small { font-size: 12px; }
.table th.num, .table td.num { padding-right: 28px; white-space: nowrap; }
@media (max-width: 640px) { .cus-tools .field { max-width: none; } }
</style>
