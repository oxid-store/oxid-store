<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { apiRequest, formatCents, type AuditLogEntry, type Paginated } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'

const props = defineProps<{
  entityType?: string
  entityIds: string[]
  title?: string
}>()

const entries = ref<AuditLogEntry[]>([])
const total = ref(0)
const loading = ref(true)
const forbidden = ref(false)
const error = ref('')

const idsParam = computed(() => props.entityIds.filter(Boolean).join(','))

const browseLink = computed(() => {
  const qs = new URLSearchParams()
  if (props.entityType) qs.set('entity_type', props.entityType)
  if (props.entityIds[0]) qs.set('entity_id', props.entityIds[0])
  return `/audit-logs?${qs.toString()}`
})

function isDiffObj(val: unknown): val is { before: unknown; after: unknown } {
  return (
    typeof val === 'object' &&
    val !== null &&
    !Array.isArray(val) &&
    'before' in val &&
    'after' in val
  )
}

function formatFieldVal(key: string, val: unknown): string {
  if (val === null || val === undefined) return '—'
  if (typeof val === 'number' && key.endsWith('_cents')) {
    return formatCents(val)
  }
  if (typeof val === 'boolean') return val ? 'true' : 'false'
  if (typeof val === 'object') return JSON.stringify(val)
  return String(val)
}

function summarizeChanges(entry: AuditLogEntry): { key: string; text: string }[] {
  const out: { key: string; text: string }[] = []
  const c = entry.changes || {}

  if (entry.action === 'variant.stock_change') {
    const sku = typeof c.sku === 'string' ? c.sku : null
    const reason = typeof c.reason === 'string' ? c.reason : ''
    const delta = typeof c.delta === 'number' ? c.delta : 0
    const resDelta = typeof c.reserved_delta === 'number' ? c.reserved_delta : 0
    if (sku) out.push({ key: 'sku', text: sku })
    if (reason) out.push({ key: 'reason', text: reason })
    if (delta !== 0) {
      const stockDiff = c.stock_quantity
      const suffix = isDiffObj(stockDiff)
        ? ` (${stockDiff.before} → ${stockDiff.after})`
        : ''
      out.push({ key: 'stock', text: `${delta > 0 ? `+${delta}` : delta}${suffix}` })
    }
    if (resDelta !== 0) {
      const resDiff = c.reserved_quantity
      const suffix = isDiffObj(resDiff) ? ` (${resDiff.before} → ${resDiff.after})` : ''
      out.push({ key: 'reserved', text: `${resDelta > 0 ? `+${resDelta}` : resDelta}${suffix}` })
    }
    return out
  }

  for (const [k, v] of Object.entries(c)) {
    if (k === 'product_id') continue
    if (isDiffObj(v)) {
      out.push({
        key: k,
        text: `${formatFieldVal(k, v.before)} → ${formatFieldVal(k, v.after)}`,
      })
    } else {
      out.push({ key: k, text: formatFieldVal(k, v) })
    }
  }
  return out
}

async function reload() {
  if (!idsParam.value) {
    entries.value = []
    total.value = 0
    loading.value = false
    return
  }
  loading.value = true
  error.value = ''
  forbidden.value = false
  try {
    const qs = new URLSearchParams({
      entity_id: idsParam.value,
      per_page: '15',
      page: '1',
    })
    if (props.entityType) qs.set('entity_type', props.entityType)
    const res = await apiRequest<Paginated<AuditLogEntry>>(`/api/v1/admin/audit-logs?${qs}`)
    entries.value = res.items
    total.value = res.total
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err)
    if (msg.toLowerCase().includes('admin role') || msg.includes('403')) {
      forbidden.value = true
    } else {
      error.value = msg
    }
  } finally {
    loading.value = false
  }
}

watch(idsParam, reload)
onMounted(reload)

defineExpose({ reload })
</script>

<template>
  <section class="card col-12" style="display: grid; gap: 14px">
    <div class="card__head" style="margin-bottom: 0">
      <span>{{ title || t('audit.historyTitle') }}</span>
      <div class="ob-row" style="gap: 10px">
        <span v-if="!forbidden" class="muted mono" style="font-size: 12px">{{ total }}</span>
        <button type="button" class="btn btn--sm" :disabled="loading" @click="reload">
          {{ t('audit.refresh') }}
        </button>
        <router-link v-if="!forbidden" :to="browseLink" class="btn btn--ghost btn--sm">
          {{ t('audit.viewAll') }}
        </router-link>
      </div>
    </div>

    <div v-if="loading" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>

    <p v-else-if="forbidden" class="muted" style="margin: 0; font-size: 13px">
      {{ t('audit.adminOnly') }}
    </p>

    <p v-else-if="error" style="margin: 0; font-size: 13px; color: var(--color-primary)">
      {{ error }}
    </p>

    <p v-else-if="entries.length === 0" class="muted" style="margin: 0; font-size: 13px">
      {{ t('audit.empty') }}
    </p>

    <div v-else style="overflow-x: auto">
      <table class="table">
        <thead>
          <tr>
            <th>{{ t('audit.colDate') }}</th>
            <th>{{ t('audit.colActor') }}</th>
            <th>{{ t('audit.colAction') }}</th>
            <th>{{ t('audit.colChanges') }}</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="entry in entries" :key="entry.id">
            <td class="mono" style="white-space: nowrap; font-size: 12px">
              {{ formatDateTime(entry.created_at) }}
            </td>
            <td>
              <div style="font-size: 13px">{{ entry.actor_label }}</div>
              <div class="muted mono" style="font-size: 11px">
                {{ entry.actor_type }}<span v-if="entry.ip"> · {{ entry.ip }}</span>
              </div>
            </td>
            <td>
              <span class="tag">{{ entry.action }}</span>
            </td>
            <td>
              <div class="audit-diff">
                <span
                  v-for="item in summarizeChanges(entry)"
                  :key="item.key"
                  class="audit-diff__item mono"
                >
                  <span class="muted">{{ item.key }}:</span> {{ item.text }}
                </span>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>

<style scoped>
.audit-diff {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 12px;
  font-size: 12px;
}
.audit-diff__item {
  word-break: break-word;
}
</style>
