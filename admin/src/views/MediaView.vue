<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { apiRequest, type MediaAsset, type PaginatedMedia } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import type { SortOrder } from '../lib/orderStatus'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import PagerBar from '../components/PagerBar.vue'
import { confirmDanger } from '../lib/confirm'

const PER_PAGE = 24

const items = ref<MediaAsset[]>([])
const total = ref(0)
const page = ref(1)
const search = ref('')
const sort = ref('created_at')
const order = ref<SortOrder>('desc')
const activeProvider = ref('local-storage')
const loading = ref(true)
const uploading = ref(false)
const uploadProgress = ref('')
const dragging = ref(false)
const { error, feedback, showError, showSuccess, clear } = useFeedback()
const copiedId = ref<string | null>(null)

let seq = 0
let debounce: ReturnType<typeof setTimeout> | null = null
let dragDepth = 0

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`
}

async function loadMedia() {
  const mine = ++seq
  loading.value = true
  try {
    const qs = new URLSearchParams({
      per_page: String(PER_PAGE),
      page: String(page.value),
      sort: sort.value,
      order: order.value,
    })
    if (search.value.trim()) qs.set('search', search.value.trim())
    const res = await apiRequest<PaginatedMedia>(`/api/v1/admin/media?${qs}`)
    if (mine !== seq) return
    items.value = res.items
    total.value = res.total
    activeProvider.value = res.active_provider
  } catch (err) {
    if (mine === seq) showError(err)
  } finally {
    if (mine === seq) loading.value = false
  }
}

function applySort() {
  page.value = 1
  loadMedia()
}

function toggleOrder() {
  order.value = order.value === 'asc' ? 'desc' : 'asc'
  applySort()
}

function changePage(p: number) {
  page.value = p
  loadMedia()
}

watch(search, () => {
  if (debounce) clearTimeout(debounce)
  debounce = setTimeout(applySort, 300)
})

async function uploadFiles(files: File[]) {
  const images = files.filter((f) => f.type.startsWith('image/'))
  const skipped = files.length - images.length
  if (images.length === 0) {
    if (skipped) showError(t('media.onlyImages'))
    return
  }

  uploading.value = true
  clear()
  const failures: string[] = []
  let ok = 0
  for (const [index, file] of images.entries()) {
    uploadProgress.value = `${index + 1} / ${images.length}`
    const fd = new FormData()
    fd.append('file', file)
    try {
      await apiRequest<MediaAsset>('/api/v1/admin/media/upload', { method: 'POST', body: fd })
      ok++
    } catch (err) {
      failures.push(`${file.name}: ${err instanceof Error ? err.message : 'Error'}`)
    }
  }
  uploading.value = false
  uploadProgress.value = ''

  if (ok > 0) {
    sort.value = 'created_at'
    order.value = 'desc'
    search.value = ''
    page.value = 1
    await loadMedia()
  }
  if (failures.length) {
    showError(`${t('media.uploadFailed', { count: failures.length })}: ${failures.join(" · ")}`)
  } else {
    showSuccess(t('media.uploadedMany', { count: ok }) + (skipped ? ` ${t('media.skipped', { count: skipped })}` : ''))
  }
}

function onPick(event: Event) {
  const input = event.target as HTMLInputElement
  const files = Array.from(input.files ?? [])
  input.value = ''
  if (files.length) uploadFiles(files)
}

function hasFiles(event: DragEvent): boolean {
  return Array.from(event.dataTransfer?.types ?? []).includes('Files')
}

function onDragEnter(event: DragEvent) {
  if (!hasFiles(event)) return
  dragDepth++
  dragging.value = true
}

function onDragLeave(event: DragEvent) {
  if (!hasFiles(event)) return
  dragDepth = Math.max(0, dragDepth - 1)
  if (dragDepth === 0) dragging.value = false
}

function onDrop(event: DragEvent) {
  dragDepth = 0
  dragging.value = false
  if (uploading.value) return
  const files = Array.from(event.dataTransfer?.files ?? [])
  if (files.length) uploadFiles(files)
}

async function removeAsset(asset: MediaAsset) {
  if (!await confirmDanger(t('media.confirmDelete'))) return
  clear()
  try {
    await apiRequest(`/api/v1/admin/media/${asset.id}`, { method: 'DELETE' })
    showSuccess(t('media.deleted'))
    if (items.value.length === 1 && page.value > 1) page.value--
    await loadMedia()
  } catch (err) {
    showError(err)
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
onBeforeUnmount(() => {
  if (debounce) clearTimeout(debounce)
})
</script>

<template>
  <div
    class="ob-page enter media-page"
    @dragenter.prevent="onDragEnter"
    @dragover.prevent
    @dragleave.prevent="onDragLeave"
    @drop.prevent="onDrop"
  >
    <div v-if="dragging" class="media-drop" aria-hidden="true">
      <span class="label">{{ t('media.dropHere') }}</span>
    </div>

    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('media.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('media.title') }}</h1>
      </div>

      <div class="ob-row">
        <span class="status status--on">{{ t('media.activeProvider') }}: {{ activeProvider }}</span>
        <label class="btn btn--primary">
          {{ uploading ? `${t('media.uploading')} ${uploadProgress}` : t('media.uploadBtn') }}
          <input
            type="file"
            accept="image/*"
            multiple
            class="media-file"
            :disabled="uploading"
            @change="onPick"
          />
        </label>
      </div>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <div class="media-tools">
      <input
        v-model="search"
        type="search"
        class="field"
        :placeholder="t('media.search')"
        :aria-label="t('media.search')"
      />
      <div class="media-sort">
        <label class="label" for="media-sort">{{ t('media.sortBy') }}</label>
        <select id="media-sort" v-model="sort" class="field" @change="applySort">
          <option value="created_at">{{ t('media.sortDate') }}</option>
          <option value="size_bytes">{{ t('media.sortSize') }}</option>
          <option value="filename">{{ t('media.sortName') }}</option>
        </select>
        <button
          type="button"
          class="btn btn--sm"
          :aria-label="order === 'asc' ? t('sort.ascending') : t('sort.descending')"
          :title="order === 'asc' ? t('sort.ascending') : t('sort.descending')"
          @click="toggleOrder"
        >
          {{ order === 'asc' ? '▲' : '▼' }}
        </button>
      </div>
    </div>

    <div v-if="loading && items.length === 0" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <section v-else-if="items.length === 0" class="card ob-ma">
      <span class="label">{{ search.trim() ? t('media.noResults') : t('media.emptyTitle') }}</span>
      <span v-if="!search.trim()" class="muted" style="max-width: 520px">{{ t('media.emptyDesc') }}</span>
    </section>

    <div v-else class="bento" :aria-busy="loading">
      <article v-for="asset in items" :key="asset.id" class="card col-4 media-card">
        <div class="media-thumb">
          <img :src="asset.url" :alt="asset.alt_text || asset.filename" loading="lazy" />
        </div>

        <div class="ob-row" style="justify-content: space-between">
          <span class="tag" :class="{ 'tag--primary': asset.storage_provider !== 'local-storage' }">
            {{ asset.storage_provider }}
          </span>
          <span class="mono muted" style="font-size: 12px">{{ formatBytes(asset.size_bytes) }}</span>
        </div>

        <div class="media-name" :title="asset.filename">{{ asset.filename }}</div>
        <div class="mono muted" style="font-size: 11px">{{ formatDateTime(asset.created_at) }}</div>

        <div class="ob-row media-foot">
          <button type="button" class="btn btn--sm" @click="copyUrl(asset)">
            {{ copiedId === asset.id ? t('common.copied') : t('media.copyUrl') }}
          </button>
          <button type="button" class="btn btn--ghost btn--sm" @click="removeAsset(asset)">
            {{ t('common.delete') }}
          </button>
        </div>
      </article>
    </div>

    <PagerBar :page="page" :per-page="PER_PAGE" :total="total" @update:page="changePage" />
  </div>
</template>

<style scoped>
.media-page { position: relative; }
.media-file { display: none; }
.media-tools { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 16px; }
.media-tools > .field { max-width: 320px; }
.media-sort { display: flex; align-items: center; gap: 10px; }
.media-sort .field { width: auto; height: 36px; }
.media-card { padding: 18px; display: grid; gap: 12px; }
.media-thumb { aspect-ratio: 16 / 10; background: var(--color-surface2); border: 1px solid var(--color-hairline); overflow: hidden; display: grid; place-items: center; }
.media-thumb img { width: 100%; height: 100%; object-fit: cover; }
.media-name { font-size: 14px; font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.media-foot { justify-content: space-between; padding-top: 8px; border-top: 1px solid var(--color-hairline); }
.media-drop { position: fixed; inset: 0; z-index: 50; display: grid; place-items: center; background: color-mix(in srgb, var(--color-black, #000) 70%, transparent); border: 2px dashed var(--color-primary); pointer-events: none; }
.media-drop .label { font-size: 16px; color: var(--color-white); }
@media (max-width: 640px) { .media-tools > .field { max-width: none; width: 100%; } }
</style>
