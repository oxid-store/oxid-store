<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { apiRequest, formatCents, type ProductDetail } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import MoneyInput from '../components/MoneyInput.vue'
import { confirmDanger } from '../lib/confirm'

interface Plan {
  id: string
  name: string
  product_title: string
  price_cents: number
  billing_interval: 'week' | 'month' | 'year'
  is_active: boolean
}
interface Sub {
  id: string
  plan_name: string
  customer_email: string
  status: string
  price_cents: number
  billing_interval: string
  current_period_end: string
  cancel_at_period_end: boolean
  open_order_id: string | null
}

const plans = ref<Plan[]>([])
const subs = ref<Sub[]>([])
const variants = ref<{ id: string; label: string }[]>([])
const status = ref('')
const loading = ref(true)
const { error, feedback, showError, showSuccess, clear } = useFeedback()
const form = reactive({ name: '', variant_id: '', price: null as number | null, interval: 'month' })

const STATUSES = ['pending', 'active', 'past_due', 'paused', 'canceled']
const canSave = computed(() => form.name.trim() && form.variant_id && form.price && form.price > 0)

async function load() {
  try {
    const q = status.value ? `?status=${status.value}` : ''
    ;[plans.value, subs.value] = await Promise.all([
      apiRequest<Plan[]>('/api/v1/admin/subscription-plans'),
      apiRequest<Sub[]>(`/api/v1/admin/subscriptions${q}`),
    ])
  } catch (err) {
    showError(err)
  } finally {
    loading.value = false
  }
}

async function loadVariants() {
  try {
    const page = await apiRequest<{ items: ProductDetail[] }>('/api/v1/admin/products?per_page=100')
    variants.value = page.items
      .filter((p) => p.product_type === 'digital')
      .flatMap((p) => p.variants.map((v) => ({ id: v.id, label: `${p.title} - ${v.title}` })))
  } catch (err) {
    showError(err)
  }
}

async function createPlan() {
  clear()
  try {
    await apiRequest('/api/v1/admin/subscription-plans', {
      method: 'POST',
      body: JSON.stringify({
        name: form.name,
        variant_id: form.variant_id,
        price_cents: form.price,
        billing_interval: form.interval,
      }),
    })
    form.name = ''
    form.price = null
    showSuccess(t('subs.planCreated'))
    await load()
  } catch (err) {
    showError(err)
  }
}

async function togglePlan(plan: Plan) {
  try {
    await apiRequest(`/api/v1/admin/subscription-plans/${plan.id}`, {
      method: 'PATCH',
      body: JSON.stringify({ is_active: !plan.is_active }),
    })
    await load()
  } catch (err) {
    showError(err)
  }
}

async function act(sub: Sub, action: string) {
  if (action === 'cancel_now' && !(await confirmDanger(t('subs.confirmCancel', { email: sub.customer_email })))) return
  try {
    await apiRequest(`/api/v1/admin/subscriptions/${sub.id}`, { method: 'POST', body: JSON.stringify({ action }) })
    await load()
  } catch (err) {
    showError(err)
  }
}

onMounted(() => {
  load()
  loadVariants()
})
</script>

<template>
  <div class="ob-page">
    <h1 class="display display--md">{{ t('subs.title') }}</h1>
    <FeedbackBar :error="error" :feedback="feedback" />

    <section class="card" style="display: grid; gap: 14px">
      <div class="card__head" style="margin-bottom: 0">{{ t('subs.plans') }}</div>
      <p class="muted" style="margin: 0; font-size: 13px">{{ t('subs.plansHint') }}</p>
      <form class="ob-grid-2" @submit.prevent="createPlan">
        <div class="field-wrap">
          <label class="label" for="sp-name">{{ t('subs.name') }}</label>
          <input id="sp-name" v-model="form.name" class="field" maxlength="150" />
        </div>
        <div class="field-wrap">
          <label class="label" for="sp-variant">{{ t('subs.product') }}</label>
          <select id="sp-variant" v-model="form.variant_id" class="field">
            <option value="" disabled>{{ t('subs.pick') }}</option>
            <option v-for="v in variants" :key="v.id" :value="v.id">{{ v.label }}</option>
          </select>
        </div>
        <div class="field-wrap">
          <label class="label">{{ t('subs.price') }}</label>
          <MoneyInput v-model="form.price" />
        </div>
        <div class="field-wrap">
          <label class="label" for="sp-int">{{ t('subs.interval') }}</label>
          <select id="sp-int" v-model="form.interval" class="field">
            <option value="week">{{ t('subs.week') }}</option>
            <option value="month">{{ t('subs.month') }}</option>
            <option value="year">{{ t('subs.year') }}</option>
          </select>
        </div>
        <div><button type="submit" class="btn btn--primary" :disabled="!canSave">{{ t('subs.createPlan') }}</button></div>
      </form>
      <ul class="list">
        <li v-for="p in plans" :key="p.id" style="flex-wrap: wrap; gap: 10px">
          <div>
            <div>{{ p.name }} <span v-if="!p.is_active" class="muted">({{ t('subs.off') }})</span></div>
            <div class="muted mono" style="font-size: 12px">
              {{ formatCents(p.price_cents) }} / {{ t(`subs.${p.billing_interval}`) }} · {{ p.product_title }}
            </div>
          </div>
          <button type="button" class="btn btn--sm" @click="togglePlan(p)">
            {{ p.is_active ? t('subs.switchOff') : t('subs.switchOn') }}
          </button>
        </li>
      </ul>
    </section>

    <section class="card" style="display: grid; gap: 14px">
      <div class="card__head" style="margin-bottom: 0">
        <span>{{ t('subs.list') }}</span>
        <select v-model="status" class="field" style="width: auto" @change="load">
          <option value="">{{ t('subs.all') }}</option>
          <option v-for="s in STATUSES" :key="s" :value="s">{{ t(`subs.st.${s}`) }}</option>
        </select>
      </div>
      <div v-if="loading" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
      <p v-else-if="subs.length === 0" class="muted" style="margin: 0">{{ t('subs.empty') }}</p>
      <ul v-else class="list">
        <li v-for="s in subs" :key="s.id" style="flex-wrap: wrap; gap: 10px">
          <div>
            <div>{{ s.customer_email }} · {{ s.plan_name }}</div>
            <div class="muted mono" style="font-size: 12px">
              {{ t(`subs.st.${s.status}`) }} · {{ formatCents(s.price_cents) }} / {{ t(`subs.${s.billing_interval}`) }}
              · {{ t('subs.until') }} {{ formatDateTime(s.current_period_end) }}
              <template v-if="s.cancel_at_period_end"> · {{ t('subs.endsThere') }}</template>
              <template v-if="s.open_order_id">
                · <router-link :to="`/orders/${s.open_order_id}`">{{ t('subs.openOrder') }}</router-link>
              </template>
            </div>
          </div>
          <div v-if="s.status !== 'canceled'" class="ob-row">
            <button v-if="s.status === 'active'" type="button" class="btn btn--sm" @click="act(s, 'pause')">{{ t('subs.pause') }}</button>
            <button v-if="s.status === 'paused'" type="button" class="btn btn--sm" @click="act(s, 'resume')">{{ t('subs.resume') }}</button>
            <button type="button" class="btn btn--sm" @click="act(s, 'cancel_now')">{{ t('subs.cancelNow') }}</button>
          </div>
        </li>
      </ul>
    </section>
  </div>
</template>
