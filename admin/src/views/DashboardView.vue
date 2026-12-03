<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import {
  apiRequest,
  formatCents,
  type DashboardStats,
  type OrderDetail,
  type Paginated,
} from '../lib/api'
import { statusLabel, t } from '../lib/i18n'
import FeedbackBar from '../components/FeedbackBar.vue'

const stats = ref<DashboardStats | null>(null)
const recentOrders = ref<OrderDetail[]>([])
const loading = ref(true)
const error = ref('')

const paidRatio = computed(() => {
  if (!stats.value || stats.value.total_orders === 0) return 0
  return Math.round((stats.value.paid_orders / stats.value.total_orders) * 100)
})

onMounted(async () => {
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

    <div v-else-if="stats" class="bento">
      <section class="card card--lift col-6">
        <div class="card__head"><span>{{ t('dash.paidRevenue') }}</span></div>
        <div class="num-xl">{{ formatCents(stats.paid_revenue_cents) }}</div>
        <p class="muted" style="margin: 12px 0 18px">
          {{ t('dash.confirmedRate', { count: stats.paid_orders, rate: paidRatio }) }}
        </p>
        <div class="progress"><i :style="{ width: `${paidRatio}%` }"></i></div>
      </section>

      <section class="card card--lift col-6">
        <div class="card__head"><span>{{ t('dash.orders') }}</span></div>
        <div class="num-xl">{{ stats.total_orders }}</div>
        <ul class="list" style="margin-top: 16px">
          <li>
            <span>{{ t('dash.confirmed') }}</span>
            <span class="status status--on">{{ stats.paid_orders }}</span>
          </li>
          <li>
            <span>{{ t('dash.pendingPayment') }}</span>
            <span class="status">{{ stats.pending_payment_orders }}</span>
          </li>
        </ul>
      </section>

      <section class="card card--lift col-4">
        <div class="card__head"><span>{{ t('dash.catalogStock') }}</span></div>
        <ul class="list">
          <li>
            <span>{{ t('dash.totalProducts') }}</span>
            <span class="mono">{{ stats.total_products }}</span>
          </li>
          <li>
            <span>{{ t('dash.activeProducts') }}</span>
            <span class="status status--on">{{ stats.active_products }}</span>
          </li>
          <li>
            <span>{{ t('dash.lowStock') }}</span>
            <router-link
              to="/products"
              class="tag"
              :class="{ 'tag--primary': stats.low_stock_variants > 0 }"
              style="text-decoration: none"
              :aria-label="t('dash.lowStockLink', { count: stats.low_stock_variants })"
            >
              {{ stats.low_stock_variants }}
            </router-link>
          </li>
        </ul>
      </section>

      <section class="card col-8">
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
  </div>
</template>
