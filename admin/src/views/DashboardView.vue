<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  apiRequest,
  formatCents,
  type DashboardStats,
  type OrderDetail,
  type Paginated,
  type SecurityStatus,
} from '../lib/api'
import { statusLabel, t } from '../lib/i18n'
import FeedbackBar from '../components/FeedbackBar.vue'
import NavIcon, { type NavIconName } from '../components/NavIcon.vue'
import { awaitingCount, refreshAwaitingCount } from '../composables/useInbox'
import { health, refreshAlerts } from '../composables/useAlerts'
import SalesPanel from '../components/dashboard/SalesPanel.vue'
import StockPanel from '../components/dashboard/StockPanel.vue'

const tab = ref<'today' | 'sales' | 'stock'>('today')
const TABS = ['today', 'sales', 'stock'] as const
const route = useRoute()
const router = useRouter()
// The bell sends here to show what has to be restocked.
watch(
  () => route.query.tab,
  (value) => {
    if (value !== 'stock') return
    tab.value = 'stock'
    // Cleared so the same link works again after changing tabs.
    router.replace({ query: {} })
  },
  { immediate: true },
)
const stats = ref<DashboardStats | null>(null)
const recentOrders = ref<OrderDetail[]>([])
const loading = ref(true)
const error = ref('')
const orderCounts = ref<Record<string, number> | null>(null)
const unprotected = ref(false)
const openReturns = ref(0)

const pending = computed(() => {
  if (!stats.value) return []
  const counts = orderCounts.value ?? {}
  const list: { key: string; icon: NavIconName; count: number; to: string }[] = [
    { key: 'dash.todoMessages', icon: 'messages', count: awaitingCount.value, to: '/messages' },
    { key: 'dash.todoReturns', icon: 'returns', count: openReturns.value, to: '/returns' },
    { key: 'dash.todoPaid', icon: 'orders', count: counts.paid ?? 0, to: '/orders?status=paid' },
    { key: 'dash.todoProcessing', icon: 'products', count: counts.processing ?? 0, to: '/orders?status=processing' },
    { key: 'dash.todoPayment', icon: 'discounts', count: counts.pending_payment ?? 0, to: '/orders?status=pending_payment' },
  ]
  if (unprotected.value) {
    list.unshift({ key: 'dash.todoSecurity', icon: 'security', count: 1, to: '/security' })
  }
  return list.filter((item) => item.count > 0)
})

onMounted(async () => {
  refreshAwaitingCount()
  apiRequest<unknown[]>('/api/v1/admin/returns?status=requested')
    .then((list) => (openReturns.value = list.length))
    .catch(() => {})
  apiRequest<SecurityStatus>('/api/v1/admin/auth/security')
    .then((status) => (unprotected.value = status.production && !status.code_required))
    .catch(() => {})
  refreshAlerts(true)
  apiRequest<Record<string, number>>('/api/v1/admin/orders/counts')
    .then((counts) => (orderCounts.value = counts))
    .catch(() => {})
  try {
    const [dash, orders] = await Promise.all([
      apiRequest<DashboardStats>('/api/v1/admin/dashboard'),
      apiRequest<Paginated<OrderDetail>>('/api/v1/admin/orders?per_page=6'),
    ])
    stats.value = dash
    recentOrders.value = orders.items
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
})
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('dash.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('dash.title') }}</h1>
      </div>
      <div class="ob-row">
        <span class="status status--on">{{ t('dash.coreOnline') }}</span>
        <router-link to="/products" class="btn btn--primary">{{ t('dash.newProduct') }}</router-link>
      </div>
    </header>

    <div v-if="loading" class="card">
      <div class="card__head"><span>{{ t('common.loading') }}</span><span>...</span></div>
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <FeedbackBar v-else-if="error" :error="error" />

    <template v-else-if="stats">
      <div class="tabs" role="tablist">
        <button v-for="name in TABS" :key="name" type="button" role="tab" class="tab" :aria-selected="tab === name" @click="tab = name">
          {{ t(`dash.tab.${name}`) }}<template v-if="name === 'stock' && health?.restock.length"> · {{ health.restock.length }}</template>
        </button>
      </div>

      <SalesPanel v-if="tab === 'sales'" />
      <template v-else-if="tab === 'stock'">
        <StockPanel v-if="health" :health="health" />
        <div v-else class="card"><div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div></div>
      </template>

      <div v-else class="bento">
        <section class="card col-12">
          <div class="card__head"><span>{{ t('dash.todo') }}</span></div>
          <p v-if="!pending.length" class="muted">{{ t('dash.todoEmpty') }}</p>
          <div v-else class="todo-grid">
            <router-link v-for="item in pending" :key="item.key" :to="item.to" class="todo">
              <NavIcon :name="item.icon" />
              <strong class="mono">{{ item.count }}</strong>
              <span>{{ t(item.key) }}</span>
            </router-link>
          </div>
        </section>

        <section class="card col-12">
          <div class="card__head">
            <span>{{ t('dash.recentOrders') }}</span>
            <router-link to="/orders" class="label" style="text-decoration: none; color: var(--color-white)">
              {{ t('dash.viewAll') }}
            </router-link>
          </div>

          <p v-if="recentOrders.length === 0" class="muted">{{ t('dash.noOrders') }}</p>

          <div v-else style="overflow-x: auto">
          <table class="table">
            <thead>
              <tr>
                <th>{{ t('dash.colOrder') }}</th>
                <th>{{ t('dash.colStatus') }}</th>
                <th>{{ t('dash.colItems') }}</th>
                <th class="num">{{ t('dash.colTotal') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="order in recentOrders" :key="order.id">
                <td class="mono">
                  <router-link
                    :to="`/orders/${order.id}`"
                    style="color: var(--color-white); text-decoration: none"
                  >
                    {{ order.order_number }}
                  </router-link>
                </td>
                <td>
                  <span class="status" :class="{ 'status--on': order.status === 'paid' || order.status === 'delivered' }">
                    {{ statusLabel(order.status) }}
                  </span>
                </td>
                <td class="muted">{{ order.items.length }}</td>
                <td class="num">{{ formatCents(order.total_cents) }}</td>
              </tr>
            </tbody>
          </table>
          </div>
        </section>
      </div>
    </template>
  </div>
</template>

<style scoped>
.todo-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 200px), 1fr)); gap: 12px; }
.todo { display: grid; grid-template-columns: auto 1fr; align-items: center; gap: 6px 12px; padding: 14px 16px; border: 1px solid var(--color-hairline-strong); border-radius: var(--radius-control); color: var(--color-white); text-decoration: none; }
.todo:hover { border-color: var(--color-primary); }
.todo strong { font-size: 24px; }
.todo span { grid-column: 1 / -1; font-size: 13px; color: var(--color-text-muted); }
</style>
