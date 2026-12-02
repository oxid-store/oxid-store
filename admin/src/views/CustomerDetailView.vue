<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { apiRequest, formatCents, type CustomerDetail } from '../lib/api'
import { formatDateTime, statusLabel, t } from '../lib/i18n'

const route = useRoute()
const customer = ref<CustomerDetail | null>(null)
const loading = ref(true)
const error = ref('')

async function loadCustomer() {
  loading.value = true
  error.value = ''
  try {
    const id = String(route.params.id)
    customer.value = await apiRequest<CustomerDetail>(`/api/v1/admin/customers/${id}`)
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
}

async function toggleActive() {
  if (!customer.value) return
  try {
    await apiRequest(`/api/v1/admin/customers/${customer.value.id}/toggle`, {
      method: 'PATCH',
      body: JSON.stringify({ is_active: !customer.value.is_active }),
    })
    await loadCustomer()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

onMounted(loadCustomer)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="ob-row" style="margin-bottom: 10px">
          <router-link to="/customers" class="btn btn--ghost btn--sm" style="padding-left: 0">
            {{ t('common.back') }}
          </router-link>
          <span class="label">06 / PERFIL DO CLIENTE</span>
        </div>
        <h1 class="display display--md">{{ customer ? customer.name : '...' }}</h1>
      </div>

      <div v-if="customer" class="ob-row">
        <span class="status" :class="{ 'status--on': customer.is_active }">
          {{ customer.is_active ? t('common.active') : t('common.inactive') }}
        </span>
        <button
          type="button"
          class="toggle"
          role="switch"
          :aria-checked="customer.is_active"
          @click="toggleActive"
        ></button>
      </div>
    </header>

    <div v-if="error" class="toast">
      <span class="toast__key">{{ t('common.error') }}</span>
      <span>{{ error }}</span>
    </div>

    <div v-if="loading" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <div v-else-if="customer" class="bento">
      <section class="card col-6">
        <div class="card__head"><span>TOTAL GASTO (PAGO)</span><span>01</span></div>
        <div class="num-xl">{{ formatCents(customer.total_spent_cents) }}</div>
        <p class="muted" style="margin: 12px 0 0">{{ customer.orders_count }} pedido(s) registrado(s)</p>
      </section>

      <section class="card col-6">
        <div class="card__head"><span>DADOS DA CONTA</span><span>02</span></div>
        <ul class="list">
          <li><span class="muted">E-mail</span><span class="mono">{{ customer.email }}</span></li>
          <li><span class="muted">ID</span><span class="mono" style="font-size: 12px">{{ customer.id }}</span></li>
          <li><span class="muted">Cadastro</span><span class="mono">{{ formatDateTime(customer.created_at) }}</span></li>
        </ul>
      </section>

      <section class="card col-12">
        <div class="card__head">
          <span>HISTÓRICO DE PEDIDOS</span>
          <span>{{ customer.orders.length }} {{ t('common.records') }}</span>
        </div>

        <p v-if="customer.orders.length === 0" class="muted">Este cliente ainda não realizou pedidos.</p>

        <table v-else class="table">
          <thead>
            <tr>
              <th>Pedido</th>
              <th>Status</th>
              <th>Data</th>
              <th>Itens</th>
              <th class="num">Total</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="o in customer.orders" :key="o.id">
              <td class="mono">
                <router-link :to="`/orders/${o.id}`" style="color: var(--color-white); text-decoration: none">
                  {{ o.order_number }}
                </router-link>
              </td>
              <td>
                <span class="status" :class="{ 'status--on': o.status === 'paid' || o.status === 'delivered' }">
                  {{ statusLabel(o.status) }}
                </span>
              </td>
              <td class="mono muted" style="font-size: 12px">{{ formatDateTime(o.created_at) }}</td>
              <td class="muted">{{ o.items.length }}</td>
              <td class="num">{{ formatCents(o.total_cents) }}</td>
            </tr>
          </tbody>
        </table>
      </section>

      <div class="col-12 cross">+ + + + + + + + + + + +</div>
    </div>
  </div>
</template>
