<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, type AddLicenseKeysResult, type LicensePoolSummary } from '../lib/api'
import { t } from '../lib/i18n'

const props = defineProps<{ productId: string }>()

const summary = ref<LicensePoolSummary | null>(null)
const text = ref('')
const saving = ref(false)
const notice = ref('')
const failure = ref('')

async function load() {
  failure.value = ''
  try {
    summary.value = await apiRequest<LicensePoolSummary>(
      `/api/v1/admin/products/${props.productId}/license-keys`,
    )
  } catch (err) {
    failure.value = err instanceof Error ? err.message : String(err)
  }
}

async function addKeys() {
  if (!text.value.trim()) return
  saving.value = true
  failure.value = ''
  notice.value = ''
  try {
    const res = await apiRequest<AddLicenseKeysResult>(
      `/api/v1/admin/products/${props.productId}/license-keys`,
      {
        method: 'POST',
        body: JSON.stringify({ text: text.value }),
      },
    )
    summary.value = res.summary
    text.value = ''
    notice.value = t('lic.addedResult', { added: res.added, skipped: res.skipped })
  } catch (err) {
    failure.value = err instanceof Error ? err.message : String(err)
  } finally {
    saving.value = false
  }
}

onMounted(load)
</script>

<template>
  <div class="ob-divider" style="display: grid; gap: 10px; padding-top: 12px; margin-top: 8px">
    <div class="ob-row" style="justify-content: space-between; flex-wrap: wrap; gap: 8px">
      <span class="label" style="margin: 0">{{ t('lic.poolTitle') }}</span>
      <div v-if="summary" class="ob-row" style="gap: 6px; flex-wrap: wrap">
        <span class="tag mono">{{ t('lic.available', { n: summary.available }) }}</span>
        <span class="tag mono">{{ t('lic.used', { n: summary.assigned }) }}</span>
        <span v-if="summary.revoked > 0" class="tag mono">{{ t('lic.revokedCount', { n: summary.revoked }) }}</span>
      </div>
    </div>
    <div class="field-wrap">
      <label class="label" for="pe-license-keys">{{ t('lic.pasteLabel') }}</label>
      <textarea
        id="pe-license-keys"
        v-model="text"
        rows="4"
        class="field field--area mono"
        :placeholder="t('lic.pastePlaceholder')"
      ></textarea>
    </div>
    <div class="ob-row" style="gap: 10px; flex-wrap: wrap">
      <button
        type="button"
        class="btn btn--primary btn--sm"
        :disabled="saving || !text.trim()"
        @click="addKeys"
      >
        {{ saving ? t('lic.adding') : t('lic.addBtn') }}
      </button>
      <span v-if="notice" role="status" class="muted" style="font-size: 13px">{{ notice }}</span>
      <span v-if="failure" role="alert" style="font-size: 13px; color: var(--color-primary)">{{ failure }}</span>
    </div>
  </div>
</template>
