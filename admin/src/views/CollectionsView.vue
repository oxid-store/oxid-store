<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { apiRequest, type CollectionModel } from '../lib/api'
import { t } from '../lib/i18n'
import type { SortOrder } from '../lib/orderStatus'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import SortTh from '../components/SortTh.vue'
import { confirmDanger } from '../lib/confirm'

const collections = ref<CollectionModel[]>([])
const loading = ref(true)
const { error, feedback, showError, showSuccess, clear } = useFeedback()
const sort = ref('position')
const order = ref<SortOrder>('asc')
const editingId = ref<string | null>(null)
const busy = ref(false)

const form = reactive({ name: '', description: '', position: 0 })
const edit = reactive({ name: '', description: '', position: 0 })

const byPosition = (a: CollectionModel, b: CollectionModel) =>
  a.position - b.position || a.name.localeCompare(b.name)

const rows = computed(() => {
  const list = [...collections.value]
  const dir = order.value === 'asc' ? 1 : -1
  if (sort.value === 'name') list.sort((a, b) => dir * a.name.localeCompare(b.name))
  else list.sort((a, b) => dir * byPosition(a, b))
  return list
})

const canReorder = computed(() => sort.value === 'position' && order.value === 'asc' && !editingId.value && !busy.value)

function toggleSort(column: string) {
  if (sort.value === column) order.value = order.value === 'asc' ? 'desc' : 'asc'
  else {
    sort.value = column
    order.value = 'asc'
  }
}

async function loadCollections() {
  loading.value = true
  try {
    collections.value = await apiRequest<CollectionModel[]>('/api/v1/admin/collections')
  } catch (err) {
    showError(err)
  } finally {
    loading.value = false
  }
}

async function createCollection() {
  clear()
  try {
    await apiRequest('/api/v1/admin/collections', {
      method: 'POST',
      body: JSON.stringify({
        name: form.name,
        description: form.description || null,
        position: Number(form.position),
      }),
    })
    form.name = ''
    form.description = ''
    showSuccess(t('collections.created'))
    await loadCollections()
  } catch (err) {
    showError(err)
  }
}

function startEdit(col: CollectionModel) {
  editingId.value = col.id
  edit.name = col.name
  edit.description = col.description ?? ''
  edit.position = col.position
}

function cancelEdit() {
  editingId.value = null
}

async function saveEdit(col: CollectionModel) {
  clear()
  busy.value = true
  try {
    await apiRequest(`/api/v1/admin/collections/${col.id}`, {
      method: 'PUT',
      body: JSON.stringify({
        name: edit.name,
        description: edit.description,
        position: Number(edit.position) || 0,
      }),
    })
    editingId.value = null
    showSuccess(t('collections.saved'))
    await loadCollections()
  } catch (err) {
    showError(err)
  } finally {
    busy.value = false
  }
}

/** Move one row up/down: renumber everything 0..n-1 in current order, then swap. */
async function move(col: CollectionModel, delta: -1 | 1) {
  const list = [...collections.value].sort(byPosition)
  const i = list.findIndex((c) => c.id === col.id)
  const j = i + delta
  if (i < 0 || j < 0 || j >= list.length) return
  ;[list[i], list[j]] = [list[j], list[i]]
  clear()
  busy.value = true
  try {
    for (const [index, c] of list.entries()) {
      if (c.position !== index) {
        await apiRequest(`/api/v1/admin/collections/${c.id}`, {
          method: 'PUT',
          body: JSON.stringify({ position: index }),
        })
      }
    }
    showSuccess(t('collections.reordered'))
  } catch (err) {
    showError(err)
  } finally {
    busy.value = false
    await loadCollections()
  }
}

async function removeCollection(col: CollectionModel) {
  if (!await confirmDanger(t('collections.confirmDelete', { name: col.name }))) return
  clear()
  try {
    await apiRequest(`/api/v1/admin/collections/${col.id}`, { method: 'DELETE' })
    showSuccess(t('collections.deleted'))
    await loadCollections()
  } catch (err) {
    showError(err)
  }
}

onMounted(loadCollections)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('collections.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('nav.collections') }}</h1>
      </div>
      <span class="label mono">{{ collections.length }} {{ t('common.items') }}</span>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <section class="card">
      <div class="card__head"><span>{{ t('collections.newCard') }}</span></div>
      <form class="col-form" @submit.prevent="createCollection">
        <div class="field-wrap">
          <label class="label" for="col-new-name">{{ t('collections.fieldName') }}</label>
          <input id="col-new-name" v-model="form.name" required :placeholder="t('collections.placeholderName')" class="field" />
        </div>
        <div class="field-wrap">
          <label class="label" for="col-new-desc">{{ t('collections.fieldDesc') }}</label>
          <input id="col-new-desc" v-model="form.description" :placeholder="t('collections.optional')" class="field" />
        </div>
        <div class="field-wrap">
          <label class="label" for="col-new-pos">{{ t('collections.fieldPosition') }}</label>
          <input id="col-new-pos" v-model.number="form.position" type="number" class="field mono" />
        </div>
        <button type="submit" class="btn btn--primary">{{ t('collections.createBtn') }}</button>
      </form>
    </section>

    <div v-if="loading" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <section v-else class="card">
      <div class="card__head"><span>{{ t('collections.listCard') }}</span></div>
      <p v-if="collections.length === 0" class="muted">{{ t('collections.empty') }}</p>
      <div v-else class="col-scroll">
        <table class="table">
          <thead>
            <tr>
              <SortTh :label="t('collections.fieldPosition')" column="position" :sort="sort" :order="order" @sort="toggleSort" />
              <SortTh :label="t('collections.fieldName')" column="name" :sort="sort" :order="order" @sort="toggleSort" />
              <th>{{ t('collections.colSlug') }}</th>
              <th>{{ t('collections.fieldDesc') }}</th>
              <th class="num">{{ t('collections.colActions') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="(col, idx) in rows" :key="col.id">
              <template v-if="editingId === col.id">
                <td>
                  <input v-model.number="edit.position" type="number" class="field mono col-pos" :aria-label="t('collections.fieldPosition')" />
                </td>
                <td>
                  <input v-model="edit.name" required class="field" :aria-label="t('collections.fieldName')" />
                </td>
                <td class="mono muted">{{ col.slug }}</td>
                <td>
                  <input v-model="edit.description" class="field" :aria-label="t('collections.fieldDesc')" />
                </td>
                <td class="num">
                  <div class="col-actions">
                    <button type="button" class="btn btn--primary btn--sm" :disabled="busy || !edit.name.trim()" @click="saveEdit(col)">
                      {{ t('common.save') }}
                    </button>
                    <button type="button" class="btn btn--ghost btn--sm" @click="cancelEdit">{{ t('common.cancel') }}</button>
                  </div>
                </td>
              </template>
              <template v-else>
                <td class="mono muted">{{ col.position }}</td>
                <td>{{ col.name }}</td>
                <td class="mono muted">{{ col.slug }}</td>
                <td class="muted">{{ col.description || '—' }}</td>
                <td class="num">
                  <div class="col-actions">
                    <button
                      type="button"
                      class="btn btn--ghost btn--sm"
                      :disabled="!canReorder || idx === 0"
                      :title="canReorder ? t('collections.moveUp') : t('collections.reorderHint')"
                      :aria-label="`${t('collections.moveUp')}: ${col.name}`"
                      @click="move(col, -1)"
                    >▲</button>
                    <button
                      type="button"
                      class="btn btn--ghost btn--sm"
                      :disabled="!canReorder || idx === rows.length - 1"
                      :title="canReorder ? t('collections.moveDown') : t('collections.reorderHint')"
                      :aria-label="`${t('collections.moveDown')}: ${col.name}`"
                      @click="move(col, 1)"
                    >▼</button>
                    <button type="button" class="btn btn--sm" @click="startEdit(col)">{{ t('collections.edit') }}</button>
                    <button type="button" class="btn btn--ghost btn--sm" @click="removeCollection(col)">
                      {{ t('common.delete') }}
                    </button>
                  </div>
                </td>
              </template>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  </div>
</template>

<style scoped>
.col-form { display: grid; grid-template-columns: 1fr 1fr 120px auto; gap: 14px; align-items: end; }
.col-scroll { overflow-x: auto; }
.col-actions { display: flex; justify-content: flex-end; gap: 8px; flex-wrap: wrap; }
.col-pos { width: 90px; }
@media (max-width: 900px) { .col-form { grid-template-columns: 1fr; } }
</style>
