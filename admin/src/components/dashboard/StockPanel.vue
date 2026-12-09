<script setup lang="ts">
import { formatCents, type StockRow, type StoreHealth } from '../../lib/api'
import { t } from '../../lib/i18n'

defineProps<{ health: StoreHealth }>()
const lasts = (r: StockRow) => (r.available <= 0 ? t('dash.soldOut') : r.days_left === null ? '—' : t('dash.daysLeft', { n: r.days_left }))
</script>

<template>
  <div class="bento">
    <section class="card col-12">
      <div class="card__head"><span>{{ t('dash.restock') }}</span><span lang="ja" aria-hidden="true">在庫</span></div>
      <p v-if="!health.restock.length" class="muted">{{ t('dash.restockEmpty') }}</p>
      <div v-else style="overflow-x: auto">
        <table class="table">
          <thead>
            <tr><th>{{ t('dash.item') }}</th><th class="num">{{ t('dash.available') }}</th><th class="num">{{ t('dash.sold30') }}</th><th class="num">{{ t('dash.lasts') }}</th></tr>
          </thead>
          <tbody>
            <tr v-for="r in health.restock" :key="r.sku">
              <td><router-link :to="`/products/${r.product_id}`" style="color: inherit">{{ r.name }}</router-link><div class="mono muted" style="font-size: 12px">{{ r.sku }}</div></td>
              <td class="num">{{ r.available }}</td>
              <td class="num">{{ r.sold_30d }}</td>
              <td class="num"><span :class="{ 'tag tag--primary': r.available <= 0 }">{{ lasts(r) }}</span></td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>

    <section class="card col-8">
      <div class="card__head"><span>{{ t('dash.idle') }}</span></div>
      <p v-if="!health.idle.length" class="muted">{{ t('dash.idleEmpty') }}</p>
      <ul v-else class="list">
        <li v-for="r in health.idle" :key="r.sku">
          <router-link :to="`/products/${r.product_id}`" style="color: inherit">{{ r.name }}</router-link>
          <span class="mono">{{ t('dash.units', { n: r.available }) }}</span>
        </li>
      </ul>
    </section>

    <section class="card col-4">
      <div class="card__head"><span>{{ t('dash.stockCost') }}</span></div>
      <div class="num-xl" style="font-size: clamp(26px, 2.6vw, 40px)">{{ formatCents(health.stock_cost_cents) }}</div>
      <p class="muted" style="font-size: 13px">{{ t('dash.stockCostHint') }}</p>
    </section>
  </div>
</template>
