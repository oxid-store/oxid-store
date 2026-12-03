<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { apiRequest, type PluginInspection, type PluginView } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import PluginInstallModal from '../components/PluginInstallModal.vue'

const plugins = ref<PluginView[]>([])
const loading = ref(true)
const inspecting = ref(false)
const installing = ref(false)
const pending = ref<{ file: File; inspection: PluginInspection } | null>(null)
const query = ref('')
const typeFilter = ref('')
const statusFilter = ref('')
const { error, feedback, showError, showSuccess, clear } = useFeedback()

const types = computed(() => [...new Set(plugins.value.map((p) => p.plugin_type))].sort())
const filtered = computed(() => {
  const q = query.value.trim().toLowerCase()
  return plugins.value.filter(
    (p) =>
      (!q || p.name.toLowerCase().includes(q) || p.slug.includes(q)) &&
      (!typeFilter.value || p.plugin_type === typeFilter.value) &&
      (!statusFilter.value || p.is_active === (statusFilter.value === 'active')),
  )
})

async function loadPlugins() {
  loading.value = true
  try {
    plugins.value = await apiRequest<PluginView[]>('/api/v1/admin/plugins')
  } catch (err) {
    showError(err)
  } finally {
    loading.value = false
  }
}

function packageForm(file: File) {
  const fd = new FormData()
  fd.append('file', file)
  return fd
}

async function inspectPackage(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return

  inspecting.value = true
  clear()
  try {
    const inspection = await apiRequest<PluginInspection>('/api/v1/admin/plugins/inspect', {
      method: 'POST',
      body: packageForm(file),
    })
    pending.value = { file, inspection }
  } catch (err) {
    showError(err)
  } finally {
    inspecting.value = false
  }
}

async function confirmInstall() {
  if (!pending.value) return
  installing.value = true
  clear()
  try {
    const installed = await apiRequest<PluginView>('/api/v1/admin/plugins/upload', {
      method: 'POST',
      body: packageForm(pending.value.file),
    })
    showSuccess(t('plugins.installed', {
      name: installed.name,
      version: installed.version,
      slug: installed.slug,
    }))
    await loadPlugins()
  } catch (err) {
    showError(err)
  } finally {
    pending.value = null
    installing.value = false
  }
}

async function togglePlugin(plugin: PluginView) {
  clear()
  try {
    await apiRequest(`/api/v1/admin/plugins/${plugin.slug}/toggle`, {
      method: 'PATCH',
      body: JSON.stringify({ is_active: !plugin.is_active }),
    })
    showSuccess(
      !plugin.is_active
        ? t('plugins.toggledOn', { name: plugin.name })
        : t('plugins.toggledOff', { name: plugin.name }),
    )
    await loadPlugins()
  } catch (err) {
    showError(err)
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

      <label class="btn btn--primary btn--file">
        {{ inspecting ? t('plugins.inspecting') : t('plugins.installBtn') }}
        <input type="file" accept=".zip,.oxid" class="sr-only" :disabled="inspecting" @change="inspectPackage" />
      </label>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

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
        <span class="tag">{{ t('plugins.builtIn') }}</span>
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
      <div class="ob-row" style="flex-wrap: wrap">
        <input v-model="query" type="search" class="field" style="flex: 1; min-width: 220px" :placeholder="t('plugins.search')" :aria-label="t('plugins.search')" />
        <select v-model="typeFilter" class="field" style="width: auto" :aria-label="t('plugins.allTypes')">
          <option value="">{{ t('plugins.allTypes') }}</option>
          <option v-for="type in types" :key="type" :value="type">{{ type }}</option>
        </select>
        <select v-model="statusFilter" class="field" style="width: auto" :aria-label="t('plugins.allStatus')">
          <option value="">{{ t('plugins.allStatus') }}</option>
          <option value="active">{{ t('common.active') }}</option>
          <option value="inactive">{{ t('common.inactive') }}</option>
        </select>
      </div>

      <section class="card" style="display: grid; gap: 0">
        <p v-if="filtered.length === 0" class="muted" style="margin: 0">{{ t('plugins.noMatch') }}</p>
        <div
          v-for="plugin in filtered"
          :key="plugin.id"
          class="ob-row"
          style="justify-content: space-between; flex-wrap: wrap; padding: 14px 0; border-bottom: 1px solid var(--color-hairline)"
        >
          <router-link :to="`/plugins/${plugin.slug}`" style="color: inherit; text-decoration: none; flex: 1; min-width: 220px">
            <div style="font-size: 16px; font-weight: 500">{{ plugin.name }}</div>
            <div class="mono muted" style="font-size: 12px">{{ plugin.slug }} · v{{ plugin.version }}</div>
          </router-link>
          <div class="ob-row">
            <span class="tag">{{ plugin.plugin_type }}</span>
            <span v-if="plugin.manifest.agents_md" class="tag">AGENTS.md</span>
            <span class="status" :class="{ 'status--on': plugin.is_active }">
              {{ plugin.is_active ? t('common.active') : t('common.inactive') }}
            </span>
            <button
              type="button"
              class="toggle"
              role="switch"
              :aria-checked="plugin.is_active"
              :aria-label="`${plugin.name} · ${plugin.is_active ? t('common.active') : t('common.inactive')}`"
              @click="togglePlugin(plugin)"
            ></button>
            <router-link :to="`/plugins/${plugin.slug}`" class="btn btn--ghost btn--sm">{{ t('plugins.details') }}</router-link>
          </div>
        </div>
      </section>
    </template>

    <PluginInstallModal
      v-if="pending"
      :inspection="pending.inspection"
      :busy="installing"
      @confirm="confirmInstall"
      @close="pending = null"
    />

    <div class="cross" aria-hidden="true">+ + + + + + + + + + + +</div>
  </div>
</template>
