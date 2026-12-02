<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, type StorefrontThemeStatus } from '../lib/api'

const status = ref<StorefrontThemeStatus | null>(null)
const loading = ref(false)
const uploading = ref(false)
const resetting = ref(false)
const selectedFile = ref<File | null>(null)
const feedback = ref('')
const error = ref('')

const apiBaseUrl = `${window.location.origin}/api/v1/storefront`

function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B'
  const units = ['B', 'KB', 'MB', 'GB']
  const i = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1)
  return `${(bytes / Math.pow(1024, i)).toFixed(i === 0 ? 0 : 1)} ${units[i]}`
}

function formatDate(iso: string | null): string {
  if (!iso) return '—'
  return new Date(iso).toLocaleString()
}

function onFileChange(event: Event) {
  const input = event.target as HTMLInputElement
  selectedFile.value = input.files?.[0] || null
}

async function loadStatus() {
  loading.value = true
  error.value = ''
  try {
    status.value = await apiRequest<StorefrontThemeStatus>('/api/v1/admin/storefront/theme')
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Failed to load storefront status'
  } finally {
    loading.value = false
  }
}

async function uploadTheme() {
  if (!selectedFile.value) return
  uploading.value = true
  error.value = ''
  feedback.value = ''
  try {
    const form = new FormData()
    form.append('file', selectedFile.value)
    status.value = await apiRequest<StorefrontThemeStatus>('/api/v1/admin/storefront/theme/upload', {
      method: 'POST',
      body: form,
    })
    selectedFile.value = null
    feedback.value = 'Custom storefront deployed! Changes are live at / immediately.'
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Upload failed'
  } finally {
    uploading.value = false
  }
}

async function resetToDefault() {
  if (!confirm('Remove custom storefront files and revert to the built-in OxidStore storefront?')) {
    return
  }
  resetting.value = true
  error.value = ''
  feedback.value = ''
  try {
    status.value = await apiRequest<StorefrontThemeStatus>('/api/v1/admin/storefront/theme', {
      method: 'DELETE',
    })
    feedback.value = 'Reverted to the built-in default storefront.'
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Failed to reset storefront'
  } finally {
    resetting.value = false
  }
}

onMounted(loadStatus)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">08 / STOREFRONT &amp; HEADLESS</div>
        <h1 class="display display--md">Storefront</h1>
      </div>
      <div class="ob-row">
        <a href="/" target="_blank" rel="noopener noreferrer" class="btn btn--sm">
          Open Storefront ↗
        </a>
        <span class="label" lang="ja">店頭 · TENTŌ</span>
      </div>
    </header>

    <div v-if="error" class="toast">
      <span class="toast__key">ERR</span>
      <span>{{ error }}</span>
    </div>
    <div v-if="feedback" class="toast">
      <span class="toast__key">OK</span>
      <span>{{ feedback }}</span>
    </div>

    <div class="bento">
      <!-- 01 · Active Storefront Status -->
      <section class="card col-5" style="display: grid; gap: 18px; align-content: start">
        <div class="card__head" style="margin-bottom: 0">
          <span>ACTIVE STOREFRONT</span>
          <span>01</span>
        </div>

        <div v-if="loading" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>

        <template v-else-if="status">
          <div class="ob-row" style="justify-content: space-between">
            <span
              class="tag"
              :class="{ 'tag--primary': status.mode === 'custom' }"
            >
              {{ status.mode === 'custom' ? 'CUSTOM THEME (.ZIP)' : 'BUILT-IN DEFAULT' }}
            </span>
            <span class="status status--on">LIVE AT /</span>
          </div>

          <ul class="list">
            <li>
              <span class="muted">Mode</span>
              <span class="mono">{{ status.mode }}</span>
            </li>
            <li>
              <span class="muted">Volume Path</span>
              <span class="mono" style="font-size: 12px">{{ status.path }}</span>
            </li>
            <li v-if="status.mode === 'custom'">
              <span class="muted">Files</span>
              <span class="mono">{{ status.files_count }} ({{ formatBytes(status.total_bytes) }})</span>
            </li>
            <li v-if="status.updated_at">
              <span class="muted">Deployed At</span>
              <span class="mono" style="font-size: 12px">{{ formatDate(status.updated_at) }}</span>
            </li>
          </ul>

          <div class="ob-row" style="justify-content: space-between; padding-top: 6px">
            <a href="/" target="_blank" rel="noopener noreferrer" class="btn btn--sm">
              Preview / ↗
            </a>
            <button
              v-if="status.mode === 'custom'"
              type="button"
              class="btn btn--ghost btn--sm"
              :disabled="resetting"
              @click="resetToDefault"
            >
              {{ resetting ? 'Resetting...' : 'Reset to Default' }}
            </button>
          </div>
        </template>
      </section>

      <!-- 02 · Upload Custom Static Storefront (.zip) -->
      <section class="card col-7" style="display: grid; gap: 18px; align-content: start">
        <div class="card__head" style="margin-bottom: 0">
          <span>DEPLOY STATIC STOREFRONT (.ZIP)</span>
          <span>02</span>
        </div>

        <p class="muted" style="margin: 0; font-size: 14px; line-height: 1.65">
          Built a custom storefront with <strong>Vue, React, Vite, Astro, or Svelte</strong>?
          Run <code class="mono">npm run build</code>, zip your <code class="mono">dist/</code> folder (max 50 MB, must include <code class="mono">index.html</code>), and upload it here.
          OxidStore serves it live at <code class="mono">/</code> immediately — zero restart, and core updates never overwrite it.
        </p>

        <form style="display: grid; gap: 16px" @submit.prevent="uploadTheme">
          <div class="field-wrap">
            <label class="label">Storefront Build Archive (.zip)</label>
            <input
              type="file"
              accept=".zip,application/zip"
              class="field"
              style="padding-top: 9px"
              required
              @change="onFileChange"
            />
          </div>

          <div class="ob-row" style="justify-content: space-between">
            <span class="mono muted" style="font-size: 12px">
              {{ selectedFile ? `${selectedFile.name} (${formatBytes(selectedFile.size)})` : 'Accepts root index.html or dist/index.html inside ZIP' }}
            </span>
            <button
              type="submit"
              class="btn btn--primary"
              :disabled="!selectedFile || uploading"
            >
              {{ uploading ? 'Deploying...' : 'Upload & Go Live' }}
            </button>
          </div>
        </form>
      </section>

      <!-- 03 · External Headless Mode (Next.js / Nuxt / Vercel / Cloudflare) -->
      <section class="card col-12" style="display: grid; gap: 16px">
        <div class="card__head" style="margin-bottom: 0">
          <span>EXTERNAL HEADLESS MODE (NEXT.JS · NUXT · MOBILE)</span>
          <span>03</span>
        </div>

        <p class="muted" style="margin: 0; font-size: 14px; line-height: 1.65">
          Prefer SSR or hosting your frontend externally on <strong>Vercel, Cloudflare Pages, or Netlify</strong>?
          Point your frontend directly to the public Headless API below — your database, checkout, plugins, and Admin stay untouched.
        </p>

        <ul class="list">
          <li>
            <span class="muted">Public API Base URL</span>
            <span class="mono">{{ apiBaseUrl }}</span>
          </li>
          <li>
            <span class="muted">Store Settings (Name, Currency, Locale)</span>
            <span class="mono">GET /api/v1/storefront/settings</span>
          </li>
          <li>
            <span class="muted">Catalog &amp; Collections</span>
            <span class="mono">GET /api/v1/storefront/products · /collections</span>
          </li>
          <li>
            <span class="muted">Cart &amp; ACID Checkout</span>
            <span class="mono">POST /api/v1/storefront/carts · /checkout</span>
          </li>
        </ul>

        <div class="ob-row" style="justify-content: flex-end">
          <a
            href="https://oxid-store.github.io/oxid-store/STOREFRONT_GUIDE.html"
            target="_blank"
            rel="noopener noreferrer"
            class="btn btn--sm"
          >
            Read Headless Storefront Guide ↗
          </a>
        </div>
      </section>
    </div>
  </div>
</template>
