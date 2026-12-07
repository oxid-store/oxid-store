<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, type StorefrontThemeStatus, type ThemeVersion } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import { confirmDanger, confirmDialog } from '../lib/confirm'

const status = ref<StorefrontThemeStatus | null>(null)
const versions = ref<ThemeVersion[]>([])
const restoring = ref('')
const loading = ref(false)
const uploading = ref(false)
const resetting = ref(false)
const selectedFile = ref<File | null>(null)
const { error, feedback, showError, showSuccess, clear } = useFeedback()

const apiBaseUrl = `${window.location.origin}/api/v1/storefront`

function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B'
  const units = ['B', 'KB', 'MB', 'GB']
  const i = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1)
  return `${(bytes / Math.pow(1024, i)).toFixed(i === 0 ? 0 : 1)} ${units[i]}`
}

function onFileChange(event: Event) {
  const input = event.target as HTMLInputElement
  selectedFile.value = input.files?.[0] || null
}

async function loadVersions() {
  versions.value = await apiRequest<ThemeVersion[]>('/api/v1/admin/storefront/theme/versions')
}

function deployedMessage(result: StorefrontThemeStatus) {
  const to = result.theme?.version ?? ''
  const from = result.previous_version ?? ''
  if (result.change === 'update') return t('sf.updated', { from, to })
  if (result.change === 'downgrade') return t('sf.downgraded', { from, to })
  return t('sf.deployed')
}

async function restore(item: ThemeVersion) {
  if (!await confirmDialog(t('sf.confirmRestore', { name: item.name, version: item.version }))) return
  const key = `${item.slug}@${item.version}`
  restoring.value = key
  clear()
  try {
    status.value = await apiRequest<StorefrontThemeStatus>(
      `/api/v1/admin/storefront/theme/versions/${item.slug}/${encodeURIComponent(item.version)}/activate`,
      { method: 'POST' },
    )
    await loadVersions()
    showSuccess(deployedMessage(status.value))
  } catch (err) {
    showError(err)
  } finally {
    restoring.value = ''
  }
}

async function loadStatus() {
  loading.value = true
  clear()
  try {
    status.value = await apiRequest<StorefrontThemeStatus>('/api/v1/admin/storefront/theme')
    await loadVersions()
  } catch (err) {
    showError(err instanceof Error ? err : t('sf.loadFail'))
  } finally {
    loading.value = false
  }
}

async function uploadTheme() {
  if (!selectedFile.value) return
  uploading.value = true
  clear()
  try {
    const form = new FormData()
    form.append('file', selectedFile.value)
    status.value = await apiRequest<StorefrontThemeStatus>('/api/v1/admin/storefront/theme/upload', {
      method: 'POST',
      body: form,
    })
    selectedFile.value = null
    await loadVersions()
    showSuccess(deployedMessage(status.value))
  } catch (err) {
    showError(err instanceof Error ? err : t('sf.uploadFail'))
  } finally {
    uploading.value = false
  }
}

async function resetToDefault() {
  if (!await confirmDanger(t('sf.confirmReset'))) return
  resetting.value = true
  clear()
  try {
    status.value = await apiRequest<StorefrontThemeStatus>('/api/v1/admin/storefront/theme', {
      method: 'DELETE',
    })
    await loadVersions()
    showSuccess(t('sf.resetDone'))
  } catch (err) {
    showError(err instanceof Error ? err : t('sf.resetFail'))
  } finally {
    resetting.value = false
  }
}

onMounted(loadStatus)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('sf.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('nav.storefront') }}</h1>
      </div>
      <div class="ob-row">
        <a href="/" target="_blank" rel="noopener noreferrer" class="btn btn--sm">
          {{ t('sf.open') }}
        </a>
        <span class="label" lang="ja">店頭 · TENTŌ</span>
      </div>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <div class="bento">
      <section class="card col-5" style="display: grid; gap: 18px; align-content: start">
        <div class="card__head" style="margin-bottom: 0">
          <span>{{ t('sf.activeCard') }}</span>
        </div>

        <div v-if="loading" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>

        <template v-else-if="status">
          <div class="ob-row" style="justify-content: space-between">
            <span class="tag" :class="{ 'tag--primary': status.mode === 'custom' }">
              {{ status.mode === 'custom' ? t('sf.modeCustom') : t('sf.modeDefault') }}
            </span>
            <span class="status status--on">{{ t('sf.liveAt') }}</span>
          </div>

          <ul class="list">
            <li v-if="status.theme">
              <span class="muted">{{ t('sf.theme') }}</span>
              <span class="mono">{{ status.theme.name }} · v{{ status.theme.version }}</span>
            </li>
            <li v-else-if="status.mode === 'custom'">
              <span class="muted">{{ t('sf.theme') }}</span>
              <span class="muted" style="font-size: 12px">{{ t('sf.unversioned') }}</span>
            </li>
            <li>
              <span class="muted">{{ t('sf.mode') }}</span>
              <span class="mono">{{ status.mode }}</span>
            </li>
            <li>
              <span class="muted">{{ t('sf.volumePath') }}</span>
              <span class="mono" style="font-size: 12px">{{ status.path }}</span>
            </li>
            <li v-if="status.mode === 'custom'">
              <span class="muted">{{ t('sf.files') }}</span>
              <span class="mono">{{ status.files_count }} ({{ formatBytes(status.total_bytes) }})</span>
            </li>
            <li v-if="status.updated_at">
              <span class="muted">{{ t('sf.deployedAt') }}</span>
              <span class="mono" style="font-size: 12px">{{ formatDateTime(status.updated_at) }}</span>
            </li>
          </ul>

          <div class="ob-row" style="justify-content: space-between; padding-top: 6px">
            <a href="/" target="_blank" rel="noopener noreferrer" class="btn btn--sm">
              {{ t('sf.preview') }}
            </a>
            <button
              v-if="status.mode === 'custom'"
              type="button"
              class="btn btn--ghost btn--sm"
              :disabled="resetting"
              @click="resetToDefault"
            >
              {{ resetting ? t('sf.resetting') : t('sf.reset') }}
            </button>
          </div>
        </template>
      </section>

      <section class="card col-7" style="display: grid; gap: 18px; align-content: start">
        <div class="card__head" style="margin-bottom: 0">
          <span>{{ t('sf.deployCard') }}</span>
        </div>

        <p class="muted" style="margin: 0; font-size: 14px; line-height: 1.65">
          {{ t('sf.deployIntro') }}
        </p>

        <form style="display: grid; gap: 16px" @submit.prevent="uploadTheme">
          <div class="field-wrap">
            <label class="label" for="sf-file">{{ t('sf.archiveLabel') }}</label>
            <input
              id="sf-file"
              type="file"
              accept=".zip,application/zip"
              class="field"
              style="padding-top: 9px"
              required
              @change="onFileChange"
            />
          </div>

          <div class="ob-row" style="justify-content: space-between">
            <span class="mono muted" style="font-size: 12px">
              {{ selectedFile ? `${selectedFile.name} (${formatBytes(selectedFile.size)})` : t('sf.archiveHint') }}
            </span>
            <button type="submit" class="btn btn--primary" :disabled="!selectedFile || uploading">
              {{ uploading ? t('sf.deploying') : t('sf.upload') }}
            </button>
          </div>
        </form>
      </section>

      <section class="card col-12" style="display: grid; gap: 12px">
        <div class="card__head" style="margin-bottom: 0">
          <span>{{ t('sf.versionsCard') }}</span>
        </div>
        <p v-if="versions.length === 0" class="muted" style="margin: 0; font-size: 14px">{{ t('sf.noVersions') }}</p>
        <ul v-else class="list">
          <li v-for="item in versions" :key="`${item.slug}@${item.version}`" style="flex-wrap: wrap; gap: 10px">
            <div>
              <div>{{ item.name }} <span class="mono muted">v{{ item.version }}</span></div>
              <div class="muted" style="font-size: 12px">{{ formatDateTime(item.installed_at) }}</div>
              <div v-if="item.incompatible" class="muted" style="font-size: 12px">{{ item.incompatible }}</div>
            </div>
            <span v-if="item.is_current" class="tag tag--primary">{{ t('plugins.current') }}</span>
            <button v-else type="button" class="btn btn--sm" :disabled="restoring !== '' || !!item.incompatible" @click="restore(item)">
              {{ restoring === `${item.slug}@${item.version}` ? t('plugins.restoring') : t('plugins.restore') }}
            </button>
          </li>
        </ul>
      </section>

      <section class="card col-12" style="display: grid; gap: 16px">
        <div class="card__head" style="margin-bottom: 0">
          <span>{{ t('sf.headlessCard') }}</span>
        </div>

        <p class="muted" style="margin: 0; font-size: 14px; line-height: 1.65">
          {{ t('sf.headlessIntro') }}
        </p>

        <ul class="list">
          <li>
            <span class="muted">{{ t('sf.apiBase') }}</span>
            <span class="mono">{{ apiBaseUrl }}</span>
          </li>
          <li>
            <span class="muted">{{ t('sf.rowSettings') }}</span>
            <span class="mono">GET /api/v1/storefront/settings</span>
          </li>
          <li>
            <span class="muted">{{ t('sf.rowCatalog') }}</span>
            <span class="mono">GET /api/v1/storefront/products · /collections</span>
          </li>
          <li>
            <span class="muted">{{ t('sf.rowCart') }}</span>
            <span class="mono">POST /api/v1/storefront/carts · /checkout</span>
          </li>
        </ul>

        <div class="ob-row" style="justify-content: flex-end">
          <a
            href="https://oxid-store.github.io/oxid-store/STOREFRONT_GUIDE.html"
            target="_blank"
            rel="noopener noreferrer"
            class="btn btn--sm"
          >
            {{ t('sf.guide') }}
          </a>
        </div>
      </section>
    </div>
  </div>
</template>
