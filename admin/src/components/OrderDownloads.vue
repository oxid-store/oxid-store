<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest } from '../lib/api'
import { t } from '../lib/i18n'

interface DownloadRow {
  grant_id: string
  file_name: string
  download_count: number
  max_downloads: number
  revoked: boolean
  url: string | null
}

const props = defineProps<{ orderId: string }>()
const rows = ref<DownloadRow[]>([])
const failure = ref('')
const sent = ref(false)

async function load() {
  try {
    rows.value = await apiRequest<DownloadRow[]>(`/api/v1/admin/orders/${props.orderId}/downloads`)
  } catch (err) {
    failure.value = err instanceof Error ? err.message : String(err)
  }
}

async function act(row: DownloadRow, action: 'reset' | 'revoke' | 'restore') {
  failure.value = ''
  try {
    await apiRequest(`/api/v1/admin/orders/${props.orderId}/downloads/${row.grant_id}/${action}`, { method: 'POST' })
    await load()
  } catch (err) {
    failure.value = err instanceof Error ? err.message : String(err)
  }
}

async function send() {
  failure.value = ''
  sent.value = false
  try {
    await apiRequest(`/api/v1/admin/orders/${props.orderId}/downloads/send`, { method: 'POST' })
    sent.value = true
  } catch (err) {
    failure.value = err instanceof Error ? err.message : String(err)
  }
}

onMounted(load)
</script>

<template>
  <section v-if="rows.length > 0" class="card col-12" style="display: grid; gap: 12px">
    <div class="card__head" style="margin-bottom: 0">
      <span>{{ t('dl.title') }}</span>
      <button type="button" class="btn btn--sm" @click="send">{{ t('dl.send') }}</button>
    </div>
    <p v-if="sent" role="status" style="margin: 0">{{ t('dl.sent') }}</p>
    <p v-if="failure" role="alert" style="margin: 0; color: var(--color-primary)">{{ failure }}</p>
    <ul class="list">
      <li v-for="r in rows" :key="r.grant_id" style="flex-wrap: wrap; gap: 10px">
        <div>
          <div>{{ r.file_name }}</div>
          <div class="muted mono" style="font-size: 12px">
            {{ t('dl.used', { used: r.download_count, max: r.max_downloads }) }}
            <template v-if="r.revoked"> · {{ t('dl.closed') }}</template>
          </div>
        </div>
        <div class="ob-row">
          <button type="button" class="btn btn--sm" :disabled="r.download_count === 0" @click="act(r, 'reset')">{{ t('dl.reset') }}</button>
          <button v-if="!r.revoked" type="button" class="btn btn--sm" @click="act(r, 'revoke')">{{ t('dl.revoke') }}</button>
          <button v-else type="button" class="btn btn--sm" @click="act(r, 'restore')">{{ t('dl.restore') }}</button>
        </div>
      </li>
    </ul>
  </section>
</template>
