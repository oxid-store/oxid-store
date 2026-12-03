<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { formatDate, listOrderMessages, sendOrderMessage, type OrderMessage } from '../../lib/api'

const props = defineProps<{ orderId: string }>()

const messages = ref<OrderMessage[]>([])
const draft = ref('')
const sending = ref(false)
const error = ref('')

async function load() {
  try {
    messages.value = await listOrderMessages(props.orderId)
  } catch {
    // mantém o que já está na tela; a próxima atualização tenta de novo
  }
}

async function send() {
  if (!draft.value.trim()) return
  sending.value = true
  error.value = ''
  try {
    await sendOrderMessage(props.orderId, draft.value)
    draft.value = ''
    await load()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao enviar mensagem'
  } finally {
    sending.value = false
  }
}

function time(iso: string) {
  return `${formatDate(iso)} ${new Date(iso).toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' })}`
}

let timer: ReturnType<typeof setInterval>
onMounted(() => {
  load()
  timer = setInterval(() => {
    if (!document.hidden) load()
  }, 15000)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <section class="bg-white rounded-3xl border border-stone-200 p-6 space-y-4">
    <h2 class="font-semibold text-stone-900">Mensagens para a loja</h2>

    <p v-if="messages.length === 0" class="text-sm text-stone-500">
      Dúvida sobre este pedido? Envie uma mensagem.
    </p>
    <ul v-else class="space-y-3 max-h-80 overflow-y-auto">
      <li v-for="m in messages" :key="m.id" class="flex" :class="m.from_staff ? 'justify-start' : 'justify-end'">
        <div
          class="max-w-[80%] rounded-2xl px-4 py-2.5 text-sm"
          :class="m.from_staff ? 'bg-stone-100 text-stone-900' : 'bg-stone-900 text-white'"
        >
          <p class="whitespace-pre-wrap break-words">{{ m.body }}</p>
          <p class="text-[11px] font-mono opacity-60 mt-1">{{ m.from_staff ? 'Loja' : 'Você' }} · {{ time(m.created_at) }}</p>
        </div>
      </li>
    </ul>

    <p v-if="error" class="text-sm text-red-700">{{ error }}</p>

    <form class="flex gap-3 items-end" @submit.prevent="send">
      <textarea
        v-model="draft"
        required
        rows="2"
        maxlength="2000"
        aria-label="Mensagem"
        placeholder="Escreva sua mensagem"
        class="flex-1 rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900"
      />
      <button type="submit" :disabled="sending" class="rounded-xl bg-stone-900 disabled:opacity-40 text-white px-5 py-2.5 text-sm font-semibold cursor-pointer">
        Enviar
      </button>
    </form>
  </section>
</template>
