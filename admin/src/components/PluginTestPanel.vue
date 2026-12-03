<script setup lang="ts">
import { ref } from 'vue'
import { apiRequest, type PluginTestResult } from '../lib/api'
import { t } from '../lib/i18n'

const props = defineProps<{ slug: string; type: string }>()

const samples: Record<string, unknown> = {
  address: { zip: '01310100' },
  shipping: {
    origin_zip: '01310100',
    dest_zip: '20040002',
    items: [{ sku: 'TEST', quantity: 1, weight_grams: 300 }],
  },
}
const testable = props.type in samples
const input = ref(JSON.stringify(samples[props.type] ?? {}, null, 2))
const result = ref<PluginTestResult | null>(null)
const failure = ref('')
const running = ref(false)

async function run() {
  failure.value = ''
  result.value = null
  let body: string
  try {
    body = JSON.stringify(JSON.parse(input.value))
  } catch {
    failure.value = t('plugins.testBadJson')
    return
  }
  running.value = true
  try {
    result.value = await apiRequest<PluginTestResult>(`/api/v1/admin/plugins/${props.slug}/test`, {
      method: 'POST',
      body,
    })
  } catch (err) {
    failure.value = err instanceof Error ? err.message : String(err)
  } finally {
    running.value = false
  }
}
</script>

<template>
  <section class="card" style="display: grid; gap: 14px">
    <p v-if="!testable" class="muted" style="margin: 0">{{ t('plugins.testUnavailable') }}</p>
    <template v-else>
      <p class="muted" style="margin: 0; font-size: 13px">{{ t('plugins.testHint') }}</p>
      <textarea v-model="input" class="field mono" rows="10" spellcheck="false" :aria-label="t('plugins.testInput')" style="font-size: 12px; height: auto; min-height: 180px; padding-block: 12px; resize: vertical"></textarea>
      <div>
        <button type="button" class="btn btn--primary" :disabled="running" @click="run">
          {{ running ? t('plugins.testRunning') : t('plugins.testRun') }}
        </button>
      </div>
      <p v-if="failure" role="alert" style="margin: 0; color: var(--color-primary)">{{ failure }}</p>
      <template v-if="result">
        <div class="ob-row">
          <span class="status" :class="{ 'status--on': result.ok }">{{ result.ok ? t('plugins.testOk') : t('plugins.testFail') }}</span>
          <span class="mono muted" style="font-size: 12px">{{ result.function }} · {{ result.duration_ms }} ms</span>
        </div>
        <pre style="white-space: pre-wrap; overflow-wrap: anywhere; font-size: 12px; margin: 0">{{ result.ok ? JSON.stringify(result.output, null, 2) : result.error }}</pre>
      </template>
    </template>
  </section>
</template>
