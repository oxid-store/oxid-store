<script setup lang="ts">
import { computed, nextTick, onMounted, reactive, ref } from 'vue'
import { apiRequest, formatCents, type CollectionModel, type DiscountModel, type Paginated, type ProductDetail } from '../lib/api'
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

type ScopeKind = 'all' | 'product' | 'tag' | 'collection'
type ScopeItem = { kind: 'product' | 'tag' | 'collection'; target: string; label: string }

const scopeKind = ref<ScopeKind>('all')
const scopeItems = ref<ScopeItem[]>([])
const productQuery = ref('')
const productResults = ref<ProductDetail[]>([])
const tagDraft = ref('')
const collections = ref<CollectionModel[]>([])
const collectionPick = ref('')
let searchTimer: ReturnType<typeof setTimeout> | undefined

function addScope(item: ScopeItem) {
  if (!scopeItems.value.some((s) => s.kind === item.kind && s.target === item.target)) scopeItems.value.push(item)
}

function onScopeKind() {
  scopeItems.value = scopeItems.value.filter((s) => s.kind === scopeKind.value)
  productQuery.value = ''
  productResults.value = []
}

function searchProducts() {
  clearTimeout(searchTimer)
  const q = productQuery.value.trim()
  if (!q) {
    productResults.value = []
    return
  }
  searchTimer = setTimeout(async () => {
    try {
      const res = await apiRequest<Paginated<ProductDetail>>(
        `/api/v1/admin/products?per_page=8&search=${encodeURIComponent(q)}`,
      )
      productResults.value = res.items
    } catch (err) {
      showError(err)
    }
  }, 250)
}

function pickProduct(p: ProductDetail) {
  addScope({ kind: 'product', target: p.id, label: p.title })
  productQuery.value = ''
  productResults.value = []
}

// Accepts one tag or a pasted comma separated list. The server turns the name into its slug.
function addTags() {
  for (const raw of tagDraft.value.split(',')) {
    const name = raw.trim()
    if (name) addScope({ kind: 'tag', target: name, label: name })
  }
  tagDraft.value = ''
}

function pickCollection() {
  const c = collections.value.find((x) => x.id === collectionPick.value)
  if (c) addScope({ kind: 'collection', target: c.id, label: c.name })
  collectionPick.value = ''
}

function scopeSummary(d: DiscountModel): string {
  if (!d.scope?.length) return t('discounts.scopeAll')
  return d.scope.map((s) => `${t(`discounts.kind${s.kind[0].toUpperCase()}${s.kind.slice(1)}`)}: ${s.label}`).join(', ')
}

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
  firstOrderOnly: false,
  maxPerCustomer: '' as string | number,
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
  form.firstOrderOnly = false
  form.maxPerCustomer = ''
  scopeKind.value = 'all'
  scopeItems.value = []
  productQuery.value = ''
  productResults.value = []
  tagDraft.value = ''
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
  form.firstOrderOnly = d.first_order_only
  form.maxPerCustomer = d.max_uses_per_customer ?? ''
  scopeKind.value = d.scope?.length ? d.scope[0].kind : 'all'
  scopeItems.value = (d.scope ?? []).filter((s) => s.kind === scopeKind.value).map((s) => ({ ...s }))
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
  const maxPerCustomer =
    form.maxPerCustomer === '' || form.maxPerCustomer === null ? null : Math.round(Number(form.maxPerCustomer))
  if (maxPerCustomer !== null && !(maxPerCustomer >= 1)) {
    showError(t('discounts.perCustomerInvalid'))
    return
  }
  const startsAt = fromLocalInput(form.startsAt)
  const endsAt = fromLocalInput(form.endsAt)
  if (startsAt && endsAt && new Date(endsAt) < new Date(startsAt)) {
    showError(t('discounts.datesInvalid'))
    return
  }

  if (scopeKind.value !== 'all' && scopeItems.value.length === 0) {
    showError(t('discounts.scopeEmpty'))
    return
  }

  const payload = {
    scope: scopeKind.value === 'all' ? [] : scopeItems.value.map((s) => ({ kind: s.kind, target: s.target })),
    code: form.code,
    name: form.name,
    discount_type: form.discount_type,
    value,
    min_order_cents: form.minOrderCents ?? 0,
    max_uses: maxUses,
    starts_at: startsAt,
    ends_at: endsAt,
    first_order_only: form.firstOrderOnly,
    max_uses_per_customer: maxPerCustomer,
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

onMounted(async () => {
  loadDiscounts()
  try {
    collections.value = await apiRequest<CollectionModel[]>('/api/v1/admin/collections')
  } catch (err) {
    showError(err)
  }
})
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

        <div class="ob-grid-4" style="align-items: end">
          <div class="field-wrap">
            <label class="label" id="disc-first-label">{{ t('discounts.fieldFirstOrder') }}</label>
            <button
              type="button"
              class="toggle"
              role="switch"
              aria-labelledby="disc-first-label"
              :aria-checked="form.firstOrderOnly"
              @click="form.firstOrderOnly = !form.firstOrderOnly"
            ></button>
          </div>
          <div class="field-wrap">
            <label class="label" for="disc-per-customer">{{ t('discounts.fieldPerCustomer') }}</label>
            <input id="disc-per-customer" v-model="form.maxPerCustomer" type="number" min="1" step="1" placeholder="1" class="field mono" />
          </div>
        </div>
        <p class="muted disc-small disc-wrap">{{ t('discounts.buyerHint') }}</p>

        <div class="field-wrap">
          <label class="label" for="disc-scope">{{ t('discounts.fieldScope') }}</label>
          <select id="disc-scope" v-model="scopeKind" class="field" @change="onScopeKind">
            <option value="all">{{ t('discounts.scopeAll') }}</option>
            <option value="product">{{ t('discounts.scopeProducts') }}</option>
            <option value="tag">{{ t('discounts.scopeTags') }}</option>
            <option value="collection">{{ t('discounts.scopeCollections') }}</option>
          </select>
          <template v-if="scopeKind !== 'all'">
            <ul v-if="scopeItems.length" class="disc-chips">
              <li v-for="(item, i) in scopeItems" :key="item.kind + item.target">
                <span class="tag">{{ item.label }}</span>
                <button
                  type="button"
                  class="btn btn--ghost btn--sm"
                  :aria-label="t('discounts.removeScope', { name: item.label })"
                  @click="scopeItems.splice(i, 1)"
                >
                  ×
                </button>
              </li>
            </ul>
            <div v-if="scopeKind === 'product'" class="disc-picker">
              <input v-model="productQuery" class="field" :placeholder="t('discounts.searchProduct')" @input="searchProducts" />
              <ul v-if="productResults.length" class="disc-results">
                <li v-for="p in productResults" :key="p.id">
                  <button type="button" class="btn btn--ghost btn--sm" @click="pickProduct(p)">{{ p.title }}</button>
                </li>
              </ul>
            </div>
            <input
              v-else-if="scopeKind === 'tag'"
              v-model="tagDraft"
              class="field"
              :placeholder="t('discounts.tagPlaceholder')"
              @keydown.enter.prevent="addTags"
              @blur="addTags"
            />
            <select v-else v-model="collectionPick" class="field" @change="pickCollection">
              <option value="">{{ t('discounts.pickCollection') }}</option>
              <option v-for="c in collections" :key="c.id" :value="c.id">{{ c.name }}</option>
            </select>
            <p class="muted disc-small">{{ t('discounts.scopeHint') }}</p>
          </template>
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
                <th>{{ t('discounts.colScope') }}</th>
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
                <td class="disc-small-wrap">{{ scopeSummary(d) }}</td>
                <td class="mono muted">{{ formatCents(d.min_order_cents) }}</td>
                <td class="mono muted">
                  {{ d.uses_count }} / {{ d.max_uses ?? '∞' }}
                  <div v-if="d.first_order_only || d.max_uses_per_customer" class="disc-rules">
                    <span v-if="d.first_order_only" class="tag">{{ t('discounts.tagFirstOrder') }}</span>
                    <span v-if="d.max_uses_per_customer" class="tag">{{ t('discounts.tagPerCustomer', { n: d.max_uses_per_customer }) }}</span>
                  </div>
                </td>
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
.disc-chips { display: flex; flex-wrap: wrap; gap: 8px; list-style: none; padding: 0; margin: 8px 0; }
.disc-chips li { display: flex; align-items: center; gap: 4px; }
.disc-picker { display: grid; gap: 6px; }
.disc-results { list-style: none; padding: 0; margin: 0; display: flex; flex-wrap: wrap; gap: 6px; }
.disc-small-wrap { font-size: 12px; max-width: 260px; }
.disc-wrap { white-space: normal; }
.disc-rules { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 4px; }
.disc-actions { display: flex; justify-content: flex-end; gap: 8px; }
</style>
