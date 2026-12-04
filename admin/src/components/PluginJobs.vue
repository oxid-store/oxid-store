<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, type PluginJob } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'

const props = defineProps<{ slug: string }>()
const jobs = ref<PluginJob[]>([])

onMounted(async () => {
  jobs.value = await apiRequest<PluginJob[]>(`/api/v1/admin/plugin-jobs/${props.slug}`).catch(() => [])
})
</script>

<template>
  <div v-if="jobs.length" style="display: grid; gap: 8px">
    <span class="label">{{ t('as.jobs') }}</span>
    <ul class="list">
      <li v-for="job in jobs.slice(0, 10)" :key="job.id">
        <span><span class="mono">{{ job.event_type }}</span><span v-if="job.last_error" class="muted"> · {{ job.last_error }}</span></span>
        <span class="ob-row">
          <span class="mono muted" style="font-size: 12px">{{ formatDateTime(job.created_at) }}</span>
          <span class="status" :class="{ 'status--on': job.status === 'done' }">{{ t(`as.job.${job.status}`) }}</span>
        </span>
      </li>
    </ul>
  </div>
</template>
