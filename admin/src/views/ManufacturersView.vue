<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { apiRequest, type ManufacturerModel } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import { confirmDanger } from '../lib/confirm'

const manufacturers = ref<ManufacturerModel[]>([])
const loading = ref(true)
const busy = ref(false)
const search = ref('')
const editingId = ref<string | null>(null)
const { error, feedback, showError, showSuccess, clear } = useFeedback()

const form = reactive({
  name: '',
  slug: '',
  logo_url: '',
  website: '',
  external_id: '',
})

const edit = reactive({
  name: '',
  slug: '',
  logo_url: '',
  website: '',
  external_id: '',
})

let seq = 0
let debounce: ReturnType<typeof setTimeout> | null = null

async function loadManufacturers() {
  const mine = ++seq
  loading.value = true
  try {
    const qs = new URLSearchParams()
    if (search.value.trim()) qs.set('search', search.value.trim())
    const suffix = qs.toString() ? `?${qs}` : ''
    const res = await apiRequest<ManufacturerModel[]>(`/api/v1/admin/manufacturers${suffix}`)
    if (mine !== seq) return
    manufacturers.value = res
  } catch (err) {
    if (mine === seq) showError(err)
  } finally {
    if (mine === seq) loading.value = false
  }
}

watch(search, () => {
  if (debounce) clearTimeout(debounce)
  debounce = setTimeout(loadManufacturers, 250)
})

async function createManufacturer() {
  clear()
  busy.value = true
  try {
    await apiRequest('/api/v1/admin/manufacturers', {
      method: 'POST',
      body: JSON.stringify({
        name: form.name,
        slug: form.slug || null,
        logo_url: form.logo_url || null,
        website: form.website || null,
        external_id: form.external_id || null,
      }),
    })
    form.name = ''
    form.slug = ''
    form.logo_url = ''
    form.website = ''
    form.external_id = ''
    showSuccess(t('mfg.created'))
    await loadManufacturers()
  } catch (err) {
    showError(err)
  } finally {
    busy.value = false
  }
}

function startEdit(mfg: ManufacturerModel) {
  editingId.value = mfg.id
  edit.name = mfg.name
  edit.slug = mfg.slug
  edit.logo_url = mfg.logo_url ?? ''
  edit.website = mfg.website ?? ''
  edit.external_id = mfg.external_id ?? ''
}

function cancelEdit() {
  editingId.value = null
}

async function saveEdit(mfg: ManufacturerModel) {
  clear()
  busy.value = true
  try {
    await apiRequest(`/api/v1/admin/manufacturers/${mfg.id}`, {
      method: 'PUT',
      body: JSON.stringify({
        name: edit.name,
        slug: edit.slug,
        logo_url: edit.logo_url,
        website: edit.website,
        external_id: edit.external_id,
      }),
    })
    editingId.value = null
    showSuccess(t('mfg.saved'))
    await loadManufacturers()
  } catch (err) {
    showError(err)
  } finally {
    busy.value = false
  }
}

async function removeManufacturer(mfg: ManufacturerModel) {
  if (!await confirmDanger(t('mfg.confirmDelete', { name: mfg.name }))) return
  clear()
  try {
    await apiRequest(`/api/v1/admin/manufacturers/${mfg.id}`, { method: 'DELETE' })
    showSuccess(t('mfg.deleted'))
    await loadManufacturers()
  } catch (err) {
    showError(err)
  }
}

onMounted(loadManufacturers)
onBeforeUnmount(() => {
  if (debounce) clearTimeout(debounce)
})
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('mfg.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('nav.manufacturers') }}</h1>
      </div>
      <span class="label mono">{{ manufacturers.length }} {{ t('common.items') }}</span>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <section class="card">
      <div class="card__head"><span>{{ t('mfg.newCard') }}</span></div>
      <form class="mfg-form" @submit.prevent="createManufacturer">
        <div class="field-wrap">
          <label class="label" for="mfg-new-name">{{ t('mfg.fieldName') }}</label>
          <input
            id="mfg-new-name"
            v-model="form.name"
            required
            :placeholder="t('mfg.placeholderName')"
            class="field"
          />
        </div>
        <div class="field-wrap">
          <label class="label" for="mfg-new-slug">{{ t('mfg.fieldSlug') }}</label>
          <input id="mfg-new-slug" v-model="form.slug" :placeholder="t('collections.optional')" class="field mono" />
        </div>
        <div class="field-wrap">
          <label class="label" for="mfg-new-logo">{{ t('mfg.fieldLogo') }}</label>
          <input id="mfg-new-logo" v-model="form.logo_url" :placeholder="t('collections.optional')" class="field" />
        </div>
        <div class="field-wrap">
          <label class="label" for="mfg-new-website">{{ t('mfg.fieldWebsite') }}</label>
          <input id="mfg-new-website" v-model="form.website" placeholder="https://..." class="field" />
        </div>
        <div class="field-wrap">
          <label class="label" for="mfg-new-ext">{{ t('mfg.fieldExternalId') }}</label>
          <input id="mfg-new-ext" v-model="form.external_id" :placeholder="t('collections.optional')" class="field mono" />
        </div>
        <button type="submit" :disabled="busy" class="btn btn--primary">{{ t('mfg.createBtn') }}</button>
      </form>
    </section>

    <section class="card">
      <div class="mfg-tools">
        <span class="label">{{ t('mfg.listCard') }}</span>
        <input
          v-model="search"
          type="search"
          class="field"
          :placeholder="t('mfg.search')"
          :aria-label="t('mfg.search')"
        />
      </div>

      <div v-if="loading && manufacturers.length === 0" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
      <p v-else-if="manufacturers.length === 0" class="muted">{{ t('mfg.empty') }}</p>
      <div v-else class="mfg-scroll">
        <table class="table">
          <thead>
            <tr>
              <th>{{ t('mfg.fieldName') }}</th>
              <th>{{ t('mfg.fieldSlug') }}</th>
              <th>{{ t('mfg.fieldWebsite') }}</th>
              <th>{{ t('mfg.fieldExternalId') }}</th>
              <th class="num">{{ t('mfg.colProducts') }}</th>
              <th class="num">{{ t('collections.colActions') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="mfg in manufacturers" :key="mfg.id">
              <template v-if="editingId === mfg.id">
                <td>
                  <input v-model="edit.name" required class="field" :aria-label="t('mfg.fieldName')" />
                  <input
                    v-model="edit.logo_url"
                    :placeholder="t('mfg.fieldLogo')"
                    class="field mfg-sub-input"
                    :aria-label="t('mfg.fieldLogo')"
                  />
                </td>
                <td>
                  <input v-model="edit.slug" required class="field mono" :aria-label="t('mfg.fieldSlug')" />
                </td>
                <td>
                  <input v-model="edit.website" placeholder="https://..." class="field" :aria-label="t('mfg.fieldWebsite')" />
                </td>
                <td>
                  <input v-model="edit.external_id" class="field mono" :aria-label="t('mfg.fieldExternalId')" />
                </td>
                <td class="num muted">{{ mfg.products_count }}</td>
                <td class="num">
                  <div class="mfg-actions">
                    <button type="button" class="btn btn--primary btn--sm" :disabled="busy || !edit.name.trim()" @click="saveEdit(mfg)">
                      {{ t('common.save') }}
                    </button>
                    <button type="button" class="btn btn--ghost btn--sm" @click="cancelEdit">
                      {{ t('common.cancel') }}
                    </button>
                  </div>
                </td>
              </template>
              <template v-else>
                <td>
                  <div class="mfg-name-cell">
                    <img v-if="mfg.logo_url" :src="mfg.logo_url" alt="" class="mfg-logo" loading="lazy" />
                    <span>{{ mfg.name }}</span>
                  </div>
                </td>
                <td class="mono muted">{{ mfg.slug }}</td>
                <td class="muted">
                  <a
                    v-if="mfg.website"
                    :href="mfg.website"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="mfg-link"
                  >
                    {{ mfg.website }}
                  </a>
                  <span v-else>—</span>
                </td>
                <td class="mono muted">{{ mfg.external_id || '—' }}</td>
                <td class="num">{{ mfg.products_count }}</td>
                <td class="num">
                  <div class="mfg-actions">
                    <button type="button" class="btn btn--sm" @click="startEdit(mfg)">{{ t('collections.edit') }}</button>
                    <button type="button" class="btn btn--ghost btn--sm" @click="removeManufacturer(mfg)">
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
.mfg-form { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; align-items: end; }
.mfg-tools { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 12px; margin-bottom: 14px; }
.mfg-tools .field { max-width: 320px; }
.mfg-scroll { overflow-x: auto; }
.mfg-actions { display: flex; justify-content: flex-end; gap: 8px; flex-wrap: wrap; }
.mfg-name-cell { display: flex; align-items: center; gap: 10px; }
.mfg-logo { width: 28px; height: 28px; object-fit: contain; border: 1px solid var(--color-hairline); background: var(--color-surface2); padding: 2px; }
.mfg-link { color: var(--color-white); text-decoration: none; font-size: 13px; }
.mfg-link:hover { color: var(--color-primary); }
.mfg-sub-input { margin-top: 6px; font-size: 12px; }
@media (max-width: 900px) { .mfg-form { grid-template-columns: 1fr; } }
</style>
