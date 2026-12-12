<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { api, formatCents, formatDate } from '../../lib/api'
import { notify, notifyError } from '../../lib/ui'

interface Sub {
  id: string
  plan_name: string
  status: string
  price_cents: number
  billing_interval: 'week' | 'month' | 'year'
  current_period_end: string
  cancel_at_period_end: boolean
  open_order_id: string | null
  auto_charge: boolean
}

const subs = ref<Sub[]>([])
const loading = ref(true)
const EVERY = { week: 'semana', month: 'mês', year: 'ano' }
const STATUS: Record<string, string> = {
  pending: 'Aguardando o primeiro pagamento',
  active: 'Ativa',
  past_due: 'Pagamento atrasado',
  paused: 'Pausada',
  canceled: 'Cancelada',
}

async function load() {
  try {
    subs.value = await api<Sub[]>('/api/v1/storefront/subscriptions')
  } finally {
    loading.value = false
  }
}

async function act(sub: Sub, action: string, done: string) {
  try {
    await api(`/api/v1/storefront/subscriptions/${sub.id}`, { method: 'POST', body: JSON.stringify({ action }) })
    notify(done, 'success')
    await load()
  } catch (err) {
    notifyError(err, 'Não foi possível atualizar a assinatura')
  }
}

onMounted(load)
</script>

<template>
  <section class="bg-white rounded-3xl border border-stone-200 p-6 space-y-4">
    <p v-if="loading" class="text-sm text-stone-500">Carregando...</p>
    <p v-else-if="subs.length === 0" class="text-sm text-stone-500">Você ainda não tem assinaturas.</p>
    <div v-for="s in subs" :key="s.id" class="border-b border-stone-100 last:border-0 pb-4 last:pb-0 space-y-2">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="font-semibold text-stone-900">{{ s.plan_name }}</div>
        <span class="text-xs font-mono text-stone-500">{{ STATUS[s.status] ?? s.status }}</span>
      </div>
      <p class="text-sm text-stone-600">
        {{ formatCents(s.price_cents) }} por {{ EVERY[s.billing_interval] }}
        <template v-if="s.status === 'active' || s.status === 'past_due'">
          · {{ s.cancel_at_period_end ? 'termina em' : 'próxima cobrança em' }} {{ formatDate(s.current_period_end) }}
        </template>
        <template v-if="s.auto_charge"> · cobrada no cartão salvo</template>
      </p>
      <div v-if="s.status !== 'canceled'" class="flex flex-wrap gap-2 text-sm">
        <router-link v-if="s.open_order_id" :to="`/orders/${s.open_order_id}`" class="rounded-xl bg-red-700 text-on-primary px-4 py-2 font-semibold">
          Pagar agora
        </router-link>
        <button v-if="s.status === 'active' && !s.cancel_at_period_end" type="button" class="rounded-xl border border-stone-300 px-4 py-2 cursor-pointer" @click="act(s, 'pause', 'Assinatura pausada')">Pausar</button>
        <button v-if="s.status === 'paused'" type="button" class="rounded-xl border border-stone-300 px-4 py-2 cursor-pointer" @click="act(s, 'resume', 'Assinatura retomada')">Retomar</button>
        <button v-if="s.cancel_at_period_end" type="button" class="rounded-xl border border-stone-300 px-4 py-2 cursor-pointer" @click="act(s, 'keep_subscription', 'Cancelamento desfeito')">Manter assinatura</button>
        <button v-else-if="s.status !== 'pending'" type="button" class="rounded-xl border border-stone-300 px-4 py-2 cursor-pointer" @click="act(s, 'cancel_at_period_end', 'A assinatura termina ao fim do período')">Cancelar no fim do período</button>
      </div>
    </div>
  </section>
</template>
