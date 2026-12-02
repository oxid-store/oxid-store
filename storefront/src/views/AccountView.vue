<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import {
  api,
  customer,
  formatCents,
  logoutCustomer,
  saveCustomerAuth,
  type AuthResponse,
  type OrderDetail,
  type Paginated,
} from '../lib/api'

const mode = ref<'login' | 'register'>('login')
const orders = ref<OrderDetail[]>([])
const error = ref('')
const loading = ref(false)

const form = reactive({
  name: '',
  email: '',
  password: '',
})

async function loadOrders() {
  if (!customer.value) {
    orders.value = []
    return
  }
  try {
    const res = await api<Paginated<OrderDetail>>('/api/v1/storefront/orders?per_page=20')
    orders.value = res.items
  } catch {
    orders.value = []
  }
}

async function submit() {
  error.value = ''
  loading.value = true
  try {
    const endpoint =
      mode.value === 'login' ? '/api/v1/storefront/auth/login' : '/api/v1/storefront/auth/register'
    const body =
      mode.value === 'login'
        ? { email: form.email, password: form.password }
        : { name: form.name, email: form.email, password: form.password }

    const res = await api<AuthResponse>(endpoint, {
      method: 'POST',
      body: JSON.stringify(body),
    })
    await saveCustomerAuth(res)
    await loadOrders()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro na autenticação'
  } finally {
    loading.value = false
  }
}

function logout() {
  logoutCustomer()
  orders.value = []
}

onMounted(loadOrders)
</script>

<template>
  <div class="max-w-3xl mx-auto space-y-8">
    <template v-if="customer">
      <div class="flex items-center justify-between">
        <div>
          <h1 class="text-3xl font-bold text-stone-900">Olá, {{ customer.name }}</h1>
          <p class="text-sm text-stone-500 font-mono mt-1">{{ customer.email }}</p>
        </div>
        <button
          type="button"
          class="rounded-lg border border-stone-300 px-4 py-2 text-sm hover:bg-stone-100 cursor-pointer"
          @click="logout"
        >
          Sair
        </button>
      </div>

      <section class="bg-white rounded-2xl border border-stone-200 overflow-hidden">
        <div class="px-6 py-4 border-b border-stone-100 font-semibold text-stone-900">
          Meus Pedidos
        </div>

        <div v-if="orders.length === 0" class="p-6 text-sm text-stone-500">
          Você ainda não fez nenhum pedido.
        </div>

        <div v-else class="divide-y divide-stone-100">
          <div v-for="o in orders" :key="o.id" class="p-5 flex flex-wrap items-center justify-between gap-3">
            <div>
              <div class="font-mono font-semibold text-stone-900">{{ o.order_number }}</div>
              <div class="text-xs text-stone-500 mt-0.5">{{ o.items.length }} item(ns)</div>
            </div>
            <div class="flex items-center gap-4">
              <span class="px-2.5 py-0.5 rounded-full text-xs font-mono bg-stone-100 text-stone-700">
                {{ o.status }}
              </span>
              <span class="font-mono font-semibold text-stone-900">{{ formatCents(o.total_cents) }}</span>
            </div>
          </div>
        </div>
      </section>
    </template>

    <section v-else class="max-w-md mx-auto bg-white rounded-2xl border border-stone-200 p-6 sm:p-8 space-y-5">
      <div class="flex gap-4 border-b border-stone-200 pb-3 text-sm font-semibold">
        <button
          type="button"
          class="cursor-pointer"
          :class="mode === 'login' ? 'text-stone-900 underline underline-offset-8' : 'text-stone-400'"
          @click="mode = 'login'"
        >
          Entrar
        </button>
        <button
          type="button"
          class="cursor-pointer"
          :class="mode === 'register' ? 'text-stone-900 underline underline-offset-8' : 'text-stone-400'"
          @click="mode = 'register'"
        >
          Criar conta
        </button>
      </div>

      <form class="space-y-4" @submit.prevent="submit">
        <div v-if="mode === 'register'">
          <label class="block text-xs font-mono uppercase text-stone-500 mb-1">Nome</label>
          <input v-model="form.name" required class="w-full rounded-lg border border-stone-300 px-3 py-2 text-sm" />
        </div>
        <div>
          <label class="block text-xs font-mono uppercase text-stone-500 mb-1">E-mail</label>
          <input v-model="form.email" type="email" required class="w-full rounded-lg border border-stone-300 px-3 py-2 text-sm" />
        </div>
        <div>
          <label class="block text-xs font-mono uppercase text-stone-500 mb-1">Senha</label>
          <input v-model="form.password" type="password" required minlength="8" class="w-full rounded-lg border border-stone-300 px-3 py-2 text-sm" />
        </div>

        <p v-if="error" class="text-sm text-red-600 bg-red-50 border border-red-200 rounded-lg px-3 py-2">
          {{ error }}
        </p>

        <button
          type="submit"
          :disabled="loading"
          class="w-full rounded-lg bg-stone-900 hover:bg-stone-800 text-white font-semibold py-2.5 text-sm cursor-pointer"
        >
          {{ loading ? 'Aguarde...' : mode === 'login' ? 'Entrar' : 'Criar conta' }}
        </button>
      </form>
    </section>
  </div>
</template>
