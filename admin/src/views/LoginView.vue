<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { apiRequest, setToken, type AuthResponse } from '../lib/api'
import { AVAILABLE_LOCALES, currentLocale, setLocale, t } from '../lib/i18n'

const router = useRouter()
const email = ref('')
const password = ref('')
const error = ref('')
const loading = ref(false)

async function submit() {
  error.value = ''
  loading.value = true
  try {
    const res = await apiRequest<AuthResponse>('/api/v1/admin/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email: email.value, password: password.value }),
    })
    setToken(res.token)
    router.push('/')
  } catch (err) {
    error.value = err instanceof Error ? err.message : t('login.invalid')
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="ob-auth-wrap">
    <section class="card ob-auth-card enter">
      <div class="card__head">
        <span>{{ t('login.badge') }}</span>
        <div class="ob-row" style="gap: 6px">
          <button
            v-for="loc in AVAILABLE_LOCALES"
            :key="loc.code"
            type="button"
            class="tag"
            :class="{ 'tag--primary': currentLocale === loc.code }"
            style="cursor: pointer; background: transparent"
            @click="setLocale(loc.code)"
          >
            {{ loc.short }}
          </button>
        </div>
      </div>

      <div class="ob-row" style="justify-content: space-between; margin-bottom: 28px">
        <div>
          <h1 class="display display--sm">OxidStore</h1>
          <p class="muted" style="margin: 8px 0 0; font-size: 14px">
            {{ t('login.subtitle') }}
          </p>
        </div>
        <div class="hanko hanko--slam" lang="ja" aria-hidden="true">
          <span>間</span><span>禅</span><span>運</span><span>用</span>
        </div>
      </div>

      <form class="ob-page" style="gap: 18px" @submit.prevent="submit">
        <div class="field-wrap">
          <label class="label" for="login-email">{{ t('login.email') }}</label>
          <input
            id="login-email"
            v-model="email"
            type="email"
            required
            placeholder="admin@oxidstore.local"
            class="field"
            :class="{ 'field--error': Boolean(error) }"
          />
        </div>

        <div class="field-wrap">
          <label class="label" for="login-pass">{{ t('login.password') }}</label>
          <input
            id="login-pass"
            v-model="password"
            type="password"
            required
            placeholder="••••••••"
            class="field"
            :class="{ 'field--error': Boolean(error) }"
          />
        </div>

        <div v-if="error" class="toast">
          <span class="toast__key">{{ t('common.error') }}</span>
          <span>{{ error }}</span>
        </div>

        <button type="submit" :disabled="loading" class="btn btn--primary" style="width: 100%; margin-top: 6px">
          {{ loading ? t('login.submitting') : t('login.submit') }}
        </button>
      </form>

      <div class="cross" style="margin-top: 28px">+ + + + + +</div>
    </section>
  </div>
</template>
