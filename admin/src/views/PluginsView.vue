<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { apiRequest, type PluginView } from '../lib/api'
import { t } from '../lib/i18n'

const plugins = ref<PluginView[]>([])
const configDrafts = reactive<Record<string, Record<string, unknown>>>({})
const loading = ref(true)
const uploading = ref(false)
const error = ref('')
const feedback = ref('')

async function loadPlugins() {
  loading.value = true
  error.value = ''
  try {
    const res = await apiRequest<PluginView[]>('/api/v1/admin/plugins')
    plugins.value = res
    for (const p of res) {
      const draft: Record<string, unknown> = { ...(p.config || {}) }
      for (const field of p.manifest.config_schema) {
        if (draft[field.key] === undefined) {
          draft[field.key] = field.default ?? (field.type === 'boolean' ? false : '')
        }
      }
      configDrafts[p.slug] = draft
    }
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
}

async function uploadPackage(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return

  uploading.value = true
  error.value = ''
  feedback.value = ''
  const fd = new FormData()
  fd.append('file', file)

  try {
    const installed = await apiRequest<PluginView>('/api/v1/admin/plugins/upload', {
      method: 'POST',
      body: fd,
    })
    input.value = ''
    feedback.value = t('plugins.installed', {
      name: installed.name,
      version: installed.version,
      slug: installed.slug,
    })
    await loadPlugins()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    uploading.value = false
  }
}

async function togglePlugin(plugin: PluginView) {
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest(`/api/v1/admin/plugins/${plugin.slug}/toggle`, {
      method: 'PATCH',
      body: JSON.stringify({ is_active: !plugin.is_active }),
    })
    feedback.value = !plugin.is_active
      ? t('plugins.toggledOn', { name: plugin.name })
      : t('plugins.toggledOff', { name: plugin.name })
    await loadPlugins()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function saveConfig(slug: string) {
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest(`/api/v1/admin/plugins/${slug}/config`, {
      method: 'PUT',
      body: JSON.stringify(configDrafts[slug] || {}),
    })
    feedback.value = t('plugins.configSaved', { slug })
    await loadPlugins()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function removePlugin(plugin: PluginView) {
  if (!confirm(t('plugins.confirmRemove', { name: plugin.name }))) return
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest(`/api/v1/admin/plugins/${plugin.slug}`, { method: 'DELETE' })
    feedback.value = t('plugins.removed', { name: plugin.name })
    await loadPlugins()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

onMounted(loadPlugins)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('plugins.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('plugins.title') }}</h1>
      </div>

      <label class="btn btn--primary">
        {{ uploading ? t('plugins.installing') : t('plugins.installBtn') }}
        <input
          type="file"
          accept=".zip,.oxid"
          style="display: none"
          :disabled="uploading"
          @change="uploadPackage"
        />
      </label>
    </header>

    <div v-if="error" class="toast">
      <span class="toast__key">{{ t('common.error') }}</span>
      <span>{{ error }}</span>
    </div>
    <div v-if="feedback" class="toast">
      <span class="toast__key">WASM</span>
      <span>{{ feedback }}</span>
    </div>

    <section class="card">
      <div class="card__head">
        <span>{{ t('plugins.nativeCard') }}</span>
        <span class="status status--on">{{ t('common.active') }}</span>
      </div>
      <div class="ob-row" style="justify-content: space-between">
        <div>
          <span class="mono">pix-mock</span>
          <span class="muted" style="margin-left: 12px; font-size: 14px">
            {{ t('plugins.nativeDesc') }}
          </span>
        </div>
        <span class="tag">BUILT-IN</span>
      </div>
    </section>

    <div v-if="loading" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <section v-else-if="plugins.length === 0" class="card ob-ma">
      <span class="label">{{ t('plugins.emptyTitle') }}</span>
      <span class="muted">{{ t('plugins.emptyDesc') }}</span>
    </section>

    <template v-else>
      <section v-for="plugin in plugins" :key="plugin.id" class="card">
        <div class="card__head">
          <div class="ob-row">
            <span class="tag">{{ plugin.plugin_type }}</span>
            <span class="mono">{{ plugin.slug }} · v{{ plugin.version }}</span>
          </div>

          <div class="ob-row">
            <span class="status" :class="{ 'status--on': plugin.is_active }">
              {{ plugin.is_active ? t('common.active') : t('common.inactive') }}
            </span>
            <button
              type="button"
              class="toggle"
              role="switch"
              :aria-checked="plugin.is_active"
              :aria-label="plugin.name"
              @click="togglePlugin(plugin)"
            ></button>
            <button type="button" class="btn btn--ghost btn--sm" @click="removePlugin(plugin)">
              {{ t('common.remove') }}
            </button>
          </div>
        </div>

        <h2 style="margin: 0 0 8px; font-size: 22px; font-weight: 500">{{ plugin.name }}</h2>

        <div v-if="plugin.manifest.permissions.length > 0" class="ob-row" style="margin-bottom: 20px">
          <span class="label">{{ t('plugins.sandboxHttp') }}</span>
          <span v-for="host in plugin.manifest.permissions" :key="host" class="tag tag--primary">
            {{ host }}
          </span>
        </div>

        <form
          v-if="plugin.manifest.config_schema.length > 0 && configDrafts[plugin.slug]"
          style="border-top: 1px solid var(--color-hairline); padding-top: 20px; display: grid; gap: 18px"
          @submit.prevent="saveConfig(plugin.slug)"
        >
          <div class="label">{{ t('plugins.configSchema') }}</div>

          <div class="ob-grid-2">
            <div v-for="field in plugin.manifest.config_schema" :key="field.key" class="field-wrap">
              <label class="label" :for="`${plugin.slug}-${field.key}`">
                {{ field.label }}
                <span v-if="field.required" style="color: var(--color-primary)">*</span>
              </label>

              <div v-if="field.type === 'boolean'" class="ob-row" style="min-height: 44px">
                <button
                  type="button"
                  class="toggle"
                  role="switch"
                  :aria-checked="Boolean(configDrafts[plugin.slug][field.key])"
                  @click="configDrafts[plugin.slug][field.key] = !configDrafts[plugin.slug][field.key]"
                ></button>
                <span class="muted" style="font-size: 14px">{{ field.description || t('plugins.enabled') }}</span>
              </div>

              <select
                v-else-if="field.type === 'select'"
                :id="`${plugin.slug}-${field.key}`"
                v-model="configDrafts[plugin.slug][field.key]"
                class="field"
              >
                <option v-for="opt in field.options || []" :key="opt" :value="opt">{{ opt }}</option>
              </select>

              <input
                v-else
                :id="`${plugin.slug}-${field.key}`"
                v-model="configDrafts[plugin.slug][field.key]"
                :type="field.type === 'password' || field.secret ? 'password' : field.type === 'number' ? 'number' : 'text'"
                :required="field.required"
                :placeholder="field.description || field.key"
                class="field"
              />
            </div>
          </div>

          <div>
            <button type="submit" class="btn">{{ t('plugins.saveConfig') }}</button>
          </div>
        </form>
      </section>
    </template>

    <div class="cross">+ + + + + + + + + + + +</div>
  </div>
</template>
