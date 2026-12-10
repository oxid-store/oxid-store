<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { apiRequest, formatCents, type SalesReport } from '../../lib/api'
import { currentLocale, t } from '../../lib/i18n'
import FeedbackBar from '../FeedbackBar.vue'

const PERIODS = [7, 30, 90]
const days = ref(30)
const report = ref<SalesReport | null>(null)
const error = ref('')
const active = ref<number | null>(null)
const asTable = ref(false)
let request = 0

async function load() {
  const id = ++request
  error.value = ''
  try {
    const data = await apiRequest<SalesReport>(
      `/api/v1/admin/dashboard/sales?days=${days.value}&tz_offset=${-new Date().getTimezoneOffset()}`,
    )
    if (id === request) report.value = data
  } catch (err) {
    if (id === request) error.value = err instanceof Error ? err.message : 'Error'
  }
}
watch(days, load)
onMounted(load)

const rate = (paid: number, all: number) => (all ? Math.round((paid / all) * 100) : 0)

const tiles = computed(() => {
  const r = report.value
  if (!r) return []
  const { current: now, previous: was } = r
  return [
    { key: 'dash.net', value: formatCents(now.net_revenue_cents), now: now.net_revenue_cents, was: was.net_revenue_cents },
    { key: 'dash.paidCount', value: String(now.paid_orders), now: now.paid_orders, was: was.paid_orders },
    { key: 'dash.ticket', value: formatCents(now.average_ticket_cents), now: now.average_ticket_cents, was: was.average_ticket_cents },
    { key: 'dash.paidRate', value: `${rate(now.paid_orders, now.orders)}%`, now: rate(now.paid_orders, now.orders), was: rate(was.paid_orders, was.orders) },
  ]
})

/** Change against the period before; without a base there is nothing to compare. */
function change(now: number, was: number): string {
  if (!was) return t('dash.noBase')
  const pct = Math.round(((now - was) / Math.abs(was)) * 100)
  return `${pct > 0 ? '▲' : pct < 0 ? '▼' : '='} ${Math.abs(pct)}%`
}

const peak = computed(() => Math.max(1, ...(report.value?.daily.map((d) => d.revenue_cents) ?? [])))
const shortDate = (iso: string) => new Date(`${iso}T00:00:00`).toLocaleDateString(currentLocale.value, { day: '2-digit', month: '2-digit' })
const shown = computed(() => (active.value === null ? null : report.value?.daily[active.value] ?? null))
const method = (name: string) => ({ pix: 'Pix', boleto: 'Boleto', credit_card: t('dash.card') })[name] ?? (name || '—')
</script>

<template>
  <div class="bento">
    <div class="col-12 ob-row" role="group" :aria-label="t('dash.period')">
      <button v-for="p in PERIODS" :key="p" type="button" class="btn btn--sm" :class="{ 'btn--primary': days === p }" :aria-pressed="days === p" @click="days = p">
        {{ t('dash.lastDays', { n: p }) }}
      </button>
    </div>

    <FeedbackBar v-if="error" class="col-12" :error="error" />
    <div v-else-if="!report" class="card col-12"><div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div></div>

    <template v-else>
      <section v-for="tile in tiles" :key="tile.key" class="card col-3">
        <div class="label">{{ t(tile.key) }}</div>
        <div class="tile">{{ tile.value }}</div>
        <div class="mono muted" style="font-size: 12px">{{ change(tile.now, tile.was) }} {{ t('dash.vsBefore') }}</div>
      </section>

      <section class="card col-12">
        <div class="card__head">
          <span>{{ t('dash.perDay') }}</span>
          <button type="button" class="btn btn--sm btn--ghost" :aria-pressed="asTable" @click="asTable = !asTable">
            {{ asTable ? t('dash.asChart') : t('dash.asTable') }}
          </button>
        </div>

        <div v-if="asTable" class="scroll">
          <table class="table">
            <thead><tr><th>{{ t('dash.day') }}</th><th class="num">{{ t('dash.paidCount') }}</th><th class="num">{{ t('dash.net') }}</th></tr></thead>
            <tbody>
              <tr v-for="d in report.daily" :key="d.date"><td class="mono">{{ shortDate(d.date) }}</td><td class="num">{{ d.orders }}</td><td class="num">{{ formatCents(d.revenue_cents) }}</td></tr>
            </tbody>
          </table>
        </div>

        <figure v-else class="chart">
          <figcaption class="mono muted" aria-live="polite">
            <template v-if="shown">{{ shortDate(shown.date) }} — {{ formatCents(shown.revenue_cents) }} · {{ t('dash.ordersCount', { n: shown.orders }) }}</template>
            <template v-else>{{ t('dash.peak') }} {{ formatCents(peak === 1 ? 0 : peak) }}</template>
          </figcaption>
          <div class="bars" @mouseleave="active = null">
            <button
              v-for="(d, i) in report.daily"
              :key="d.date"
              type="button"
              class="bar"
              :class="{ 'bar--on': active === i }"
              :aria-label="`${shortDate(d.date)}: ${formatCents(d.revenue_cents)}`"
              @mouseenter="active = i"
              @focus="active = i"
              @blur="active = null"
              @click="active = i"
            >
              <i :style="{ height: `${(Math.max(0, d.revenue_cents) / peak) * 100}%` }"></i>
            </button>
          </div>
          <div class="axis mono muted">
            <span>{{ shortDate(report.daily[0]!.date) }}</span>
            <span>{{ shortDate(report.daily[report.daily.length - 1]!.date) }}</span>
          </div>
        </figure>
        <p v-if="report.current.refunded_cents" class="muted note">{{ t('dash.refunded', { value: formatCents(report.current.refunded_cents) }) }}</p>
      </section>

      <section class="card col-6">
        <div class="card__head"><span>{{ t('dash.topProducts') }}</span></div>
        <p v-if="!report.top_products.length" class="muted">{{ t('dash.noSales') }}</p>
        <ul v-else class="list">
          <li v-for="p in report.top_products" :key="p.name">
            <span>{{ p.name }} <span class="muted mono">× {{ p.quantity }}</span></span>
            <span class="mono">{{ formatCents(p.revenue_cents) }}</span>
          </li>
        </ul>
      </section>

      <section class="card col-6">
        <div class="card__head"><span>{{ t('dash.methods') }}</span></div>
        <p v-if="!report.payment_methods.length" class="muted">{{ t('dash.noSales') }}</p>
        <ul v-else class="list">
          <li v-for="m in report.payment_methods" :key="m.name">
            <span>{{ method(m.name) }} <span class="muted mono">{{ t('dash.ordersCount', { n: m.quantity }) }}</span></span>
            <span class="mono">{{ formatCents(m.revenue_cents) }}</span>
          </li>
        </ul>
        <div class="card__head" style="margin: 28px 0 8px"><span>{{ t('dash.customers') }}</span></div>
        <ul class="list">
          <li><span>{{ t('dash.newCustomers') }}</span><span class="mono">{{ report.new_customers }}</span></li>
          <li><span>{{ t('dash.returningCustomers') }}</span><span class="mono">{{ report.returning_customers }}</span></li>
        </ul>
      </section>

      <section class="card col-12">
        <div class="card__head"><span>{{ t('dash.productMargin') }}</span></div>
        <p v-if="!report.products_margin.length" class="muted">{{ t('dash.marginEmpty') }}</p>
        <div v-else class="scroll">
          <table class="table">
            <thead>
              <tr>
                <th>{{ t('dash.colProduct') }}</th>
                <th class="num">{{ t('dash.colUnits') }}</th>
                <th class="num">{{ t('dash.colRevenue') }}</th>
                <th class="num">{{ t('dash.colCost') }}</th>
                <th class="num">{{ t('dash.colMargin') }}</th>
                <th class="num">%</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="p in report.products_margin" :key="p.product_id">
                <td>{{ p.title }}</td>
                <td class="num">{{ p.units }}</td>
                <td class="num">{{ formatCents(p.revenue_cents) }}</td>
                <td class="num">{{ formatCents(p.cost_cents) }}</td>
                <td class="num">{{ formatCents(p.margin_cents) }}</td>
                <td class="num">{{ p.margin_pct !== null ? `${p.margin_pct.toLocaleString(currentLocale.value, { minimumFractionDigits: 1, maximumFractionDigits: 1 })}%` : '—' }}</td>
              </tr>
            </tbody>
          </table>
        </div>
        <p v-if="report.items_without_cost > 0" class="muted note">
          {{ t('dash.marginWithoutCost', { n: report.items_without_cost }) }}
        </p>
      </section>
    </template>
  </div>
</template>

<style scoped>
.tile { font: 400 clamp(22px, 1.9vw, 34px)/1.1 var(--font-display); letter-spacing: -.03em; margin: 12px 0 8px; white-space: nowrap; }
.chart { margin: 0; display: grid; gap: 10px; }
.chart figcaption { font-size: 13px; }
/* Square bars on one hairline baseline; the whole column is the hit target. */
.bars { display: flex; align-items: stretch; gap: 2px; height: 200px; border-bottom: 1px solid var(--color-hairline-strong); }
.bar { flex: 1; min-width: 0; display: flex; align-items: flex-end; justify-content: center; padding: 0; background: none; border: 0; cursor: pointer; }
.bar i { display: block; width: 100%; max-width: 32px; background: color-mix(in srgb, var(--color-primary) 85%, var(--color-text)); }
.bar--on { background: var(--color-surface2); }
.bar--on i { background: var(--color-text); }
.bar:focus-visible { outline: 1px solid var(--color-primary); }
.axis { display: flex; justify-content: space-between; font-size: 12px; }
.note { margin: 12px 0 0; font-size: 13px; }
.scroll { max-height: 320px; overflow: auto; }
@media (max-width: 1024px) and (min-width: 560px) { .bento > .col-3 { grid-column: span 6; } }
</style>
