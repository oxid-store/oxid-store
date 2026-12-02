<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, type PublicUser, type UpdateCheckResult } from '../lib/api'
import { ACCENT_PRESETS, applyPrimaryAccent, currentPrimaryHex, type AccentPreset } from '../lib/theme'
import { AVAILABLE_LOCALES, currentLocale, setLocale, t } from '../lib/i18n'

const me = ref<PublicUser | null>(null)
const activeHex = ref(currentPrimaryHex())

const updateInfo = ref<UpdateCheckResult | null>(null)
const checkingUpdate = ref(false)
const triggeringUpdate = ref(false)
const updateMessage = ref('')
const updateError = ref('')

function pickAccent(preset: AccentPreset) {
  applyPrimaryAccent(preset.hex, preset.onHex)
  activeHex.value = preset.hex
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
    // Aguarda o novo container responder em /_health e recarrega o Admin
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
  await checkUpdate()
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
      <section class="card col-6">
        <div class="card__head"><span>{{ t('settings.sessionCard') }}</span><span>01</span></div>
        <ul v-if="me" class="list">
          <li><span class="muted">{{ t('settings.name') }}</span><span>{{ me.name }}</span></li>
          <li><span class="muted">{{ t('settings.email') }}</span><span class="mono">{{ me.email }}</span></li>
          <li><span class="muted">{{ t('settings.role') }}</span><span class="tag tag--primary">{{ me.role }}</span></li>
        </ul>
      </section>

      <section class="card col-6">
        <div class="card__head"><span>{{ t('settings.languageCard') }}</span><span>02</span></div>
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
        <div class="card__head"><span>{{ t('settings.accentCard') }}</span><span>03</span></div>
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
        <div class="card__head"><span>{{ t('settings.archCard') }}</span><span>04</span></div>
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
          <span>05</span>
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
