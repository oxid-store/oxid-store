<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { apiRequest } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'

interface BackupFile {
  name: string
  size: number
  automatic: boolean
  created_at: string
}
interface Overview {
  enabled: boolean
  hour_utc: number
  keep: number
  has_password: boolean
  running: boolean
  last_error: string | null
  files: BackupFile[]
}

const BASE = '/api/v1/admin/backups'
const data = ref<Overview | null>(null)
const saving = ref(false)
const feedback = useFeedback()

// The password is write-only: it is never loaded back, only typed to replace the saved one.
const form = reactive({ enabled: false, hour: 3, keep: 7, password: '' })

// The server keeps the hour in UTC; the owner picks it in their own time.
const offset = Math.round(new Date().getTimezoneOffset() / 60)
const toLocal = (utc: number) => (utc - offset + 24) % 24
const toUtc = (hour: number) => (hour + offset + 24) % 24

function fill(o: Overview) {
  data.value = o
  form.enabled = o.enabled
  form.hour = toLocal(o.hour_utc)
  form.keep = o.keep
  form.password = ''
}

let timer: ReturnType<typeof setTimeout> | undefined
function watchProgress() {
  clearTimeout(timer)
  if (!data.value?.running) return
  timer = setTimeout(async () => {
    try {
      // Only the list and the status change here, so what is being typed in the form stays.
      data.value = await apiRequest<Overview>(BASE)
    } catch (err) {
      feedback.showError(err)
    }
    watchProgress()
  }, 2500)
}

async function save() {
  feedback.clear()
  saving.value = true
  try {
    fill(
      await apiRequest<Overview>(`${BASE}/settings`, {
        method: 'PUT',
        body: JSON.stringify({
          enabled: form.enabled,
          hour_utc: toUtc(form.hour),
          keep: form.keep,
          password: form.password,
        }),
      }),
    )
    feedback.showSuccess(t('backups.saved'))
  } catch (err) {
    feedback.showError(err)
  } finally {
    saving.value = false
  }
}

async function runNow() {
  feedback.clear()
  try {
    data.value = await apiRequest<Overview>(BASE, { method: 'POST' })
    watchProgress()
  } catch (err) {
    feedback.showError(err)
  }
}

async function download(file: BackupFile) {
  feedback.clear()
  try {
    const { url } = await apiRequest<{ url: string }>(`${BASE}/${file.name}/link`, { method: 'POST' })
    window.location.assign(url)
  } catch (err) {
    feedback.showError(err)
  }
}

async function remove(file: BackupFile) {
  if (!window.confirm(t('backups.confirmDelete'))) return
  feedback.clear()
  try {
    data.value = await apiRequest<Overview>(`${BASE}/${file.name}`, { method: 'DELETE' })
  } catch (err) {
    feedback.showError(err)
  }
}

const date = (iso: string) =>
  new Date(iso).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' })
const size = (bytes: number) =>
  bytes < 1024 * 1024 ? `${Math.ceil(bytes / 1024)} KB` : `${(bytes / 1024 / 1024).toFixed(1)} MB`
const files = computed(() => data.value?.files ?? [])

onMounted(async () => {
  try {
    fill(await apiRequest<Overview>(BASE))
    watchProgress()
  } catch (err) {
    feedback.showError(err)
  }
})
onBeforeUnmount(() => clearTimeout(timer))
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('nav.group.system') }}</div>
        <h1 class="display display--md">{{ t('backups.title') }}</h1>
      </div>
    </header>

    <FeedbackBar :error="feedback.error.value" :feedback="feedback.feedback.value" />

    <div v-if="data" class="bento">
      <section class="card col-12" style="display: grid; gap: 18px">
        <div class="card__head" style="margin-bottom: 0"><span>{{ t('backups.settings') }}</span></div>
        <p class="muted" style="margin: 0; font-size: 14px">{{ t('backups.desc') }}</p>
        <form style="display: grid; gap: 18px" @submit.prevent="save">
          <div class="field-wrap">
            <label class="label" for="backup-password">{{ t('backups.password') }}</label>
            <input
              id="backup-password"
              v-model="form.password"
              type="password"
              class="field"
              autocomplete="new-password"
              minlength="10"
              :placeholder="data.has_password ? t('backups.passwordSaved') : ''"
            />
            <span class="muted" style="font-size: 12px">{{ t('backups.passwordHint') }}</span>
          </div>
          <label class="ob-row" style="gap: 8px"><input v-model="form.enabled" type="checkbox" /> {{ t('backups.enable') }}</label>
          <div class="ob-grid-auto" style="align-items: start">
            <div class="field-wrap">
              <label class="label" for="backup-hour">{{ t('backups.hour') }}</label>
              <select id="backup-hour" v-model.number="form.hour" class="field">
                <option v-for="h in 24" :key="h" :value="h - 1">{{ String(h - 1).padStart(2, '0') }}:00</option>
              </select>
            </div>
            <div class="field-wrap">
              <label class="label" for="backup-keep">{{ t('backups.keep') }}</label>
              <input id="backup-keep" v-model.number="form.keep" type="number" min="1" max="365" class="field" />
            </div>
          </div>
          <div class="ob-row">
            <button type="submit" class="btn btn--primary" :disabled="saving">{{ t('backups.save') }}</button>
          </div>
        </form>
      </section>

      <section class="card col-12" style="display: grid; gap: 14px">
        <div class="card__head" style="margin-bottom: 0"><span>{{ t('backups.files') }}</span></div>
        <div class="ob-row">
          <button type="button" class="btn btn--primary" :disabled="!data.has_password || data.running" @click="runNow">
            {{ data.running ? t('backups.running') : t('backups.runNow') }}
          </button>
        </div>
        <p v-if="data.last_error" role="alert" style="margin: 0; font-size: 14px; overflow-wrap: anywhere">
          {{ t('backups.failed') }} <span class="mono">{{ data.last_error }}</span>
        </p>
        <p v-if="!files.length" class="muted" style="margin: 0">{{ t('backups.empty') }}</p>
        <div v-for="file in files" :key="file.name" class="ob-row" style="gap: 10px; flex-wrap: wrap">
          <span style="flex: 1; min-width: 220px">
            {{ date(file.created_at) }}
            <span class="muted" style="font-size: 13px">{{ size(file.size) }}, {{ file.automatic ? t('backups.auto') : t('backups.manual') }}</span>
          </span>
          <button type="button" class="btn btn--sm" @click="download(file)">{{ t('backups.download') }}</button>
          <button type="button" class="btn btn--sm" @click="remove(file)">{{ t('backups.delete') }}</button>
        </div>
        <p class="muted" style="margin: 0; font-size: 12px">{{ t('backups.offsite') }}</p>
      </section>
    </div>
  </div>
</template>
