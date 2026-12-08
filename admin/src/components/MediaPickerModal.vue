<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { apiRequest, type MediaAsset, type PaginatedMedia } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from './FeedbackBar.vue'

const emit = defineEmits<{
  (e: 'select', asset: MediaAsset): void
  (e: 'close'): void
}>()

const items = ref<MediaAsset[]>([])
const activeProvider = ref('local-storage')
const loading = ref(true)
const uploading = ref(false)
const { error, showError, clear } = useFeedback()

async function loadMedia() {
  loading.value = true
  clear()
  try {
    const res = await apiRequest<PaginatedMedia>('/api/v1/admin/media?per_page=60')
    items.value = res.items
    activeProvider.value = res.active_provider
  } catch (err) {
    showError(err)
  } finally {
    loading.value = false
  }
}

async function uploadAndSelect(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return

  uploading.value = true
  clear()
  const fd = new FormData()
  fd.append('file', file)

  try {
    const created = await apiRequest<MediaAsset>('/api/v1/admin/media/upload', {
      method: 'POST',
      body: fd,
    })
    input.value = ''
    items.value = [created, ...items.value]
    emit('select', created)
  } catch (err) {
    showError(err)
  } finally {
    uploading.value = false
  }
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') emit('close')
}

onMounted(() => {
  window.addEventListener('keydown', onKeydown)
  loadMedia()
})
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
  <!-- Teleported: inside a page that animates (transform), fixed positioning would be relative to the page, not the window. -->
  <Teleport to="body">
    <div
      class="overlay"
      role="dialog"
      aria-modal="true"
      aria-labelledby="media-picker-title"
      style="position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; padding: 20px"
      @click.self="emit('close')"
    >
      <section
        class="card enter"
        style="width: 100%; max-width: 820px; max-height: 85vh; display: flex; flex-direction: column; gap: 18px; border-color: var(--color-hairline-strong)"
      >
        <div class="card__head" style="margin-bottom: 0">
          <div class="ob-row">
            <span id="media-picker-title">{{ t('media.pickerTitle') }}</span>
            <span class="status status--on">{{ activeProvider }}</span>
          </div>

          <div class="ob-row">
            <label class="btn btn--primary btn--sm btn--file">
              {{ uploading ? t('media.uploading') : t('media.uploadBtn') }}
              <input
                type="file"
                accept="image/*"
                class="sr-only"
                :disabled="uploading"
                @change="uploadAndSelect"
              />
            </label>
            <button type="button" class="btn btn--ghost btn--sm" :aria-label="t('ax.close')" @click="emit('close')">
              {{ t('media.pickerClose') }}
            </button>
          </div>
        </div>

        <p class="muted" style="margin: 0; font-size: 13px">{{ t('media.pickerHint') }}</p>

        <FeedbackBar :error="error" />

        <div v-if="loading" style="padding: 24px 0">
          <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
        </div>

        <div v-else-if="items.length === 0" class="ob-ma" style="min-height: 140px">
          <span class="label">{{ t('media.emptyTitle') }}</span>
        </div>

        <div
          v-else
          style="
            display: grid;
            grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
            gap: 12px;
            overflow-y: auto;
            padding-right: 4px;
          "
        >
          <button
            v-for="asset in items"
            :key="asset.id"
            type="button"
            style="
              background: var(--color-surface2);
              border: 1px solid var(--color-hairline);
              border-radius: var(--radius-control);
              padding: 8px;
              text-align: left;
              cursor: pointer;
              display: grid;
              gap: 8px;
              color: var(--color-white);
            "
            @click="emit('select', asset)"
          >
            <div style="aspect-ratio: 1 / 1; overflow: hidden; background: var(--color-canvas); border: 1px solid var(--color-hairline)">
              <img :src="asset.url" :alt="asset.alt_text || asset.filename" style="width: 100%; height: 100%; object-fit: cover" />
            </div>
            <span style="font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
              {{ asset.filename }}
            </span>
            <span class="mono muted" style="font-size: 10px">{{ asset.storage_provider }}</span>
          </button>
        </div>
      </section>
    </div>
  </Teleport>
</template>
