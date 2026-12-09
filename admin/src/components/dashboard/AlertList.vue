<script setup lang="ts">
import { t } from '../../lib/i18n'
import type { StoreAlert } from '../../lib/api'

defineProps<{ alerts: StoreAlert[] }>()
const emit = defineEmits<{ stock: [] }>()

// Where each warning is solved. Stock ones open the stock tab of this page.
const LINKS: Record<string, string> = {
  paid_waiting: '/orders?status=paid',
  refunds_open: '/orders',
  email_failing: '/email-templates',
  sales_drop: '',
}
</script>

<template>
  <section class="card col-12">
    <div class="card__head"><span>{{ t('dash.alerts') }}</span><span lang="ja" aria-hidden="true">警告</span></div>
    <p v-if="!alerts.length" class="muted" style="margin: 0">{{ t('dash.alertsEmpty') }}</p>
    <ul v-else class="alerts">
      <li v-for="a in alerts" :key="a.kind" :class="{ 'alert--critical': a.severity === 'critical' }">
        <span class="seal" lang="ja" aria-hidden="true">{{ a.severity === 'critical' ? '急' : '注' }}</span>
        <div>
          <strong>{{ t(`dash.alert.${a.kind}`, { n: a.count }) }}</strong>
          <span class="muted">{{ a.examples.length ? a.examples.join(' · ') : t(`dash.alertHint.${a.kind}`) }}</span>
        </div>
        <button v-if="a.kind === 'out_of_stock' || a.kind === 'running_out'" type="button" class="btn btn--sm" @click="emit('stock')">{{ t('dash.see') }}</button>
        <router-link v-else-if="LINKS[a.kind]" :to="LINKS[a.kind]!" class="btn btn--sm">{{ t('dash.see') }}</router-link>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.alerts { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
.alerts li { display: grid; grid-template-columns: auto 1fr auto; align-items: center; gap: 16px; padding: 12px 16px; border: 1px solid var(--color-hairline); border-left: 3px solid var(--color-hairline-strong); }
.alerts li div { display: grid; min-width: 0; }
.alerts li .muted { font-size: 13px; overflow-wrap: anywhere; }
.alerts li.alert--critical { border-left-color: var(--color-primary); }
.seal { width: 36px; height: 36px; display: grid; place-items: center; border: 2px solid var(--color-hairline-strong); color: var(--color-text-muted); font: 700 18px/1 var(--font-jp); transform: rotate(-3deg); }
.alert--critical .seal { border-color: var(--color-primary); color: var(--color-primary); background: var(--color-primary-soft); }
</style>
