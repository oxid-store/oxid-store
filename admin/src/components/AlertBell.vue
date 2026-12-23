<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import NavIcon from './NavIcon.vue'
import { dismissAlert, health, refreshAlerts } from '../composables/useAlerts'
import { isOwner, type StoreAlert } from '../lib/api'
import { t } from '../lib/i18n'

const route = useRoute()
const router = useRouter()
const open = ref(false)
const error = ref('')
const bell = ref<HTMLButtonElement | null>(null)
const closer = ref<HTMLButtonElement | null>(null)

const alerts = computed(() => health.value?.alerts ?? [])
const urgent = computed(() => alerts.value.some((a) => a.severity === 'critical'))

// Where each warning is solved.
const LINKS: Record<string, string> = {
  out_of_stock: '/?tab=stock',
  running_out: '/?tab=stock',
  paid_waiting: '/orders?status=paid',
  refunds_open: '/orders',
  email_failing: '/security',
  license_keys_out: '/products',
}
const link = (kind: string) => {
  const to = LINKS[kind]
  return to && (isOwner.value || !router.resolve(to).meta.owner) ? to : ''
}

async function show() {
  open.value = true
  error.value = ''
  refreshAlerts(true)
  await nextTick()
  closer.value?.focus()
}

function close() {
  open.value = false
  bell.value?.focus()
}

async function dismiss(alert: StoreAlert) {
  error.value = ''
  try {
    await dismissAlert(alert)
    closer.value?.focus()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

watch(() => route.fullPath, () => (open.value = false))
</script>

<template>
  <button ref="bell" type="button" class="bell" :aria-label="t('dash.alertsOpen', { n: alerts.length })" aria-haspopup="dialog" :aria-expanded="open" @click="show">
    <NavIcon name="bell" />
    <span v-if="alerts.length" class="bell__count" :class="{ 'bell__count--urgent': urgent }">{{ alerts.length }}</span>
  </button>

  <div v-if="open" class="veil" @click.self="close" @keydown.esc="close">
    <section class="sheet" role="dialog" aria-modal="true" aria-labelledby="alerts-title">
      <header class="sheet__head">
        <h2 id="alerts-title" class="display display--sm">{{ t('dash.alerts') }}</h2>
        <span class="muted" lang="ja" aria-hidden="true">警告</span>
        <button ref="closer" type="button" class="btn btn--sm" @click="close">{{ t('dash.close') }}</button>
      </header>

      <p v-if="error" class="help help--error" role="alert">{{ error }}</p>
      <p v-if="!alerts.length" class="muted">{{ t('dash.alertsEmpty') }}</p>
      <ul v-else class="alerts">
        <li v-for="a in alerts" :key="a.kind" :class="{ 'alert--critical': a.severity === 'critical' }">
          <span class="seal" lang="ja" aria-hidden="true">{{ a.severity === 'critical' ? '急' : '注' }}</span>
          <div class="alert__body">
            <strong>{{ t(`dash.alert.${a.kind}`, { n: a.count }) }}</strong>
            <span v-if="!a.examples.length" class="muted">{{ t(`dash.alertHint.${a.kind}`) }}</span>
            <span v-for="(example, i) in a.examples" :key="i" class="muted">{{ example }}</span>
            <div class="ob-row" style="gap: 8px; margin-top: 8px">
              <router-link v-if="link(a.kind)" :to="link(a.kind)" class="btn btn--sm" @click="open = false">{{ t('dash.see') }}</router-link>
              <button type="button" class="btn btn--sm btn--ghost" @click="dismiss(a)">{{ t('dash.dismiss') }}</button>
            </div>
          </div>
        </li>
      </ul>
      <p v-if="alerts.length" class="help">{{ t('dash.dismissHint') }}</p>
    </section>
  </div>
</template>

<style scoped>
.bell { position: fixed; top: 12px; right: 16px; z-index: 30; display: grid; place-items: center; width: 40px; height: 40px; background: var(--color-surface1); border: 1px solid var(--color-hairline-strong); border-radius: var(--radius-control); color: var(--color-text); cursor: pointer; }
.bell:hover { border-color: var(--color-white); }
.bell:focus-visible { outline: 1px solid var(--color-primary); outline-offset: 3px; }
.bell__count { position: absolute; top: -6px; right: -6px; min-width: 20px; padding: 0 5px; border-radius: var(--radius-chip); background: var(--color-surface2); border: 1px solid var(--color-hairline-strong); font: 11px/18px var(--font-mono); text-align: center; }
.bell__count--urgent { background: var(--color-primary); border-color: var(--color-primary); color: var(--color-on-primary); }
.veil { position: fixed; inset: 0; z-index: 50; background: rgba(2, 8, 5, .72); display: flex; justify-content: flex-end; }
.sheet { width: min(440px, 100%); height: 100%; overflow-y: auto; padding: 24px; padding-top: calc(20px + env(safe-area-inset-top)); padding-bottom: calc(20px + env(safe-area-inset-bottom)); display: flex; flex-direction: column; gap: 16px; background: var(--color-surface1); border-left: 3px solid var(--color-primary); animation: slide .22s var(--ease); }
@keyframes slide { from { transform: translateX(100%); } }
@media (prefers-reduced-motion: reduce) { .sheet { animation: none; } }
.sheet__head { display: flex; align-items: center; gap: 12px; }
.sheet__head h2 { margin-right: auto; }
.sheet > p { margin: 0; }
.alerts { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
.alerts li { display: flex; align-items: flex-start; gap: 14px; padding: 14px; border: 1px solid var(--color-hairline); border-left: 3px solid var(--color-hairline-strong); }
.alerts li.alert--critical { border-left-color: var(--color-primary); }
.alert__body { display: grid; gap: 4px; min-width: 0; }
.alert__body .muted { font-size: 13px; overflow-wrap: anywhere; }
.seal { flex: none; width: 36px; height: 36px; display: grid; place-items: center; border: 2px solid var(--color-hairline-strong); color: var(--color-text-muted); font: 700 18px/1 var(--font-jp); transform: rotate(-3deg); }
.alert--critical .seal { border-color: var(--color-primary); color: var(--color-primary); background: var(--color-primary-soft); }
@media (max-width: 768px) {
  .bell {
    top: calc(env(safe-area-inset-top) + 8px);
    right: 12px;
    z-index: 45;
  }
}
</style>
