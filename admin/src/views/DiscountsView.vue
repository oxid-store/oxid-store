<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { apiRequest, formatCents, type DiscountModel } from '../lib/api'
import { t } from '../lib/i18n'

const discounts = ref<DiscountModel[]>([])
const loading = ref(true)
const error = ref('')
const feedback = ref('')

const form = reactive({
  code: '',
  name: '',
  discount_type: 'percentage' as 'percentage' | 'fixed_amount' | 'free_shipping',
  valueInput: '10',
  minOrderBrl: '0',
  maxUses: '' as string | number,
})

function formatDiscountValue(d: DiscountModel): string {
  if (d.discount_type === 'percentage') return `${d.value}%`
  if (d.discount_type === 'fixed_amount') return formatCents(d.value)
  return 'Frete Grátis'
}

async function loadDiscounts() {
  loading.value = true
  error.value = ''
  try {
    discounts.value = await apiRequest<DiscountModel[]>('/api/v1/admin/discounts')
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
}

async function createDiscount() {
  error.value = ''
  feedback.value = ''
  const rawVal = Number(form.valueInput.replace(',', '.'))
  const value =
    form.discount_type === 'fixed_amount'
      ? Math.round(rawVal * 100)
      : form.discount_type === 'percentage'
        ? Math.round(rawVal)
        : 0

  const minCents = Math.round(Number(form.minOrderBrl.replace(',', '.') || '0') * 100)
  const maxUses = form.maxUses === '' ? null : Number(form.maxUses)

  try {
    await apiRequest('/api/v1/admin/discounts', {
      method: 'POST',
      body: JSON.stringify({
        code: form.code,
        name: form.name,
        discount_type: form.discount_type,
        value,
        min_order_cents: minCents,
        max_uses: maxUses,
      }),
    })
    form.code = ''
    form.name = ''
    form.maxUses = ''
    feedback.value = 'Cupom criado com sucesso.'
    await loadDiscounts()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function toggleDiscount(d: DiscountModel) {
  try {
    await apiRequest(`/api/v1/admin/discounts/${d.id}/toggle`, {
      method: 'PATCH',
      body: JSON.stringify({ is_active: !d.is_active }),
    })
    await loadDiscounts()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function removeDiscount(d: DiscountModel) {
  if (!confirm(`Excluir cupom "${d.code}"?`)) return
  try {
    await apiRequest(`/api/v1/admin/discounts/${d.id}`, { method: 'DELETE' })
    feedback.value = 'Cupom excluído.'
    await loadDiscounts()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

onMounted(loadDiscounts)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">04 / PROMOÇÕES &amp; CUPONS</div>
        <h1 class="display display--md">{{ t('nav.discounts') }}</h1>
      </div>
      <span class="label mono">{{ discounts.length }} {{ t('common.items') }}</span>
    </header>

    <div v-if="error" class="toast">
      <span class="toast__key">{{ t('common.error') }}</span>
      <span>{{ error }}</span>
    </div>
    <div v-if="feedback" class="toast">
      <span class="toast__key">{{ t('common.sync') }}</span>
      <span>{{ feedback }}</span>
    </div>

    <section class="card">
      <div class="card__head"><span>NOVO CUPOM DE DESCONTO</span><span>01</span></div>
      <form style="display: grid; gap: 14px" @submit.prevent="createDiscount">
        <div class="ob-grid-4">
          <div class="field-wrap">
            <label class="label">Código</label>
            <input v-model="form.code" required placeholder="BEMVINDO10" class="field mono" />
          </div>
          <div class="field-wrap">
            <label class="label">Nome da campanha</label>
            <input v-model="form.name" required placeholder="Boas-vindas 10%" class="field" />
          </div>
          <div class="field-wrap">
            <label class="label">Tipo</label>
            <select v-model="form.discount_type" class="field">
              <option value="percentage">Porcentagem (%)</option>
              <option value="fixed_amount">Valor fixo (R$)</option>
              <option value="free_shipping">Frete Grátis</option>
            </select>
          </div>
          <div class="field-wrap">
            <label class="label">
              {{ form.discount_type === 'percentage' ? 'Desconto (%)' : form.discount_type === 'fixed_amount' ? 'Valor (R$)' : 'Valor' }}
            </label>
            <input
              v-model="form.valueInput"
              :disabled="form.discount_type === 'free_shipping'"
              class="field mono"
            />
          </div>
        </div>

        <div class="ob-grid-4" style="align-items: end">
          <div class="field-wrap">
            <label class="label">Pedido Mínimo (R$)</label>
            <input v-model="form.minOrderBrl" placeholder="0.00" class="field mono" />
          </div>
          <div class="field-wrap">
            <label class="label">Limite de Usos (vazio = ilimitado)</label>
            <input v-model="form.maxUses" type="number" min="1" placeholder="100" class="field mono" />
          </div>
          <div></div>
          <button type="submit" class="btn btn--primary">+ Criar Cupom</button>
        </div>
      </form>
    </section>

    <div v-if="loading" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <section v-else class="card">
      <div class="card__head"><span>CUPONS ATIVOS &amp; HISTÓRICO</span><span>02</span></div>
      <p v-if="discounts.length === 0" class="muted">Nenhum cupom cadastrado ainda.</p>
      <table v-else class="table">
        <thead>
          <tr>
            <th>Código</th>
            <th>Campanha</th>
            <th>Desconto</th>
            <th>Mínimo</th>
            <th>Usos</th>
            <th>Status</th>
            <th class="num">Ações</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="d in discounts" :key="d.id">
            <td class="mono" style="color: var(--color-white)">{{ d.code }}</td>
            <td>{{ d.name }}</td>
            <td class="mono">{{ formatDiscountValue(d) }}</td>
            <td class="mono muted">{{ formatCents(d.min_order_cents) }}</td>
            <td class="mono muted">{{ d.uses_count }} / {{ d.max_uses ?? '∞' }}</td>
            <td>
              <button
                type="button"
                class="toggle"
                role="switch"
                :aria-checked="d.is_active"
                @click="toggleDiscount(d)"
              ></button>
            </td>
            <td class="num">
              <button type="button" class="btn btn--ghost btn--sm" @click="removeDiscount(d)">
                {{ t('common.delete') }}
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </section>

    <div class="cross">+ + + + + + + + + + + +</div>
  </div>
</template>
