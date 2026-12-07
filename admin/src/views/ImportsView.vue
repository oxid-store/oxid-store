<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { apiRequest, isOwner, type CatalogImport } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import { confirmDanger } from '../lib/confirm'

const imports = ref<CatalogImport[]>([])
const open = ref<CatalogImport | null>(null)
const loading = ref(true)
const busy = ref(false)
const { error, feedback, showError, showSuccess, clear } = useFeedback()

const COUNTS = ['new_products', 'new_variants', 'updates', 'unchanged', 'refused', 'warnings'] as const

async function load() {
  try {
    imports.value = await apiRequest<CatalogImport[]>('/api/v1/admin/imports')
  } catch (err) {
    showError(err)
  } finally {
    loading.value = false
  }
}

async function show(id: string) {
  clear()
  try {
    open.value = await apiRequest<CatalogImport>(`/api/v1/admin/imports/${id}`)
  } catch (err) {
    showError(err)
  }
}

async function run(action: 'apply' | 'revert') {
  const current = open.value
  if (!current || !await confirmDanger(t(action === 'apply' ? 'imp.confirmApply' : 'imp.confirmRevert'))) return
  clear()
  busy.value = true
  try {
    open.value = await apiRequest<CatalogImport>(`/api/v1/admin/imports/${current.import_id}/${action}`, {
      method: 'POST',
      body: JSON.stringify({ confirmation_code: current.confirmation_code }),
    })
    showSuccess(t(open.value.status === 'applying' || open.value.status === 'reverting' ? 'imp.running' : 'imp.done'))
    await load()
  } catch (err) {
    showError(err)
    // A loja mudou desde a prévia: mostra a nova.
    open.value = await apiRequest<CatalogImport>(`/api/v1/admin/imports/${current.import_id}`).catch(() => current)
  } finally {
    busy.value = false
  }
}

function describe(row: NonNullable<CatalogImport['rows']>[number]) {
  return [
    ...Object.entries(row.values ?? {}).map(([field, value]) => `${field}: ${JSON.stringify(value)}`),
    ...Object.entries(row.changes ?? {}).map(([field, [before, after]]) => `${field}: ${JSON.stringify(before)} → ${JSON.stringify(after)}`),
  ].join(' | ')
}

let timer: ReturnType<typeof setInterval>
onMounted(() => {
  load()
  timer = setInterval(() => {
    const status = open.value?.status
    if (status === 'applying' || status === 'reverting') {
      show(open.value!.import_id)
      load()
    }
  }, 4000)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('nav.group.catalog') }}</div>
        <h1 class="display display--md">{{ t('nav.imports') }}</h1>
      </div>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <section class="card">
      <p v-if="loading" class="muted">{{ t('common.loading') }}</p>
      <div v-else-if="!imports.length" class="ob-page" style="gap: 10px">
        <p style="margin: 0">{{ t('imp.empty') }}</p>
        <p class="muted" style="margin: 0">{{ t('imp.how') }}</p>
        <div><router-link to="/ai" class="btn btn--sm">{{ t('imp.connect') }}</router-link></div>
      </div>
      <ul v-else class="list">
        <li v-for="item in imports" :key="item.import_id">
          <button type="button" class="btn btn--ghost btn--sm" :aria-expanded="open?.import_id === item.import_id" @click="show(item.import_id)">{{ item.source }}</button>
          <span class="ob-row">
            <span class="muted" style="font-size: 12px">{{ item.created_by }}</span>
            <span class="mono muted" style="font-size: 12px">{{ formatDateTime(item.created_at) }}</span>
            <span class="status" :class="{ 'status--on': item.status === 'applied' }">{{ t(`imp.status.${item.status}`) }}</span>
          </span>
        </li>
      </ul>
    </section>

    <section v-if="open" class="card" style="display: grid; gap: 16px">
      <div class="card__head"><span>{{ open.source }}</span><span>{{ t(`imp.status.${open.status}`) }}</span></div>

      <div v-if="open.summary || open.result" class="ob-row" style="flex-wrap: wrap">
        <span v-for="key in COUNTS" :key="key" class="tag">{{ t(`imp.count.${key}`) }}: {{ (open.summary ?? open.result)?.[key] ?? 0 }}</span>
      </div>

      <template v-if="open.status === 'preview'">
        <div class="table-wrap" style="overflow-x: auto">
          <table class="table">
            <thead><tr><th>#</th><th>SKU</th><th>{{ t('imp.product') }}</th><th>{{ t('imp.action') }}</th><th>{{ t('imp.details') }}</th></tr></thead>
            <tbody>
              <tr v-for="row in open.rows" :key="row.row">
                <td class="mono">{{ row.row }}</td>
                <td class="mono">{{ row.sku }}</td>
                <td>{{ row.product }}</td>
                <td><span class="tag">{{ t(`imp.act.${row.action}`) }}</span></td>
                <td style="font-size: 12px">
                  <div v-for="line in row.errors" :key="line" style="color: var(--color-primary)">{{ line }}</div>
                  <div v-for="line in row.warnings" :key="line">{{ line }}</div>
                  <div class="muted">{{ describe(row) }}</div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
        <p v-if="(open.matching_rows ?? 0) > (open.rows?.length ?? 0)" class="muted" style="margin: 0">{{ t('imp.more', { shown: open.rows?.length ?? 0, total: open.matching_rows ?? 0 }) }}</p>
        <div v-if="isOwner"><button type="button" class="btn btn--primary" :disabled="busy" @click="run('apply')">{{ t('imp.apply') }}</button></div>
      </template>

      <template v-else>
        <ul v-if="open.result?.failed?.length" class="list">
          <li v-for="f in open.result.failed" :key="f.row"><span class="mono">{{ f.row }} · {{ f.sku }}</span><span>{{ f.error }}</span></li>
        </ul>
        <ul v-if="open.result?.kept?.length" class="list">
          <li v-for="(k, i) in open.result.kept" :key="i">
            <router-link :to="`/products/${k.product_id}`" class="mono" style="color: var(--color-white)">{{ t('imp.kept') }}</router-link>
            <span>{{ k.reason }}</span>
          </li>
        </ul>
        <div v-if="isOwner && open.status === 'applied'"><button type="button" class="btn" :disabled="busy" @click="run('revert')">{{ t('imp.revert') }}</button></div>
      </template>
    </section>
  </div>
</template>
