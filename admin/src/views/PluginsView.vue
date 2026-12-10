<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { apiRequest, type PluginInspection, type PluginView, type StoreSettings } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import PluginInstallModal from '../components/PluginInstallModal.vue'

const plugins = ref<PluginView[]>([])
const loading = ref(true)
const inspecting = ref(false)
const installing = ref(false)
const installError = ref('')
const pending = ref<{ file: File; inspection: PluginInspection } | null>(null)
const query = ref('')
const categoryFilter = ref('')
const statusFilter = ref('')
const { error, feedback, showError, showSuccess, clear } = useFeedback()

// Os embutidos ficam fora da lista até serem escolhidos no filtro.
const NATIVE = 'native'
const categories = computed(() => [...new Set(plugins.value.map((p) => p.manifest.category))].sort())
const filtered = computed(() => {
  const q = query.value.trim().toLowerCase()
  return plugins.value.filter(
    (p) =>
      (!q || p.name.toLowerCase().includes(q) || p.slug.includes(q)) &&
      (!categoryFilter.value || p.manifest.category === categoryFilter.value) &&
      (!statusFilter.value || p.is_active === (statusFilter.value === 'active')),
  )
})

const groups = computed(() =>
  [...new Set(filtered.value.map((p) => p.manifest.category))].sort().map((category) => {
    const items = filtered.value.filter((p) => p.manifest.category === category)
    return {
      category,
      items,
      // Only one active plugin answers for these types: warn when more than one is on.
      shadowed: ['storage', 'address', 'email', 'ai'].some(
        (type) =>
          items.some((p) => p.plugin_type === type) &&
          plugins.value.filter((p) => p.plugin_type === type && p.is_active).length > 1,
      ),
    }
  }),
)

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
  installError.value = ''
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
    pending.value = null
  } catch (err) {
    // Fica no modal: a barra de aviso do topo some de vista quando a página está rolada.
    installError.value = err instanceof Error ? err.message : String(err)
  } finally {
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

// Google Merchant Center comes inside the core: no package, only the switch, off until chosen.
const merchantOn = ref(false)

async function loadMerchant() {
  try {
    merchantOn.value = (await apiRequest<StoreSettings>('/api/v1/admin/settings')).merchant_feed_enabled
  } catch (err) {
    showError(err)
  }
}

async function toggleMerchant() {
  clear()
  const next = !merchantOn.value
  try {
    await apiRequest('/api/v1/admin/settings', {
      method: 'PUT',
      body: JSON.stringify({ merchant_feed_enabled: next }),
    })
    merchantOn.value = next
    const name = 'Google Merchant Center'
    showSuccess(next ? t('plugins.toggledOn', { name }) : t('plugins.toggledOff', { name }))
  } catch (err) {
    showError(err)
  }
}

onMounted(() => {
  loadPlugins()
  loadMerchant()
})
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


    <div class="ob-row" style="flex-wrap: wrap">
      <input v-model="query" type="search" class="field" style="flex: 1; min-width: 220px" :placeholder="t('plugins.search')" :aria-label="t('plugins.search')" />
      <select v-model="categoryFilter" class="field" style="width: auto" :aria-label="t('plugins.allCategories')">
        <option value="">{{ t('plugins.allCategories') }}</option>
        <option v-for="category in categories" :key="category" :value="category">{{ t(`plugins.cat.${category}`) }}</option>
        <option :value="NATIVE">{{ t('plugins.cat.native') }}</option>
      </select>
      <select v-model="statusFilter" class="field" style="width: auto" :aria-label="t('plugins.allStatus')">
        <option value="">{{ t('plugins.allStatus') }}</option>
        <option value="active">{{ t('common.active') }}</option>
        <option value="inactive">{{ t('common.inactive') }}</option>
      </select>
    </div>

    <section v-if="categoryFilter === NATIVE" class="card">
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
          <div class="muted" style="margin-top: 6px; font-size: 12px">{{ t('plugins.nativeNote') }}</div>
        </div>
        <span class="tag">{{ t('plugins.builtIn') }}</span>
      </div>
    </section>

    <div v-else-if="loading" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <section v-else-if="plugins.length === 0" class="card ob-ma">
      <span class="label">{{ t('plugins.emptyTitle') }}</span>
      <span class="muted">{{ t('plugins.emptyDesc') }}</span>
    </section>

    <template v-else>
      <p v-if="filtered.length === 0" class="card muted" style="margin: 0">{{ t('plugins.noMatch') }}</p>
      <section v-for="group in groups" :key="group.category" class="card" style="display: grid; gap: 0">
        <div class="card__head">
          <span>{{ t(`plugins.cat.${group.category}`) }} · {{ group.items.length }}</span>
        </div>
        <p v-if="group.shadowed" class="muted" style="margin: 0; font-size: 13px">{{ t('plugins.shadowed') }}</p>
        <div
          v-for="plugin in group.items"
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
            <span v-if="plugin.in_use" class="tag tag--primary">{{ t('plugins.inUse') }}</span>
            <span v-if="plugin.missing_config.length > 0" class="tag tag--primary">{{ t('plugins.needsConfig') }}</span>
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
              :disabled="!plugin.is_active && plugin.missing_config.length > 0"
              @click="togglePlugin(plugin)"
            ></button>
            <router-link :to="`/plugins/${plugin.slug}`" class="btn btn--ghost btn--sm">{{ t('plugins.details') }}</router-link>
          </div>
        </div>
      </section>
    </template>

    <section class="card">
      <div class="card__head">
        <span>{{ t('plugins.cat.native') }}</span>
      </div>
      <div class="ob-row" style="justify-content: space-between; flex-wrap: wrap">
        <div style="flex: 1; min-width: 220px">
          <div style="font-size: 16px; font-weight: 500">Google Merchant Center</div>
          <div class="muted" style="font-size: 13px">{{ t('plugins.merchantDesc') }}</div>
          <a v-if="merchantOn" class="mono" style="font-size: 12px" href="/feeds/products.xml" target="_blank" rel="noopener">/feeds/products.xml</a>
        </div>
        <div class="ob-row">
          <span class="status" :class="{ 'status--on': merchantOn }">
            {{ merchantOn ? t('common.active') : t('common.inactive') }}
          </span>
          <button
            type="button"
            class="toggle"
            role="switch"
            :aria-checked="merchantOn"
            :aria-label="`Google Merchant Center · ${merchantOn ? t('common.active') : t('common.inactive')}`"
            @click="toggleMerchant"
          ></button>
        </div>
      </div>
    </section>

    <PluginInstallModal
      v-if="pending"
      :inspection="pending.inspection"
      :busy="installing"
      :error="installError"
      @confirm="confirmInstall"
      @close="pending = null; installError = ''"
    />

    <div class="cross" aria-hidden="true">+ + + + + + + + + + + +</div>
  </div>
</template>
