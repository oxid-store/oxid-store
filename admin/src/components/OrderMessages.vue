<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { apiRequest, type OrderMessage } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { refreshAwaitingCount } from '../composables/useInbox'

const props = defineProps<{ orderId: string }>()
const emit = defineEmits<{ changed: [] }>()

const messages = ref<OrderMessage[]>([])
const draft = ref('')
const sending = ref(false)
const error = ref('')
const url = `/api/v1/admin/orders/${props.orderId}/messages`
const awaiting = computed(() => messages.value.some((m) => m.needs_reply))
// Só o que está na tela é dado por respondido.
const lastSeen = () => messages.value[messages.value.length - 1]?.id

function fail(err: unknown) {
  error.value = err instanceof Error ? err.message : String(err)
}

async function load() {
  error.value = ''
  try {
    messages.value = await apiRequest<OrderMessage[]>(url)
  } catch (err) {
    fail(err)
  }
}

async function act(action: () => Promise<unknown>) {
  sending.value = true
  try {
    await action()
    await load()
    await refreshAwaitingCount()
    emit('changed')
  } catch (err) {
    fail(err)
  } finally {
    sending.value = false
  }
}

function send() {
  if (!draft.value.trim()) return
  act(async () => {
    await apiRequest(url, {
      method: 'POST',
      body: JSON.stringify({ body: draft.value, answers_up_to: lastSeen() }),
    })
    draft.value = ''
  })
}

function resolve() {
  act(() => apiRequest(`${url}/resolve`, { method: 'POST', body: JSON.stringify({ answers_up_to: lastSeen() }) }))
}

onMounted(load)
</script>

<template>
  <section class="card col-12" :class="{ 'msg-card--awaiting': awaiting }">
    <div class="card__head">
      <span>
        {{ t('orderDetail.messagesCard') }}
        <span v-if="awaiting" class="tag tag--primary" style="margin-left: 8px">{{ t('messages.awaiting') }}</span>
      </span>
      <button type="button" class="btn btn--sm" @click="load">{{ t('orderDetail.messagesRefresh') }}</button>
    </div>

    <p v-if="messages.length === 0" class="muted">{{ t('orderDetail.noMessages') }}</p>
    <ul v-else class="list" style="max-height: 320px; overflow-y: auto">
      <li v-for="m in messages" :key="m.id" style="display: block" :class="{ 'msg--awaiting': m.needs_reply }">
        <div class="label">
          {{ m.from_staff ? t('orderDetail.fromStore') : t('orderDetail.customer') }} · {{ formatDateTime(m.created_at) }}
        </div>
        <div style="white-space: pre-wrap; overflow-wrap: anywhere; margin-top: 4px">{{ m.body }}</div>
      </li>
    </ul>

    <p v-if="error" style="color: var(--color-primary); margin-top: 12px">{{ error }}</p>

    <form style="margin-top: 16px" @submit.prevent="send">
      <textarea
        v-model="draft"
        class="field"
        rows="3"
        maxlength="2000"
        required
        :aria-label="t('orderDetail.reply')"
        :placeholder="t('orderDetail.reply')"
        style="width: 100%; height: auto; padding: 12px"
      ></textarea>
      <div class="ob-row" style="margin-top: 10px">
        <button type="submit" class="btn btn--sm btn--primary" :disabled="sending">
          {{ t('orderDetail.send') }}
        </button>
        <button v-if="awaiting" type="button" class="btn btn--sm" :disabled="sending" @click="resolve">
          {{ t('messages.resolve') }}
        </button>
      </div>
    </form>
  </section>
</template>

<style scoped>
.msg-card--awaiting { border-color: var(--color-primary); }
.msg--awaiting { border-left: 2px solid var(--color-primary); padding-left: 12px !important; }
</style>
