<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, type ProductFile } from '../lib/api'
import { confirmDanger } from '../lib/confirm'
import { formatDateTime, t } from '../lib/i18n'

const props = defineProps<{ productId: string }>()

const files = ref<ProductFile[]>([])
const loading = ref(true)
const uploading = ref(false)
const failure = ref('')
const input = ref<HTMLInputElement | null>(null)

function size(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / 1024 / 1024).toFixed(1)} MB`
  return `${(bytes / 1024 / 1024 / 1024).toFixed(2)} GB`
}

async function load() {
  try {
    files.value = await apiRequest<ProductFile[]>(`/api/v1/admin/products/${props.productId}/files`)
  } catch (err) {
    failure.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

async function upload(event: Event) {
  const target = event.target as HTMLInputElement
  const file = target.files?.[0]
  if (!file) return
  uploading.value = true
  failure.value = ''
  try {
    const body = new FormData()
    body.append('file', file)
    await apiRequest(`/api/v1/admin/products/${props.productId}/files`, { method: 'POST', body })
    await load()
  } catch (err) {
    failure.value = err instanceof Error ? err.message : String(err)
  } finally {
    uploading.value = false
    target.value = ''
  }
}

async function remove(file: ProductFile) {
  if (!(await confirmDanger(t('files.confirmDelete', { name: file.file_name })))) return
  failure.value = ''
  try {
    await apiRequest(`/api/v1/admin/products/${props.productId}/files/${file.id}`, { method: 'DELETE' })
    await load()
  } catch (err) {
    failure.value = err instanceof Error ? err.message : String(err)
  }
}

onMounted(load)
</script>

<template>
  <section class="card" style="display: grid; gap: 14px">
    <div class="card__head" style="margin-bottom: 0">
      <span>{{ t('files.title') }}</span>
      <button type="button" class="btn btn--primary btn--sm" :disabled="uploading" @click="input?.click()">
        {{ uploading ? t('files.uploading') : t('files.add') }}
      </button>
      <input ref="input" type="file" hidden @change="upload" />
    </div>
    <p class="muted" style="margin: 0; font-size: 13px">{{ t('files.hint') }}</p>
    <p v-if="failure" role="alert" style="margin: 0; color: var(--color-primary)">{{ failure }}</p>
    <div v-if="loading" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    <p v-else-if="files.length === 0" class="muted" style="margin: 0">{{ t('files.empty') }}</p>
    <ul v-else class="list">
      <li v-for="f in files" :key="f.id" style="flex-wrap: wrap; gap: 10px">
        <div>
          <div>{{ f.file_name }}</div>
          <div class="muted mono" style="font-size: 12px">
            {{ size(f.size_bytes) }} · {{ f.content_type }} · sha256 {{ f.sha256.slice(0, 12) }} · {{ formatDateTime(f.created_at) }}
          </div>
        </div>
        <button type="button" class="btn btn--sm" @click="remove(f)">{{ t('common.delete') }}</button>
      </li>
    </ul>
  </section>
</template>
