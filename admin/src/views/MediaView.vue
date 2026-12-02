<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, type MediaAsset, type PaginatedMedia } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'

const items = ref<MediaAsset[]>([])
const activeProvider = ref('local-storage')
const loading = ref(true)
const uploading = ref(false)
const error = ref('')
const feedback = ref('')
const copiedId = ref<string | null>(null)

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`
}

async function loadMedia() {
  loading.value = true
  error.value = ''
  try {
    const res = await apiRequest<PaginatedMedia>('/api/v1/admin/media?per_page=60')
    items.value = res.items
    activeProvider.value = res.active_provider
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
}

async function uploadFile(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return

  uploading.value = true
  error.value = ''
  feedback.value = ''
  const fd = new FormData()
  fd.append('file', file)

  try {
    const created = await apiRequest<MediaAsset>('/api/v1/admin/media/upload', {
      method: 'POST',
      body: fd,
    })
    input.value = ''
    feedback.value = t('media.uploaded', { provider: created.storage_provider })
    await loadMedia()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    uploading.value = false
  }
}

async function removeAsset(asset: MediaAsset) {
  if (!confirm(t('media.confirmDelete'))) return
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest(`/api/v1/admin/media/${asset.id}`, { method: 'DELETE' })
    feedback.value = t('media.deleted')
    await loadMedia()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function copyUrl(asset: MediaAsset) {
  try {
    await navigator.clipboard.writeText(asset.url)
    copiedId.value = asset.id
    setTimeout(() => {
      copiedId.value = null
    }, 1800)
  } catch {
    // ignore
  }
}

onMounted(loadMedia)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('media.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('media.title') }}</h1>
      </div>

      <div class="ob-row">
        <span class="status status--on">{{ t('media.activeProvider') }}: {{ activeProvider }}</span>
        <label class="btn btn--primary">
          {{ uploading ? t('media.uploading') : t('media.uploadBtn') }}
          <input
            type="file"
            accept="image/*"
            style="display: none"
            :disabled="uploading"
            @change="uploadFile"
          />
        </label>
      </div>
    </header>

    <div v-if="error" class="toast">
      <span class="toast__key">{{ t('common.error') }}</span>
      <span>{{ error }}</span>
    </div>
    <div v-if="feedback" class="toast">
      <span class="toast__key">{{ t('common.sync') }}</span>
      <span>{{ feedback }}</span>
    </div>

    <div v-if="loading" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <section v-else-if="items.length === 0" class="card ob-ma">
      <span class="label">{{ t('media.emptyTitle') }}</span>
      <span class="muted" style="max-width: 520px">{{ t('media.emptyDesc') }}</span>
    </section>

    <div v-else class="bento">
      <article v-for="asset in items" :key="asset.id" class="card col-4" style="padding: 18px; display: grid; gap: 12px">
        <div style="aspect-ratio: 16 / 10; background: var(--color-surface2); border: 1px solid var(--color-hairline); overflow: hidden; display: grid; place-items: center">
          <img :src="asset.url" :alt="asset.alt_text || asset.filename" style="width: 100%; height: 100%; object-fit: cover" />
        </div>

        <div class="ob-row" style="justify-content: space-between">
          <span class="tag" :class="{ 'tag--primary': asset.storage_provider !== 'local-storage' }">
            {{ asset.storage_provider }}
          </span>
          <span class="mono muted" style="font-size: 12px">{{ formatBytes(asset.size_bytes) }}</span>
        </div>

        <div style="font-size: 14px; font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
          {{ asset.filename }}
        </div>
        <div class="mono muted" style="font-size: 11px">{{ formatDateTime(asset.created_at) }}</div>

        <div class="ob-row" style="justify-content: space-between; padding-top: 8px; border-top: 1px solid var(--color-hairline)">
          <button type="button" class="btn btn--sm" @click="copyUrl(asset)">
            {{ copiedId === asset.id ? t('common.copied') : t('media.copyUrl') }}
          </button>
          <button type="button" class="btn btn--ghost btn--sm" @click="removeAsset(asset)">
            {{ t('common.delete') }}
          </button>
        </div>
      </article>
    </div>

    <div class="cross">+ + + + + + + + + + + +</div>
  </div>
</template>
