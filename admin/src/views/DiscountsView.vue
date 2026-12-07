<script setup lang="ts">
import { computed, nextTick, onMounted, reactive, ref } from 'vue'
import { apiRequest, formatCents, type DiscountModel } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import type { SortOrder } from '../lib/orderStatus'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import MoneyInput from '../components/MoneyInput.vue'
import SortTh from '../components/SortTh.vue'
import PagerBar from '../components/PagerBar.vue'
import { confirmDanger } from '../lib/confirm'

type DiscountType = 'percentage' | 'fixed_amount' | 'free_shipping'

const PER_PAGE = 15

const discounts = ref<DiscountModel[]>([])
const loading = ref(true)
const saving = ref(false)
const { error, feedback, showError, showSuccess, clear } = useFeedback()
const sort = ref('created_at')
const order = ref<SortOrder>('desc')
const page = ref(1)
const editingId = ref<string | null>(null)
const moneyInvalid = ref(false)
const formEl = ref<HTMLElement | null>(null)

const form = reactive({
  code: '',
  name: '',
  discount_type: 'percentage' as DiscountType,
  percent: 10 as number | null,
  fixedCents: null as number | null,
  minOrderCents: null as number | null,
  maxUses: '' as string | number,
  startsAt: '',
  endsAt: '',
})

function resetForm() {
  editingId.value = null
  form.code = ''
  form.name = ''
  form.discount_type = 'percentage'
  form.percent = 10
  form.fixedCents = null
  form.minOrderCents = null
  form.maxUses = ''
  form.startsAt = ''
  form.endsAt = ''
}

function toLocalInput(iso: string | null): string {
  if (!iso) return ''
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return ''
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`
}

function fromLocalInput(value: string): string | null {
  if (!value) return null
  const d = new Date(value)
  return Number.isNaN(d.getTime()) ? null : d.toISOString()
}

function formatDiscountValue(d: DiscountModel): string {
  if (d.discount_type === 'percentage') return `${d.value}%`
  if (d.discount_type === 'fixed_amount') return formatCents(d.value)
  return t('discounts.typeFreeShipping')
}

function validity(d: DiscountModel): 'inactive' | 'scheduled' | 'expired' | 'active' {
  const now = Date.now()
  if (!d.is_active) return 'inactive'
  if (d.starts_at && new Date(d.starts_at).getTime() > now) return 'scheduled'
  if (d.ends_at && new Date(d.ends_at).getTime() < now) return 'expired'
  return 'active'
}

const sorted = computed(() => {
  const dir = order.value === 'asc' ? 1 : -1
  const list = [...discounts.value]
  list.sort((a, b) => {
    switch (sort.value) {
      case 'code':
        return dir * a.code.localeCompare(b.code)
      case 'uses_count':
        return dir * (a.uses_count - b.uses_count)
      case 'is_active':
        return dir * (Number(a.is_active) - Number(b.is_active))
      default:
        return dir * (new Date(a.created_at).getTime() - new Date(b.created_at).getTime())
    }
  })
  return list
})

const pageRows = computed(() => sorted.value.slice((page.value - 1) * PER_PAGE, page.value * PER_PAGE))

function toggleSort(column: string) {
  if (sort.value === column) order.value = order.value === 'asc' ? 'desc' : 'asc'
  else {
    sort.value = column
    order.value = column === 'code' ? 'asc' : 'desc'
  }
  page.value = 1
}

async function loadDiscounts() {
  loading.value = true
  try {
    discounts.value = await apiRequest<DiscountModel[]>('/api/v1/admin/discounts')
    const lastPage = Math.max(1, Math.ceil(discounts.value.length / PER_PAGE))
    if (page.value > lastPage) page.value = lastPage
  } catch (err) {
    showError(err)
  } finally {
    loading.value = false
  }
}

function startEdit(d: DiscountModel) {
  editingId.value = d.id
  form.code = d.code
  form.name = d.name
  form.discount_type = d.discount_type
  form.percent = d.discount_type === 'percentage' ? d.value : 10
  form.fixedCents = d.discount_type === 'fixed_amount' ? d.value : null
  form.minOrderCents = d.min_order_cents || null
  form.maxUses = d.max_uses ?? ''
  form.startsAt = toLocalInput(d.starts_at)
  form.endsAt = toLocalInput(d.ends_at)
  nextTick(() => {
    formEl.value?.scrollIntoView({ behavior: 'smooth', block: 'start' })
    document.getElementById('disc-code')?.focus()
  })
}

async function submitDiscount() {
  clear()
  if (moneyInvalid.value) return
  const value =
    form.discount_type === 'fixed_amount'
      ? (form.fixedCents ?? 0)
      : form.discount_type === 'percentage'
        ? Math.round(Number(form.percent) || 0)
        : 0
  const maxUses = form.maxUses === '' || form.maxUses === null ? null : Number(form.maxUses)
  const startsAt = fromLocalInput(form.startsAt)
  const endsAt = fromLocalInput(form.endsAt)
  if (startsAt && endsAt && new Date(endsAt) < new Date(startsAt)) {
    showError(t('discounts.datesInvalid'))
    return
  }

  const payload = {
    code: form.code,
    name: form.name,
    discount_type: form.discount_type,
    value,
    min_order_cents: form.minOrderCents ?? 0,
    max_uses: maxUses,
    starts_at: startsAt,
    ends_at: endsAt,
  }

  saving.value = true
  try {
    if (editingId.value) {
      await apiRequest(`/api/v1/admin/discounts/${editingId.value}`, {
        method: 'PUT',
        body: JSON.stringify(payload),
      })
      showSuccess(t('discounts.updated'))
    } else {
      await apiRequest('/api/v1/admin/discounts', { method: 'POST', body: JSON.stringify(payload) })
      showSuccess(t('discounts.created'))
    }
    resetForm()
    await loadDiscounts()
  } catch (err) {
    showError(err)
  } finally {
    saving.value = false
  }
}

async function toggleDiscount(d: DiscountModel) {
  clear()
  try {
    await apiRequest(`/api/v1/admin/discounts/${d.id}/toggle`, {
      method: 'PATCH',
      body: JSON.stringify({ is_active: !d.is_active }),
    })
    await loadDiscounts()
  } catch (err) {
    showError(err)
  }
}

async function removeDiscount(d: DiscountModel) {
  if (!await confirmDanger(t('discounts.confirmDelete', { code: d.code }))) return
  clear()
  try {
    await apiRequest(`/api/v1/admin/discounts/${d.id}`, { method: 'DELETE' })
    if (editingId.value === d.id) resetForm()
    showSuccess(t('discounts.deleted'))
    await loadDiscounts()
  } catch (err) {
    showError(err)
  }
}

onMounted(loadDiscounts)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('discounts.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('nav.discounts') }}</h1>
      </div>
      <span class="label mono">{{ discounts.length }} {{ t('common.items') }}</span>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <section ref="formEl" class="card">
      <div class="card__head">
        <span>{{ editingId ? t('discounts.editCard') : t('discounts.newCard') }}</span>
        <button v-if="editingId" type="button" class="btn btn--ghost btn--sm" @click="resetForm">
          {{ t('common.cancel') }}
        </button>
      </div>
      <form class="disc-form" @submit.prevent="submitDiscount">
        <div class="ob-grid-4">
          <div class="field-wrap">
            <label class="label" for="disc-code">{{ t('discounts.fieldCode') }}</label>
            <input id="disc-code" v-model="form.code" required placeholder="BEMVINDO10" class="field mono" />
          </div>
          <div class="field-wrap">
            <label class="label" for="disc-name">{{ t('discounts.fieldName') }}</label>
            <input id="disc-name" v-model="form.name" required :placeholder="t('discounts.placeholderName')" class="field" />
          </div>
          <div class="field-wrap">
            <label class="label" for="disc-type">{{ t('discounts.fieldType') }}</label>
            <select id="disc-type" v-model="form.discount_type" class="field">
              <option value="percentage">{{ t('discounts.typePercentage') }}</option>
              <option value="fixed_amount">{{ t('discounts.typeFixed') }}</option>
              <option value="free_shipping">{{ t('discounts.typeFreeShipping') }}</option>
            </select>
          </div>
          <div class="field-wrap">
            <label class="label" for="disc-value">
              {{ form.discount_type === 'percentage' ? t('discounts.valuePercent') : t('discounts.fieldValue') }}
            </label>
            <input
              v-if="form.discount_type === 'percentage'"
              id="disc-value"
              v-model.number="form.percent"
              type="number"
              min="1"
              max="100"
              step="1"
              required
              class="field mono"
            />
            <MoneyInput
              v-else-if="form.discount_type === 'fixed_amount'"
              id="disc-value"
              v-model="form.fixedCents"
              required
              @invalid="moneyInvalid = $event"
            />
            <input v-else id="disc-value" disabled class="field mono" value="—" />
          </div>
        </div>

        <div class="ob-grid-4" style="align-items: end">
          <div class="field-wrap">
            <label class="label" for="disc-min">{{ t('discounts.fieldMin') }}</label>
            <MoneyInput id="disc-min" v-model="form.minOrderCents" @invalid="moneyInvalid = $event" />
          </div>
          <div class="field-wrap">
            <label class="label" for="disc-max">{{ t('discounts.fieldMaxUses') }}</label>
            <input id="disc-max" v-model="form.maxUses" type="number" min="1" placeholder="100" class="field mono" />
          </div>
          <div class="field-wrap">
            <label class="label" for="disc-start">{{ t('discounts.fieldStarts') }}</label>
            <input id="disc-start" v-model="form.startsAt" type="datetime-local" class="field mono" />
          </div>
          <div class="field-wrap">
            <label class="label" for="disc-end">{{ t('discounts.fieldEnds') }}</label>
            <input id="disc-end" v-model="form.endsAt" type="datetime-local" class="field mono" />
          </div>
        </div>

        <div class="disc-submit">
          <button type="submit" class="btn btn--primary" :disabled="saving || moneyInvalid">
            {{ editingId ? t('discounts.saveBtn') : t('discounts.createBtn') }}
          </button>
        </div>
      </form>
    </section>

    <div v-if="loading && discounts.length === 0" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <section v-else class="card">
      <div class="card__head"><span>{{ t('discounts.listCard') }}</span></div>
      <p v-if="discounts.length === 0" class="muted">{{ t('discounts.empty') }}</p>
      <template v-else>
        <div class="disc-scroll">
          <table class="table">
            <thead>
              <tr>
                <SortTh :label="t('discounts.colCode')" column="code" :sort="sort" :order="order" @sort="toggleSort" />
                <th>{{ t('discounts.colCampaign') }}</th>
                <th>{{ t('discounts.colDiscount') }}</th>
                <th>{{ t('discounts.colMin') }}</th>
                <SortTh :label="t('discounts.colUses')" column="uses_count" :sort="sort" :order="order" @sort="toggleSort" />
                <th>{{ t('discounts.colValidity') }}</th>
                <SortTh :label="t('discounts.colStatus')" column="is_active" :sort="sort" :order="order" @sort="toggleSort" />
                <th class="num">{{ t('collections.colActions') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="d in pageRows" :key="d.id">
                <td class="mono" style="color: var(--color-white)">{{ d.code }}</td>
                <td>{{ d.name }}</td>
                <td class="mono">{{ formatDiscountValue(d) }}</td>
                <td class="mono muted">{{ formatCents(d.min_order_cents) }}</td>
                <td class="mono muted">{{ d.uses_count }} / {{ d.max_uses ?? '∞' }}</td>
                <td class="mono muted disc-small">
                  <template v-if="d.starts_at || d.ends_at">
                    {{ d.starts_at ? formatDateTime(d.starts_at) : '…' }} →
                    {{ d.ends_at ? formatDateTime(d.ends_at) : '…' }}
                  </template>
                  <template v-else>—</template>
                </td>
                <td>
                  <div class="disc-status">
                    <button
                      type="button"
                      class="toggle"
                      role="switch"
                      :aria-checked="d.is_active"
                      :aria-label="t('discounts.toggleActive', { code: d.code })"
                      @click="toggleDiscount(d)"
                    ></button>
                    <span v-if="validity(d) === 'scheduled' || validity(d) === 'expired'" class="tag">
                      {{ t(`discounts.state.${validity(d)}`) }}
                    </span>
                  </div>
                </td>
                <td class="num">
                  <div class="disc-actions">
                    <button type="button" class="btn btn--sm" @click="startEdit(d)">{{ t('collections.edit') }}</button>
                    <button type="button" class="btn btn--ghost btn--sm" @click="removeDiscount(d)">
                      {{ t('common.delete') }}
                    </button>
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
        <PagerBar v-model:page="page" :per-page="PER_PAGE" :total="discounts.length" />
      </template>
    </section>
  </div>
</template>

<style scoped>
.disc-form { display: grid; gap: 14px; }
.disc-submit { display: flex; justify-content: flex-end; }
.disc-scroll { overflow-x: auto; }
.disc-small { font-size: 12px; white-space: nowrap; }
.disc-status { display: flex; align-items: center; gap: 10px; }
.disc-actions { display: flex; justify-content: flex-end; gap: 8px; }
</style>
