<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import {
  apiRequest,
  type PublicUser,
  type StoreSettings,
  type UpdateCheckResult,
} from '../lib/api'
import { ACCENT_PRESETS, applyPrimaryAccent, currentPrimaryHex, type AccentPreset } from '../lib/theme'
import { AVAILABLE_LOCALES, currentLocale, setLocale, t } from '../lib/i18n'

const CURRENCY_OPTIONS = [
  { code: 'BRL', label: 'BRL · Real (R$)' },
  { code: 'USD', label: 'USD · Dólar ($)' },
  { code: 'EUR', label: 'EUR · Euro (€)' },
  { code: 'GBP', label: 'GBP · Libra (£)' },
  { code: 'JPY', label: 'JPY · Iene (¥)' },
  { code: 'ARS', label: 'ARS · Peso AR' },
  { code: 'MXN', label: 'MXN · Peso MX' },
]

const STORE_LOCALES = [
  { code: 'pt-BR', label: 'Português (Brasil)' },
  { code: 'en-US', label: 'English (US)' },
  { code: 'es-ES', label: 'Español' },
]

const me = ref<PublicUser | null>(null)
const activeHex = ref(currentPrimaryHex())

const storeForm = reactive({
  store_name: 'OxidStore',
  store_description: '',
  support_email: '',
  default_locale: 'pt-BR',
  default_currency: 'BRL',
  accepted_currencies: ['BRL'] as string[],
  country_code: 'BR',
  timezone: 'America/Sao_Paulo',
  weight_unit: 'g',
  dimension_unit: 'cm',
})
const savingStore = ref(false)
const storeFeedback = ref('')
const storeError = ref('')

const updateInfo = ref<UpdateCheckResult | null>(null)
const checkingUpdate = ref(false)
const triggeringUpdate = ref(false)
const updateMessage = ref('')
const updateError = ref('')

function pickAccent(preset: AccentPreset) {
  applyPrimaryAccent(preset.hex, preset.onHex)
  activeHex.value = preset.hex
}

function toggleAcceptedCurrency(code: string) {
  if (code === storeForm.default_currency) return
  const idx = storeForm.accepted_currencies.indexOf(code)
  if (idx >= 0) {
    storeForm.accepted_currencies.splice(idx, 1)
  } else {
    storeForm.accepted_currencies.push(code)
  }
}

function onDefaultCurrencyChange() {
  if (!storeForm.accepted_currencies.includes(storeForm.default_currency)) {
    storeForm.accepted_currencies.unshift(storeForm.default_currency)
  }
}

async function loadStoreSettings() {
  try {
    const s = await apiRequest<StoreSettings>('/api/v1/admin/settings')
    storeForm.store_name = s.store_name
    storeForm.store_description = s.store_description || ''
    storeForm.support_email = s.support_email || ''
    storeForm.default_locale = s.default_locale
    storeForm.default_currency = s.default_currency
    storeForm.accepted_currencies = [...s.accepted_currencies]
    storeForm.country_code = s.country_code
    storeForm.timezone = s.timezone
    storeForm.weight_unit = s.weight_unit
    storeForm.dimension_unit = s.dimension_unit
  } catch (err) {
    storeError.value = err instanceof Error ? err.message : 'Erro ao carregar dados da loja'
  }
}

async function saveStoreSettings() {
  savingStore.value = true
  storeFeedback.value = ''
  storeError.value = ''
  try {
    const saved = await apiRequest<StoreSettings>('/api/v1/admin/settings', {
      method: 'PUT',
      body: JSON.stringify({
        store_name: storeForm.store_name,
        store_description: storeForm.store_description,
        support_email: storeForm.support_email,
        default_locale: storeForm.default_locale,
        default_currency: storeForm.default_currency,
        accepted_currencies: storeForm.accepted_currencies,
        country_code: storeForm.country_code,
        timezone: storeForm.timezone,
        weight_unit: storeForm.weight_unit,
        dimension_unit: storeForm.dimension_unit,
      }),
    })
    storeForm.accepted_currencies = [...saved.accepted_currencies]
    storeFeedback.value = 'Dados da loja salvos com sucesso.'
  } catch (err) {
    storeError.value = err instanceof Error ? err.message : 'Erro ao salvar dados da loja'
  } finally {
    savingStore.value = false
  }
}

async function checkUpdate() {
  checkingUpdate.value = true
  updateError.value = ''
  try {
    updateInfo.value = await apiRequest<UpdateCheckResult>('/api/v1/admin/system/update-check')
  } catch (err) {
    updateError.value = err instanceof Error ? err.message : 'Erro ao verificar atualizações'
  } finally {
    checkingUpdate.value = false
  }
}

async function triggerUpdate() {
  if (!confirm('Iniciar atualização do OxidStore agora? O servidor reiniciará brevemente.')) return
  triggeringUpdate.value = true
  updateError.value = ''
  updateMessage.value = ''
  try {
    const res = await apiRequest<{ triggered: boolean; message: string }>(
      '/api/v1/admin/system/update-trigger',
      { method: 'POST' },
    )
    updateMessage.value = res.message
    const poll = setInterval(async () => {
      try {
        const health = await fetch('/_health')
        if (health.ok) {
          clearInterval(poll)
          window.location.reload()
        }
      } catch {
        // servidor reiniciando
      }
    }, 3000)
  } catch (err) {
    updateError.value = err instanceof Error ? err.message : 'Falha ao disparar atualização'
    triggeringUpdate.value = false
  }
}

onMounted(async () => {
  try {
    me.value = await apiRequest<PublicUser>('/api/v1/admin/auth/me')
  } catch {
    // tratado pelo apiRequest
  }
  await Promise.all([loadStoreSettings(), checkUpdate()])
})
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('settings.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('settings.title') }}</h1>
      </div>
      <span class="label" lang="ja">設定 · SETTEI</span>
    </header>

    <div class="bento">
      <!-- 01 · Dados Gerais da Loja (Moedas, Idioma, Região & Unidades) -->
      <section class="card col-12" style="display: grid; gap: 18px">
        <div class="card__head" style="margin-bottom: 0">
          <span>DADOS DA LOJA · MOEDAS, IDIOMA &amp; REGIÃO</span>
          <span>01</span>
        </div>

        <div v-if="storeError" class="toast">
          <span class="toast__key">{{ t('common.error') }}</span>
          <span>{{ storeError }}</span>
        </div>
        <div v-if="storeFeedback" class="toast">
          <span class="toast__key">OK</span>
          <span>{{ storeFeedback }}</span>
        </div>

        <form style="display: grid; gap: 18px" @submit.prevent="saveStoreSettings">
          <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 16px">
            <div class="field-wrap">
              <label class="label">Nome da Loja</label>
              <input v-model="storeForm.store_name" class="field" required />
            </div>
            <div class="field-wrap">
              <label class="label">E-mail de Suporte / Contato</label>
              <input v-model="storeForm.support_email" type="email" class="field" placeholder="contato@sualoja.com" />
            </div>
            <div class="field-wrap">
              <label class="label">Idioma Principal da Loja</label>
              <select v-model="storeForm.default_locale" class="field">
                <option v-for="loc in STORE_LOCALES" :key="loc.code" :value="loc.code">
                  {{ loc.code }} · {{ loc.label }}
                </option>
              </select>
            </div>
          </div>

          <div class="field-wrap">
            <label class="label">Descrição Curta da Loja (SEO / Vitrine)</label>
            <input
              v-model="storeForm.store_description"
              class="field"
              placeholder="Ex.: Loja oficial com envio para todo o Brasil."
            />
          </div>

          <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 16px">
            <div class="field-wrap">
              <label class="label">Moeda Principal</label>
              <select v-model="storeForm.default_currency" class="field" @change="onDefaultCurrencyChange">
                <option v-for="cur in CURRENCY_OPTIONS" :key="cur.code" :value="cur.code">
                  {{ cur.label }}
                </option>
              </select>
            </div>

            <div class="field-wrap">
              <label class="label">País (ISO-2)</label>
              <input v-model="storeForm.country_code" class="field mono" maxlength="2" placeholder="BR" />
            </div>

            <div class="field-wrap">
              <label class="label">Fuso Horário (IANA)</label>
              <input v-model="storeForm.timezone" class="field mono" placeholder="America/Sao_Paulo" />
            </div>

            <div class="field-wrap">
              <label class="label">Unidade de Peso</label>
              <select v-model="storeForm.weight_unit" class="field">
                <option value="g">Gramas (g)</option>
                <option value="kg">Quilogramas (kg)</option>
                <option value="lb">Libras (lb)</option>
                <option value="oz">Onças (oz)</option>
              </select>
            </div>

            <div class="field-wrap">
              <label class="label">Unidade de Medida</label>
              <select v-model="storeForm.dimension_unit" class="field">
                <option value="cm">Centímetros (cm)</option>
                <option value="mm">Milímetros (mm)</option>
                <option value="in">Polegadas (in)</option>
              </select>
            </div>
          </div>

          <div class="field-wrap">
            <label class="label">Moedas Aceitas na Loja (a moeda principal fica sempre ativa)</label>
            <div class="ob-row" style="flex-wrap: wrap">
              <button
                v-for="cur in CURRENCY_OPTIONS"
                :key="cur.code"
                type="button"
                class="btn btn--sm"
                :class="{
                  'btn--primary': storeForm.accepted_currencies.includes(cur.code),
                }"
                :disabled="cur.code === storeForm.default_currency"
                @click="toggleAcceptedCurrency(cur.code)"
              >
                {{ cur.code }}
                <span v-if="cur.code === storeForm.default_currency" style="opacity: 0.75">· padrão</span>
              </button>
            </div>
          </div>

          <div class="ob-row" style="justify-content: space-between; padding-top: 6px; border-top: 1px solid var(--color-hairline)">
            <span class="mono muted" style="font-size: 12px">
              Exposto publicamente em GET /api/v1/storefront/settings
            </span>
            <button type="submit" class="btn btn--primary" :disabled="savingStore">
              {{ savingStore ? 'Salvando...' : 'Salvar dados da loja' }}
            </button>
          </div>
        </form>
      </section>

      <section class="card col-6">
        <div class="card__head"><span>{{ t('settings.sessionCard') }}</span><span>02</span></div>
        <ul v-if="me" class="list">
          <li><span class="muted">{{ t('settings.name') }}</span><span>{{ me.name }}</span></li>
          <li><span class="muted">{{ t('settings.email') }}</span><span class="mono">{{ me.email }}</span></li>
          <li><span class="muted">{{ t('settings.role') }}</span><span class="tag tag--primary">{{ me.role }}</span></li>
        </ul>
      </section>

      <section class="card col-6">
        <div class="card__head"><span>{{ t('settings.languageCard') }}</span><span>03</span></div>
        <p class="muted" style="margin: 0 0 18px; font-size: 14px">
          {{ t('settings.languageDesc') }}
        </p>
        <div class="ob-row">
          <button
            v-for="loc in AVAILABLE_LOCALES"
            :key="loc.code"
            type="button"
            class="btn btn--sm"
            :class="{ 'btn--primary': currentLocale === loc.code }"
            @click="setLocale(loc.code)"
          >
            {{ loc.short }} · {{ loc.label }}
          </button>
        </div>
      </section>

      <section class="card col-6">
        <div class="card__head"><span>{{ t('settings.accentCard') }}</span><span>04</span></div>
        <p class="muted" style="margin: 0 0 18px; font-size: 14px">
          {{ t('settings.accentDesc') }}
        </p>
        <div class="ob-row">
          <button
            v-for="preset in ACCENT_PRESETS"
            :key="preset.hex"
            type="button"
            class="ob-swatch"
            :style="{
              background: preset.hex,
              outline: activeHex === preset.hex ? '2px solid var(--color-white)' : 'none',
              outlineOffset: '3px',
            }"
            :aria-label="preset.name"
            :title="preset.name"
            @click="pickAccent(preset)"
          ></button>
          <span class="mono muted" style="margin-left: 8px">{{ activeHex }}</span>
        </div>
      </section>

      <section class="card col-6">
        <div class="card__head"><span>{{ t('settings.archCard') }}</span><span>05</span></div>
        <ul class="list">
          <li><span class="muted">Core Engine</span><span class="mono">Rust · Loco.rs 1.4 · SeaORM 2.0</span></li>
          <li><span class="muted">Admin &amp; Store</span><span class="mono">Vue 3 · TypeScript · rust-embed</span></li>
          <li><span class="muted">Plugin Sandbox</span><span class="mono">Extism · WebAssembly</span></li>
        </ul>
      </section>

      <!-- Atualizações via GitHub Releases + Sidecar Watchtower (opcional) -->
      <section class="card col-12" style="display: grid; gap: 16px">
        <div class="card__head" style="margin-bottom: 0">
          <span>ATUALIZAÇÕES · GITHUB RELEASES</span>
          <span>06</span>
        </div>

        <div v-if="updateError" class="toast">
          <span class="toast__key">{{ t('common.error') }}</span>
          <span>{{ updateError }}</span>
        </div>
        <div v-if="updateMessage" class="toast">
          <span class="toast__key">UPDATE</span>
          <span>{{ updateMessage }}</span>
        </div>

        <div v-if="updateInfo" class="ob-row" style="justify-content: space-between">
          <div class="ob-row">
            <span class="tag">ATUAL: v{{ updateInfo.current_version }}</span>
            <span
              v-if="updateInfo.latest_version"
              class="tag"
              :class="{ 'tag--primary': updateInfo.update_available }"
            >
              ÚLTIMA: v{{ updateInfo.latest_version }}
            </span>
            <span
              class="status"
              :class="{ 'status--on': updateInfo.update_available }"
            >
              {{ updateInfo.update_available ? 'NOVA VERSÃO DISPONÍVEL' : 'ATUALIZADO' }}
            </span>
          </div>

          <div class="ob-row">
            <a
              v-if="updateInfo.release_url"
              :href="updateInfo.release_url"
              target="_blank"
              rel="noopener noreferrer"
              class="btn btn--sm"
            >
              Release Notes ↗
            </a>
            <button type="button" class="btn btn--sm" :disabled="checkingUpdate" @click="checkUpdate">
              {{ checkingUpdate ? 'Verificando...' : 'Verificar agora' }}
            </button>
            <button
              v-if="updateInfo.can_auto_update"
              type="button"
              class="btn btn--primary btn--sm"
              :disabled="triggeringUpdate"
              @click="triggerUpdate"
            >
              {{ triggeringUpdate ? 'Atualizando...' : 'Atualizar agora' }}
            </button>
          </div>
        </div>

        <p v-if="updateInfo?.message" class="muted" style="margin: 0; font-size: 13px">
          {{ updateInfo.message }}
        </p>

        <div
          v-if="updateInfo && !updateInfo.can_auto_update"
          class="mono muted"
          style="font-size: 12px; padding: 12px 14px; background: var(--color-surface2); border: 1px solid var(--color-hairline); border-radius: var(--radius-control)"
        >
          Update manual: docker compose pull &amp;&amp; docker compose up -d · Para habilitar o botão de 1 clique, suba com: docker compose --profile auto-update up -d e defina UPDATE_WEBHOOK_URL=http://updater:8080/v1/update no .env
        </div>
      </section>
    </div>
  </div>
</template>
