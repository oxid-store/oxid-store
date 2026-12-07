<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, type PluginVersion } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { confirmDialog } from '../lib/confirm'

const props = defineProps<{ slug: string }>()
const emit = defineEmits<{ (e: 'changed', version: string): void }>()

const versions = ref<PluginVersion[]>([])
const loading = ref(true)
const busy = ref('')
const failure = ref('')

async function load() {
  try {
    versions.value = await apiRequest<PluginVersion[]>(`/api/v1/admin/plugins/${props.slug}/versions`)
  } catch (err) {
    failure.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

async function activate(version: string, restoreData = false) {
  if (!restoreData && !await confirmDialog(t('plugins.confirmRollback', { version }))) return
  busy.value = version
  failure.value = ''
  try {
    await apiRequest(
      `/api/v1/admin/plugins/${props.slug}/versions/${encodeURIComponent(version)}/activate${restoreData ? '?restore_data=true' : ''}`,
      { method: 'POST' },
    )
    emit('changed', version)
    await load()
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err)
    // Voltar para um formato de dados mais antigo troca os dados atuais pela cópia: pede confirmação.
    if (!restoreData && message.includes('Confirm to restore the earlier copy')) {
      busy.value = ''
      if (await confirmDialog(`${message}\n\n${t('plugins.confirmDataRestore')}`)) {
        await activate(version, true)
      }
      return
    }
    failure.value = message
  } finally {
    busy.value = ''
  }
}

onMounted(load)
</script>

<template>
  <section class="card" style="display: grid; gap: 12px">
    <p class="muted" style="margin: 0; font-size: 13px">{{ t('plugins.versionsHint') }}</p>
    <p v-if="failure" role="alert" style="margin: 0; color: var(--color-primary)">{{ failure }}</p>
    <div v-if="loading" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    <ul v-else class="list">
      <li v-for="item in versions" :key="item.version" style="flex-wrap: wrap; gap: 10px">
        <div>
          <div class="mono">v{{ item.version }}</div>
          <div class="muted" style="font-size: 12px">{{ formatDateTime(item.installed_at) }} · {{ item.sha256.slice(0, 12) }}</div>
          <div v-if="item.incompatible" class="muted" style="font-size: 12px">{{ item.incompatible }}</div>
        </div>
        <span v-if="item.is_current" class="tag tag--primary">{{ t('plugins.current') }}</span>
        <button v-else type="button" class="btn btn--sm" :disabled="busy !== '' || !!item.incompatible" @click="activate(item.version)">
          {{ busy === item.version ? t('plugins.restoring') : t('plugins.restore') }}
        </button>
      </li>
    </ul>
  </section>
</template>
