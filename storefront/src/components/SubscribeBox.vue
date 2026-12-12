<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { api, customer, formatCents, type PaymentMethod } from '../lib/api'
import { notify } from '../lib/ui'

interface Plan {
  id: string
  name: string
  variant_id: string
  price_cents: number
  billing_interval: 'week' | 'month' | 'year'
}

const props = defineProps<{ variantIds: string[]; only?: boolean }>()
const router = useRouter()
const plans = ref<Plan[]>([])
const loaded = ref(false)
const busy = ref('')
const error = ref('')
const EVERY = { week: 'semana', month: 'mês', year: 'ano' }

const mine = computed(() => plans.value.filter((p) => props.variantIds.includes(p.variant_id)))

onMounted(async () => {
  try {
    plans.value = await api<Plan[]>('/api/v1/storefront/subscription-plans')
  } catch {
    plans.value = []
  } finally {
    loaded.value = true
  }
})

async function subscribe(plan: Plan) {
  error.value = ''
  busy.value = plan.id
  try {
    const methods = await api<PaymentMethod[]>('/api/v1/storefront/payment-methods')
    const started = await api<{ order_id: string }>('/api/v1/storefront/subscriptions', {
      method: 'POST',
      body: JSON.stringify({ plan_id: plan.id, payment_plugin_id: methods[0]?.slug ?? null }),
    })
    notify('Assinatura criada. Pague o pedido para ativá-la.', 'success')
    router.push(`/orders/${started.order_id}`)
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Não foi possível assinar'
  } finally {
    busy.value = ''
  }
}
</script>

<template>
  <p v-if="only && loaded && !mine.length" class="rounded-2xl border border-stone-200 p-4 text-sm text-stone-500">
    Vendido somente por assinatura. Nenhum plano disponível no momento.
  </p>
  <section v-if="mine.length > 0" class="rounded-2xl border border-stone-200 p-4 space-y-3">
    <h2 class="text-sm font-mono uppercase tracking-wider text-stone-400">Assinar</h2>
    <div v-for="p in mine" :key="p.id" class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <div class="text-sm font-semibold text-stone-900">{{ p.name }}</div>
        <div class="text-xs text-stone-500 font-mono">{{ formatCents(p.price_cents) }} por {{ EVERY[p.billing_interval] }}</div>
      </div>
      <button
        v-if="customer"
        type="button"
        :disabled="busy === p.id"
        class="rounded-xl bg-red-700 disabled:opacity-40 text-on-primary px-5 py-2.5 text-sm font-semibold cursor-pointer"
        @click="subscribe(p)"
      >
        {{ busy === p.id ? 'Assinando...' : 'Assinar' }}
      </button>
      <router-link v-else to="/account" class="rounded-xl border border-stone-300 px-5 py-2.5 text-sm font-semibold">
        Entre para assinar
      </router-link>
    </div>
    <p v-if="error" class="text-sm text-red-400">{{ error }}</p>
  </section>
</template>
