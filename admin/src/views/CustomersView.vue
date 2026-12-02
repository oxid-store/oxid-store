<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, formatCents, type CustomerSummary, type Paginated } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'

const customers = ref<CustomerSummary[]>([])
const search = ref('')
const loading = ref(true)
const error = ref('')

async function loadCustomers() {
  loading.value = true
  error.value = ''
  try {
    const qs = search.value.trim()
      ? `?search=${encodeURIComponent(search.value.trim())}&per_page=50`
      : '?per_page=50'
    const res = await apiRequest<Paginated<CustomerSummary>>(`/api/v1/admin/customers${qs}`)
    customers.value = res.items
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
}

async function toggleActive(c: CustomerSummary) {
  error.value = ''
  try {
    await apiRequest(`/api/v1/admin/customers/${c.id}/toggle`, {
      method: 'PATCH',
      body: JSON.stringify({ is_active: !c.is_active }),
    })
    await loadCustomers()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

onMounted(loadCustomers)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">06 / BASE DE CLIENTES</div>
        <h1 class="display display--md">{{ t('nav.customers') }}</h1>
      </div>

      <form class="ob-row" @submit.prevent="loadCustomers">
        <input
          v-model="search"
          type="search"
          placeholder="Buscar nome ou e-mail..."
          class="field"
          style="width: 240px"
        />
        <button type="submit" class="btn btn--primary">Buscar</button>
      </form>
    </header>

    <div v-if="error" class="toast">
      <span class="toast__key">{{ t('common.error') }}</span>
      <span>{{ error }}</span>
    </div>

    <div v-if="loading" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <section v-else-if="customers.length === 0" class="card ob-ma">
      <span class="label">NENHUM CLIENTE ENCONTRADO</span>
    </section>

    <section v-else class="card">
      <div class="card__head">
        <span>CLIENTES CADASTRADOS</span>
        <span>{{ customers.length }} {{ t('common.records') }}</span>
      </div>

      <table class="table">
        <thead>
          <tr>
            <th>Nome</th>
            <th>E-mail</th>
            <th class="num">Pedidos</th>
            <th class="num">Total Gasto</th>
            <th>Cadastro</th>
            <th>Ativo</th>
            <th class="num">Perfil</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="c in customers" :key="c.id">
            <td>
              <router-link :to="`/customers/${c.id}`" style="color: var(--color-white); text-decoration: none">
                {{ c.name }}
              </router-link>
            </td>
            <td class="mono muted" style="font-size: 13px">{{ c.email }}</td>
            <td class="num">{{ c.orders_count }}</td>
            <td class="num">{{ formatCents(c.total_spent_cents) }}</td>
            <td class="mono muted" style="font-size: 12px">{{ formatDateTime(c.created_at) }}</td>
            <td>
              <button
                type="button"
                class="toggle"
                role="switch"
                :aria-checked="c.is_active"
                @click="toggleActive(c)"
              ></button>
            </td>
            <td class="num">
              <router-link :to="`/customers/${c.id}`" class="btn btn--sm">Ver →</router-link>
            </td>
          </tr>
        </tbody>
      </table>
    </section>

    <div class="cross">+ + + + + + + + + + + +</div>
  </div>
</template>
