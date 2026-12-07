<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, formatCents, type Conversation, type ConversationPage, type StoreSettings } from '../lib/api'
import { formatDateTime, statusLabel, t } from '../lib/i18n'
import { awaitingCount } from '../composables/useInbox'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import OrderMessages from '../components/OrderMessages.vue'
import PagerBar from '../components/PagerBar.vue'

const PER_PAGE = 20
const TABS = ['awaiting_reply', 'answered', 'all'] as const

const status = ref<(typeof TABS)[number]>('awaiting_reply')
const page = ref(1)
const total = ref(0)
const conversations = ref<Conversation[]>([])
const openId = ref<string | null>(null)
const loading = ref(true)
const messagesEnabled = ref(true)
const { error, feedback, showError, clear } = useFeedback()

let seq = 0
async function load() {
  const mine = ++seq
  loading.value = true
  clear()
  try {
    const res = await apiRequest<ConversationPage>(
      `/api/v1/admin/messages?status=${status.value}&page=${page.value}&per_page=${PER_PAGE}`,
    )
    if (mine !== seq) return
    conversations.value = res.items
    total.value = res.total
    awaitingCount.value = res.awaiting_total
  } catch (err) {
    if (mine === seq) showError(err)
  } finally {
    if (mine === seq) loading.value = false
  }
}

function selectTab(tab: (typeof TABS)[number]) {
  status.value = tab
  page.value = 1
  openId.value = null
  load()
}

function changePage(p: number) {
  page.value = p
  openId.value = null
  load()
}

function toggle(id: string) {
  const closing = openId.value === id
  openId.value = closing ? null : id
  // Ao fechar, a fila reflete o que foi respondido.
  if (closing) load()
}

function preview(c: Conversation) {
  return c.messages[c.messages.length - 1]?.body ?? ''
}

async function loadSetting() {
  try {
    messagesEnabled.value = (await apiRequest<StoreSettings>('/api/v1/admin/settings')).customer_messages_enabled
  } catch {
    // o aviso é só um lembrete; a caixa de entrada funciona sem ele
  }
}

onMounted(() => {
  load()
  loadSetting()
})
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('messages.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('nav.messages') }}</h1>
      </div>
      <button type="button" class="btn btn--sm" @click="load">{{ t('orderDetail.messagesRefresh') }}</button>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <p v-if="!messagesEnabled" class="card muted" role="status" style="margin: 0; font-size: 14px">
      {{ t('msg.disabledBanner') }}
      <router-link to="/settings">{{ t('nav.settings') }}</router-link>
    </p>

    <section class="card">
      <div class="tabs" role="tablist" style="margin-bottom: 16px">
        <button
          v-for="tab in TABS"
          :key="tab"
          type="button"
          role="tab"
          class="tab"
          :aria-selected="status === tab"
          @click="selectTab(tab)"
        >
          {{ t(`messages.tab.${tab}`) }}<template v-if="tab === 'awaiting_reply'"> ({{ awaitingCount }})</template>
        </button>
      </div>

      <div v-if="loading && conversations.length === 0" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
      <div v-else-if="conversations.length === 0" class="ob-ma">
        <span class="label">{{ t('messages.empty') }}</span>
      </div>

      <ul v-else class="inbox">
        <li v-for="c in conversations" :key="c.order_id" class="inbox__item" :class="{ 'inbox__item--awaiting': c.awaiting_reply }">
          <button type="button" class="inbox__row" :aria-expanded="openId === c.order_id" @click="toggle(c.order_id)">
            <span class="inbox__main">
              <span class="inbox__title">
                {{ c.customer_name || c.customer_email || t('orderDetail.guest') }}
                <span class="mono muted">{{ c.order_number }}</span>
              </span>
              <span class="inbox__preview muted">{{ preview(c) }}</span>
            </span>
            <span class="inbox__meta">
              <span class="tag" :class="{ 'tag--primary': c.awaiting_reply }">
                {{ c.awaiting_reply ? t('messages.awaiting') : t('messages.answered') }}
              </span>
              <span class="mono muted">{{ statusLabel(c.order_status) }} · {{ formatCents(c.total_cents) }}</span>
              <span class="mono muted">{{ formatDateTime(c.last_message_at) }}</span>
            </span>
          </button>
          <div v-if="openId === c.order_id" class="inbox__thread">
            <router-link :to="`/orders/${c.order_id}`" class="btn btn--ghost btn--sm">{{ t('orders.detailsBtn') }}</router-link>
            <OrderMessages :order-id="c.order_id" />
          </div>
        </li>
      </ul>

      <PagerBar :page="page" :per-page="PER_PAGE" :total="total" @update:page="changePage" />
    </section>
  </div>
</template>

<style scoped>
.inbox { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
.inbox__item { border: 1px solid var(--color-hairline); border-radius: var(--radius-control); }
.inbox__item--awaiting { border-left: 3px solid var(--color-primary); background: var(--color-primary-soft); }
.inbox__row { width: 100%; display: flex; flex-wrap: wrap; justify-content: space-between; gap: 12px; padding: 14px 16px; background: transparent; border: 0; color: inherit; font: inherit; text-align: left; cursor: pointer; }
.inbox__main { display: grid; gap: 4px; min-width: 0; flex: 1 1 260px; }
.inbox__item--awaiting .inbox__title { font-weight: 600; }
.inbox__preview { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.inbox__meta { display: grid; justify-items: end; gap: 4px; font-size: 12px; }
.inbox__thread { padding: 0 16px 16px; display: grid; gap: 8px; justify-items: start; }
.inbox__thread > .card { width: 100%; }
</style>
