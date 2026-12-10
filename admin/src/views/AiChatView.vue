<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { apiRequest } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import MarkdownView from '../components/MarkdownView.vue'

interface ToolCall {
  id: string
  name: string
  arguments: unknown
}
interface Message {
  role: 'user' | 'assistant' | 'tool'
  content: string
  tool_calls?: ToolCall[]
  tool_call_id?: string
  provider_data?: unknown
}
interface Reply {
  messages: Message[]
  pending: ToolCall[]
  usage: { input_tokens: number; output_tokens: number }
  limit_reached: boolean
  error: string | null
}

// The conversation lives only in this browser tab.
const STORAGE_KEY = 'oxidstore_ai_chat'

function restore(): Message[] {
  try {
    return JSON.parse(sessionStorage.getItem(STORAGE_KEY) || '[]') as Message[]
  } catch {
    return []
  }
}

const provider = ref<string | null | undefined>(undefined)
const messages = ref<Message[]>(restore())
const text = ref('')
const busy = ref(false)
const hidePersonal = ref(true)
const tokens = ref(0)
const end = ref<HTMLElement | null>(null)
const { error, feedback, showError, clear } = useFeedback()

const pending = computed(() => {
  const last = messages.value[messages.value.length - 1]
  return last?.role === 'assistant' ? (last.tool_calls ?? []) : []
})
const canSend = computed(() => !busy.value && !pending.value.length && !!text.value.trim())

watch(
  messages,
  (value) => {
    try {
      sessionStorage.setItem(STORAGE_KEY, JSON.stringify(value))
    } catch {
      // A very long conversation may not fit; it still works until the page is reloaded.
    }
    nextTick(() => end.value?.scrollIntoView({ block: 'end' }))
  },
  { deep: true },
)

const resultOf = (id: string) => messages.value.find((m) => m.role === 'tool' && m.tool_call_id === id)?.content
const failed = (id: string) => resultOf(id)?.startsWith('Error:')
const pretty = (value: unknown) => JSON.stringify(value, null, 2)

async function ask(history: Message[], decision?: 'approve' | 'reject') {
  busy.value = true
  clear()
  try {
    const reply = await apiRequest<Reply>('/api/v1/admin/ai/chat', {
      method: 'POST',
      body: JSON.stringify({ messages: history, decision, hide_personal_data: hidePersonal.value }),
    })
    messages.value = [...history, ...reply.messages]
    tokens.value += reply.usage.input_tokens + reply.usage.output_tokens
    if (reply.error) showError(reply.error)
    else if (reply.limit_reached) showError(t('chat.limit'))
    return true
  } catch (err) {
    showError(err)
    return false
  } finally {
    busy.value = false
  }
}

async function send() {
  if (!canSend.value) return
  const before = messages.value
  const written = text.value.trim()
  messages.value = [...before, { role: 'user', content: written }]
  text.value = ''
  const sent = await ask(messages.value)
  // Nothing came back: give the text back so it can be sent again.
  if (!sent || messages.value[messages.value.length - 1]?.role === 'user') {
    messages.value = before
    text.value = written
  }
}

function decide(decision: 'approve' | 'reject') {
  if (!busy.value) ask(messages.value, decision)
}

function restart() {
  messages.value = []
  tokens.value = 0
  clear()
}

onMounted(async () => {
  try {
    provider.value = (await apiRequest<{ provider: string | null }>('/api/v1/admin/ai/status')).provider
  } catch (err) {
    showError(err)
  }
})
</script>

<template>
  <div class="ob-page">
    <header class="ob-header">
      <div>
        <h1 class="display display--md">{{ t('chat.title') }}</h1>
        <p v-if="provider" class="muted" style="margin: 6px 0 0; font-size: 13px">{{ provider }}</p>
      </div>
      <button class="btn btn--sm" type="button" :disabled="busy || !messages.length" @click="restart">{{ t('chat.new') }}</button>
    </header>
    <FeedbackBar :error="error" :feedback="feedback" />

    <section v-if="provider === null" class="card" style="display: grid; gap: 12px">
      <p style="margin: 0">{{ t('chat.noProvider') }}</p>
      <RouterLink class="btn btn--primary btn--sm" style="justify-self: start" to="/plugins">{{ t('nav.plugins') }}</RouterLink>
    </section>

    <template v-else-if="provider">
      <section class="card chat" aria-live="polite">
        <p v-if="!messages.length" class="muted" style="margin: 0">{{ t('chat.empty') }}</p>
        <template v-for="(message, index) in messages" :key="index">
          <div v-if="message.role === 'user'" class="turn turn--user">
            <span class="label">{{ t('chat.you') }}</span>
            <p style="margin: 0; white-space: pre-wrap">{{ message.content }}</p>
          </div>
          <div v-else-if="message.role === 'assistant'" class="turn">
            <MarkdownView v-if="message.content" :source="message.content" />
            <details v-for="call in message.tool_calls ?? []" :key="call.id" class="call">
              <summary>
                <span class="mono">{{ call.name }}</span>
                <span class="tag">{{ resultOf(call.id) === undefined ? t('chat.waiting') : failed(call.id) ? t('chat.failed') : t('chat.done') }}</span>
              </summary>
              <pre>{{ pretty(call.arguments) }}</pre>
              <pre v-if="resultOf(call.id) !== undefined">{{ resultOf(call.id) }}</pre>
            </details>
          </div>
        </template>
        <p v-if="busy" class="muted mono" style="margin: 0">{{ t('chat.thinking') }}</p>
        <span ref="end"></span>
      </section>

      <section v-if="pending.length && !busy" class="card confirm" role="alertdialog" :aria-label="t('chat.confirmTitle')">
        <div class="card__head" style="margin-bottom: 0">{{ t('chat.confirmTitle') }}</div>
        <div v-for="call in pending" :key="call.id">
          <span class="mono">{{ call.name }}</span>
          <pre>{{ pretty(call.arguments) }}</pre>
        </div>
        <div class="ob-row" style="gap: 10px">
          <button class="btn btn--primary" type="button" @click="decide('approve')">{{ t('chat.approve') }}</button>
          <button class="btn" type="button" @click="decide('reject')">{{ t('chat.reject') }}</button>
        </div>
      </section>

      <form class="card" style="display: grid; gap: 12px" @submit.prevent="send">
        <label class="label" for="chat-text">{{ t('chat.message') }}</label>
        <textarea id="chat-text" v-model="text" class="field field--area" rows="3" maxlength="20000" @keydown.enter.exact.prevent="send"></textarea>
        <div class="ob-row" style="justify-content: space-between; gap: 12px; flex-wrap: wrap">
          <label class="ob-row" style="gap: 8px; font-size: 14px">
            <input v-model="hidePersonal" type="checkbox" />
            {{ t('chat.hidePersonal') }}
          </label>
          <button class="btn btn--primary" type="submit" :disabled="!canSend">{{ t('chat.send') }}</button>
        </div>
        <p class="muted" style="margin: 0; font-size: 12px">
          {{ t('chat.privacy') }}
          <template v-if="tokens"> · {{ t('chat.tokens', { n: tokens }) }}</template>
        </p>
      </form>
    </template>
  </div>
</template>

<style scoped>
.chat { display: grid; gap: 18px; max-height: 58vh; overflow: auto; align-content: start; }
.turn { display: grid; gap: 8px; min-width: 0; }
.turn--user { border-left: 2px solid var(--color-primary); padding-left: 14px; }
.call { border: 1px solid var(--color-hairline); padding: 8px 12px; font-size: 13px; }
.call summary { cursor: pointer; display: flex; justify-content: space-between; gap: 10px; align-items: center; }
.confirm { display: grid; gap: 14px; border-color: var(--color-primary); }
pre { margin: 8px 0 0; padding: 10px; max-height: 220px; overflow: auto; font-size: 12px; white-space: pre-wrap; overflow-wrap: anywhere; background: var(--color-surface2); border: 1px solid var(--color-hairline); }
</style>
