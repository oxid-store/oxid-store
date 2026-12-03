<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { useRoute } from 'vue-router'
import { apiRequest, formatCents, type AuditLogEntry, type Paginated } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import PagerBar from '../components/PagerBar.vue'

const PER_PAGE = 25

const ENTITY_TYPES = [
  'product',
  'variant',
  'collection',
  'discount',
  'order',
  'customer',
  'settings',
  'plugin',
  'theme',
  'api_token',
]

const ACTOR_TYPES = ['admin_user', 'api_token', 'customer', 'system', 'plugin']

const route = useRoute()
const { error, feedback, showError, clear } = useFeedback()

const items = ref<AuditLogEntry[]>([])
const total = ref(0)
const page = ref(1)
const loading = ref(true)
const forbidden = ref(false)

const filters = reactive({
  entity_type: String(route.query.entity_type || ''),
  entity_id: String(route.query.entity_id || ''),
  actor_type: String(route.query.actor_type || ''),
  actor: String(route.query.actor || ''),
  action: String(route.query.action || ''),
  from: String(route.query.from || ''),
  to: String(route.query.to || ''),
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

function formatVal(key: string, val: unknown): string {
  if (val === null || val === undefined) return '—'
  if (typeof val === 'number' && key.endsWith('_cents')) return formatCents(val)
  if (typeof val === 'boolean') return val ? 'true' : 'false'
  if (typeof val === 'object') return JSON.stringify(val)
  return String(val)
}

function entityLink(entry: AuditLogEntry): string | null {
  if (entry.entity_type === 'product') return `/products/${entry.entity_id}`
  if (entry.entity_type === 'variant' && typeof entry.changes?.product_id === 'string') {
    return `/products/${entry.changes.product_id}`
  }
  if (entry.entity_type === 'order') return `/orders/${entry.entity_id}`
  if (entry.entity_type === 'customer') return `/customers/${entry.entity_id}`
  if (entry.entity_type === 'plugin') return `/plugins/${entry.entity_id}`
  if (entry.entity_type === 'settings') return '/settings'
  if (entry.entity_type === 'theme') return '/storefront'
  return null
}

function diffEntries(entry: AuditLogEntry): { key: string; text: string }[] {
  const c = entry.changes || {}
  const list: { key: string; text: string }[] = []
  for (const [k, v] of Object.entries(c)) {
    if (isDiffObj(v)) {
      list.push({ key: k, text: `${formatVal(k, v.before)} → ${formatVal(k, v.after)}` })
    } else {
      list.push({ key: k, text: formatVal(k, v) })
    }
  }
  return list
}

async function loadLogs() {
  loading.value = true
  forbidden.value = false
  clear()
  try {
    const qs = new URLSearchParams({
      page: String(page.value),
      per_page: String(PER_PAGE),
    })
    if (filters.entity_type) qs.set('entity_type', filters.entity_type)
    if (filters.entity_id.trim()) qs.set('entity_id', filters.entity_id.trim())
    if (filters.actor_type) qs.set('actor_type', filters.actor_type)
    if (filters.actor.trim()) qs.set('actor', filters.actor.trim())
    if (filters.action.trim()) qs.set('action', filters.action.trim())
    if (filters.from) qs.set('from', filters.from)
    if (filters.to) qs.set('to', filters.to)

    const res = await apiRequest<Paginated<AuditLogEntry>>(`/api/v1/admin/audit-logs?${qs}`)
    items.value = res.items
    total.value = res.total
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err)
    if (msg.toLowerCase().includes('admin role') || msg.includes('403')) {
      forbidden.value = true
    } else {
      showError(err)
    }
  } finally {
    loading.value = false
  }
}

function applyFilters() {
  page.value = 1
  loadLogs()
}

function resetFilters() {
  filters.entity_type = ''
  filters.entity_id = ''
  filters.actor_type = ''
  filters.actor = ''
  filters.action = ''
  filters.from = ''
  filters.to = ''
  page.value = 1
  loadLogs()
}

function changePage(next: number) {
  page.value = next
  loadLogs()
}

onMounted(loadLogs)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('audit.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('audit.title') }}</h1>
      </div>
      <span class="tag">{{ t('audit.readOnly') }}</span>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <section v-if="forbidden" class="card">
      <p class="muted" style="margin: 0">{{ t('audit.adminOnly') }}</p>
    </section>

    <template v-else>
      <section class="card">
        <form style="display: grid; gap: 14px" @submit.prevent="applyFilters">
          <div class="ob-grid-auto ob-grid-auto--sm">
            <div class="field-wrap">
              <label class="label" for="al-entity-type">{{ t('audit.filterEntityType') }}</label>
              <select id="al-entity-type" v-model="filters.entity_type" class="field">
                <option value="">{{ t('audit.all') }}</option>
                <option v-for="et in ENTITY_TYPES" :key="et" :value="et">{{ et }}</option>
              </select>
            </div>

            <div class="field-wrap">
              <label class="label" for="al-entity-id">{{ t('audit.filterEntityId') }}</label>
              <input
                id="al-entity-id"
                v-model="filters.entity_id"
                class="field mono"
                :placeholder="t('audit.filterEntityIdPh')"
              />
            </div>

            <div class="field-wrap">
              <label class="label" for="al-actor-type">{{ t('audit.filterActorType') }}</label>
              <select id="al-actor-type" v-model="filters.actor_type" class="field">
                <option value="">{{ t('audit.all') }}</option>
                <option v-for="at in ACTOR_TYPES" :key="at" :value="at">{{ at }}</option>
              </select>
            </div>

            <div class="field-wrap">
              <label class="label" for="al-actor">{{ t('audit.filterActor') }}</label>
              <input
                id="al-actor"
                v-model="filters.actor"
                class="field"
                :placeholder="t('audit.filterActorPh')"
              />
            </div>

            <div class="field-wrap">
              <label class="label" for="al-action">{{ t('audit.filterAction') }}</label>
              <input
                id="al-action"
                v-model="filters.action"
                class="field mono"
                :placeholder="t('audit.filterActionPh')"
              />
            </div>

            <div class="field-wrap">
              <label class="label" for="al-from">{{ t('audit.filterFrom') }}</label>
              <input id="al-from" v-model="filters.from" type="date" class="field mono" />
            </div>

            <div class="field-wrap">
              <label class="label" for="al-to">{{ t('audit.filterTo') }}</label>
              <input id="al-to" v-model="filters.to" type="date" class="field mono" />
            </div>
          </div>

          <div class="ob-row" style="justify-content: flex-end">
            <button type="button" class="btn btn--ghost btn--sm" @click="resetFilters">
              {{ t('audit.clear') }}
            </button>
            <button type="submit" class="btn btn--primary btn--sm" :disabled="loading">
              {{ t('audit.apply') }}
            </button>
          </div>
        </form>
      </section>

      <section class="card">
        <div class="card__head">
          <span>{{ t('audit.eventsCard') }}</span>
          <span class="mono">{{ total }}</span>
        </div>

        <div v-if="loading" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>

        <div v-else-if="items.length === 0" class="ob-ma">
          <span class="label">{{ t('audit.empty') }}</span>
        </div>

        <div v-else style="overflow-x: auto">
          <table class="table">
            <thead>
              <tr>
                <th>{{ t('audit.colDate') }}</th>
                <th>{{ t('audit.colActor') }}</th>
                <th>{{ t('audit.colAction') }}</th>
                <th>{{ t('audit.colEntity') }}</th>
                <th>{{ t('audit.colChanges') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="entry in items" :key="entry.id">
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
                  <div class="mono" style="font-size: 12px">{{ entry.entity_type }}</div>
                  <router-link
                    v-if="entityLink(entry)"
                    :to="entityLink(entry)!"
                    class="mono"
                    style="font-size: 11px; color: var(--color-primary)"
                  >
                    {{ entry.entity_id }}
                  </router-link>
                  <span v-else class="muted mono" style="font-size: 11px">
                    {{ entry.entity_id }}
                  </span>
                </td>
                <td>
                  <div class="audit-diff">
                    <span
                      v-for="item in diffEntries(entry)"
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

        <PagerBar :page="page" :per-page="PER_PAGE" :total="total" @update:page="changePage" />
      </section>
    </template>
  </div>
</template>

<style scoped>
.audit-diff {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 12px;
  font-size: 12px;
}
.audit-diff__item {
  word-break: break-word;
}
</style>
