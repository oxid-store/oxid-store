<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, type LegalPage, type StoreSettings, type TrackingScript } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'

interface ScriptRow {
  category: TrackingScript['category']
  src: string
  attributes: string
}

const showNotice = ref(true)
const scripts = ref<ScriptRow[]>([])
const pages = ref<LegalPage[]>([])
const saving = ref(false)
const savingPage = ref('')
const loaded = ref(false)
const cookies = useFeedback()
const legal = useFeedback()

function toRow(s: TrackingScript): ScriptRow {
  return {
    category: s.category,
    src: s.src,
    attributes: Object.entries(s.attributes)
      .map(([name, value]) => `${name}=${value}`)
      .join('\n'),
  }
}

function toScript(row: ScriptRow): TrackingScript {
  const lines = row.attributes.split('\n').map((l) => l.trim()).filter(Boolean)
  return {
    category: row.category,
    src: row.src.trim(),
    attributes: Object.fromEntries(
      lines.map((line) => {
        const at = line.indexOf('=')
        return at < 0 ? [line, ''] : [line.slice(0, at).trim(), line.slice(at + 1).trim()]
      }),
    ),
  }
}

function fill(s: StoreSettings) {
  showNotice.value = s.show_cookie_notice
  scripts.value = s.tracking_scripts.map(toRow)
}

async function load() {
  try {
    const [settings, list] = await Promise.all([
      apiRequest<StoreSettings>('/api/v1/admin/settings'),
      apiRequest<LegalPage[]>('/api/v1/admin/pages'),
    ])
    fill(settings)
    pages.value = list
    loaded.value = true
  } catch (err) {
    cookies.showError(err)
  }
}

async function saveCookies() {
  cookies.clear()
  saving.value = true
  try {
    fill(
      await apiRequest<StoreSettings>('/api/v1/admin/settings', {
        method: 'PUT',
        body: JSON.stringify({
          show_cookie_notice: showNotice.value,
          tracking_scripts: scripts.value.map(toScript),
        }),
      }),
    )
    cookies.showSuccess(t('priv.saved'))
  } catch (err) {
    cookies.showError(err)
  } finally {
    saving.value = false
  }
}

async function savePage(page: LegalPage) {
  legal.clear()
  savingPage.value = page.slug
  try {
    const saved = await apiRequest<LegalPage>(`/api/v1/admin/pages/${page.slug}`, {
      method: 'PUT',
      body: JSON.stringify({ title: page.title, content: page.content }),
    })
    Object.assign(page, saved)
    legal.showSuccess(t(saved.updated_at ? 'priv.published' : 'priv.unpublished'))
  } catch (err) {
    legal.showError(err)
  } finally {
    savingPage.value = ''
  }
}

onMounted(load)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <span class="label">{{ t('nav.group.system') }}</span>
        <h1 class="display display--md">{{ t('nav.privacy') }}</h1>
      </div>
    </header>

    <section class="card">
      <div class="card__head"><span>{{ t('priv.cookiesCard') }}</span></div>
      <FeedbackBar :error="cookies.error.value" :feedback="cookies.feedback.value" />
      <form v-if="loaded" class="ob-page" style="gap: 16px" @submit.prevent="saveCookies">
        <label class="ob-row" style="gap: 8px; font-size: 14px">
          <input v-model="showNotice" type="checkbox" />
          {{ t('priv.showNotice') }}
        </label>
        <p class="muted" style="margin: 0; font-size: 13px">{{ t('priv.scriptsHint') }}</p>

        <div v-for="(row, index) in scripts" :key="index" class="ob-grid-4" style="align-items: start">
          <div class="field-wrap">
            <label class="label" :for="`script-cat-${index}`">{{ t('priv.category') }}</label>
            <select :id="`script-cat-${index}`" v-model="row.category" class="field">
              <option value="analytics">{{ t('priv.analytics') }}</option>
              <option value="marketing">{{ t('priv.marketing') }}</option>
            </select>
          </div>
          <div class="field-wrap">
            <label class="label" :for="`script-src-${index}`">{{ t('priv.src') }}</label>
            <input :id="`script-src-${index}`" v-model="row.src" type="url" required pattern="https://.*" class="field mono" placeholder="https://" />
          </div>
          <div class="field-wrap">
            <label class="label" :for="`script-attr-${index}`">{{ t('priv.attributes') }}</label>
            <textarea :id="`script-attr-${index}`" v-model="row.attributes" rows="2" class="field mono" placeholder="data-domain=yourstore.com"></textarea>
          </div>
          <div>
            <button type="button" class="btn btn--sm" @click="scripts.splice(index, 1)">{{ t('priv.remove') }}</button>
          </div>
        </div>

        <div class="ob-row" style="justify-content: space-between; flex-wrap: wrap">
          <button type="button" class="btn btn--sm" :disabled="scripts.length >= 10" @click="scripts.push({ category: 'analytics', src: '', attributes: '' })">
            {{ t('priv.addScript') }}
          </button>
          <button type="submit" class="btn btn--primary" :disabled="saving">
            {{ saving ? t('ax.saving') : t('common.save') }}
          </button>
        </div>
      </form>
    </section>

    <section class="card">
      <div class="card__head"><span>{{ t('priv.pagesCard') }}</span></div>
      <p class="muted" style="margin: 0 0 16px; font-size: 13px">{{ t('priv.pagesHint') }}</p>
      <FeedbackBar :error="legal.error.value" :feedback="legal.feedback.value" />
      <form v-for="page in pages" :key="page.slug" class="ob-page" style="gap: 12px; margin-bottom: 28px" @submit.prevent="savePage(page)">
        <h2 style="margin: 0; font-size: 18px">
          {{ t(`priv.page.${page.slug}`) }}
          <span class="mono muted" style="font-size: 12px">
            /{{ page.slug }} · {{ page.updated_at ? formatDateTime(page.updated_at) : t('priv.notPublished') }}
          </span>
        </h2>
        <div class="field-wrap">
          <label class="label" :for="`page-title-${page.slug}`">{{ t('priv.pageTitle') }}</label>
          <input :id="`page-title-${page.slug}`" v-model="page.title" maxlength="150" class="field" />
        </div>
        <div class="field-wrap">
          <label class="label" :for="`page-content-${page.slug}`">{{ t('priv.pageContent') }}</label>
          <textarea :id="`page-content-${page.slug}`" v-model="page.content" rows="12" maxlength="100000" class="field" style="height: auto; min-height: 260px; padding-top: 12px"></textarea>
        </div>
        <div>
          <button type="submit" class="btn btn--primary" :disabled="savingPage === page.slug">
            {{ savingPage === page.slug ? t('ax.saving') : t('common.save') }}
          </button>
        </div>
      </form>
    </section>
  </div>
</template>
