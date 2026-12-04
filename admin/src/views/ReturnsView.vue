<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { apiRequest, type ReturnRequest } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'

const FILTERS = ['requested', 'approved', 'received', 'rejected', 'canceled', ''] as const
const status = ref<string>('requested')
const returns = ref<ReturnRequest[]>([])
const loading = ref(true)
const { error, showError, clear } = useFeedback()

async function load() {
  loading.value = true
  clear()
  try {
    returns.value = await apiRequest<ReturnRequest[]>(`/api/v1/admin/returns?status=${status.value}`)
  } catch (err) {
    showError(err)
  } finally {
    loading.value = false
  }
}

watch(status, load)
onMounted(load)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('nav.group.sales') }}</div>
        <h1 class="display display--md">{{ t('nav.returns') }}</h1>
      </div>
    </header>

    <FeedbackBar :error="error" />

    <div class="ob-row" style="flex-wrap: wrap" role="group" :aria-label="t('dash.colStatus')">
      <button v-for="f in FILTERS" :key="f" type="button" class="btn btn--sm" :class="{ 'btn--primary': status === f }" :aria-pressed="status === f" @click="status = f">
        {{ f ? t(`as.ret.${f}`) : t('as.all') }}
      </button>
    </div>

    <section class="card">
      <p v-if="loading" class="muted">{{ t('common.loading') }}</p>
      <p v-else-if="!returns.length" class="muted">{{ t('as.noReturns') }}</p>
      <ul v-else class="list">
        <li v-for="r in returns" :key="r.id">
          <span>
            <router-link :to="`/orders/${r.order_id}`" class="mono" style="color: var(--color-white)">{{ r.order_number }}</router-link>
            · {{ r.items.map((i) => `${i.quantity} × ${i.title}`).join(', ') }}
          </span>
          <span class="ob-row">
            <span class="mono muted" style="font-size: 12px">{{ formatDateTime(r.created_at) }}</span>
            <span class="status">{{ t(`as.ret.${r.status}`) }}</span>
          </span>
        </li>
      </ul>
    </section>
  </div>
</template>
