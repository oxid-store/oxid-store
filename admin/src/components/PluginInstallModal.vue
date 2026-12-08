<script setup lang="ts">
import IntegrationGrants from './IntegrationGrants.vue'
import PluginAccess from './PluginAccess.vue'
import { computed, onBeforeUnmount, onMounted } from 'vue'
import type { PluginInspection } from '../lib/api'
import { t } from '../lib/i18n'

const props = defineProps<{ inspection: PluginInspection; busy: boolean; error?: string }>()
const emit = defineEmits<{ (e: 'confirm'): void; (e: 'close'): void }>()

const blockedReason = computed(() => {
  if (props.inspection.missing_exports.length > 0) return t('plugins.missing')
  if (props.inspection.incompatible) return props.inspection.incompatible
  if (props.inspection.change === 'conflict') return t('plugins.conflict')
  return ''
})
const blocked = computed(() => blockedReason.value !== '')
const headline = computed(() => {
  const { change, installed, manifest } = props.inspection
  const params = { from: installed?.version ?? '', to: manifest.version }
  if (change === 'new') return t('plugins.newInstall')
  if (change === 'downgrade') return t('plugins.downgrade', params)
  if (change === 'reinstall') return t('plugins.reinstall', params)
  return t('plugins.update', params)
})
const notice = computed(() => {
  if (props.inspection.will_deactivate) return t('plugins.willDeactivate')
  if (props.inspection.installed?.is_active) return t('plugins.keepsActive')
  return t('plugins.startsInactive')
})

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') emit('close')
}
onMounted(() => window.addEventListener('keydown', onKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
  <!-- Teleported: inside a page that animates (transform), fixed positioning would be relative to the page, not the window. -->
  <Teleport to="body">
    <div
      class="overlay"
      role="dialog"
      aria-modal="true"
      aria-labelledby="plugin-review-title"
      style="position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; padding: 20px"
      @click.self="emit('close')"
    >
      <section
        class="card enter"
        style="width: 100%; max-width: 640px; max-height: 85vh; overflow-y: auto; display: grid; gap: 16px; border-color: var(--color-hairline-strong)"
      >
        <div class="card__head" style="margin-bottom: 0">
          <span id="plugin-review-title">{{ t('plugins.reviewTitle') }}</span>
          <span class="tag">{{ t(`plugins.cat.${inspection.manifest.category}`) }} · {{ inspection.manifest.type }}</span>
        </div>

        <div>
          <h2 style="margin: 0 0 4px; font-size: 20px; font-weight: 500">{{ inspection.manifest.name }}</h2>
          <div class="mono muted" style="font-size: 12px">
            {{ inspection.manifest.slug }} · v{{ inspection.manifest.version }}
            <template v-if="inspection.manifest.author"> · {{ inspection.manifest.author }}</template>
          </div>
          <div class="muted" style="font-size: 13px; margin-top: 4px">
            {{ headline }}
          </div>
        </div>

        <div class="ob-row" style="flex-wrap: wrap">
          <span class="label">{{ t('plugins.sandboxHttp') }}</span>
          <span v-if="inspection.manifest.permissions.length === 0" class="muted">{{ t('plugins.noPerms') }}</span>
          <span v-for="host in inspection.manifest.permissions" :key="host" class="tag tag--primary">
            {{ host }}<template v-if="inspection.installed && inspection.new_permissions.includes(host)"> · {{ t('plugins.newPerm') }}</template>
          </span>
        </div>
        <IntegrationGrants :manifest="inspection.manifest" :new-grants="inspection.installed ? inspection.new_permissions : []" />

        <PluginAccess :manifest="inspection.manifest" :new-grants="inspection.installed ? inspection.new_permissions : []" />

        <p v-if="inspection.data_change" class="muted" style="margin: 0; font-size: 13px">
          {{ t(inspection.data_change.to > inspection.data_change.from ? 'plugins.dataUpgrade' : 'plugins.dataDowngrade', inspection.data_change) }}
        </p>

        <div v-if="inspection.required_exports.length > 0" class="ob-row" style="flex-wrap: wrap">
          <span class="label">{{ t('plugins.exports') }}</span>
          <span v-for="name in inspection.required_exports" :key="name" class="tag">
            {{ inspection.missing_exports.includes(name) ? '✗' : '✓' }} {{ name }}
          </span>
        </div>

        <div class="mono muted" style="font-size: 11px; word-break: break-all">
          plugin.wasm {{ (inspection.wasm_size / 1024).toFixed(0) }} KB · sha256 {{ inspection.sha256 }}
        </div>

        <details v-if="inspection.manifest.agents_md">
          <summary class="label" style="cursor: pointer">AGENTS.md</summary>
          <p class="muted" style="font-size: 13px">{{ t('plugins.agentsWarn') }}</p>
          <pre style="white-space: pre-wrap; font-size: 12px; max-height: 240px; overflow: auto">{{ inspection.manifest.agents_md }}</pre>
        </details>

        <p v-if="error" role="alert" style="margin: 0; padding: 10px 12px; border: 1px solid var(--color-primary); border-left-width: 3px; font-size: 14px">
          {{ error }}
        </p>
        <p style="margin: 0; font-size: 14px">{{ blocked ? blockedReason : notice }}</p>
        <p class="muted" style="margin: 0; font-size: 13px">{{ t('plugins.trust') }}</p>

        <div class="ob-row" style="justify-content: flex-end">
          <button type="button" class="btn btn--ghost" @click="emit('close')">{{ t('common.cancel') }}</button>
          <button type="button" class="btn btn--primary" :disabled="blocked || busy" @click="emit('confirm')">
            {{ busy ? t('plugins.installing') : inspection.installed ? t('plugins.confirmUpdate') : t('plugins.confirmInstall') }}
          </button>
        </div>
      </section>
    </div>
  </Teleport>
</template>
