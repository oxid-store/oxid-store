<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { apiRequest, getDeviceToken, setDeviceToken, setToken, type LoginResponse } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import AuthCard from '../components/AuthCard.vue'

const router = useRouter()
const email = ref('')
const password = ref('')
const code = ref('')
const remember = ref(true)
const challenge = ref<{ id: string; emailSent: boolean; inLog: boolean } | null>(null)
const { error, showError, clear } = useFeedback()
const loading = ref(false)

async function run(action: () => Promise<void>) {
  clear()
  loading.value = true
  try {
    await action()
  } catch (err) {
    showError(err instanceof Error ? err : t('login.invalid'))
  } finally {
    loading.value = false
  }
}

function enter(token: string) {
  setToken(token)
  router.push('/')
}

function submitPassword() {
  return run(async () => {
    const res = await apiRequest<LoginResponse>('/api/v1/admin/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email: email.value, password: password.value, device_token: getDeviceToken(email.value) }),
    })
    if ('verification_required' in res) {
      code.value = ''
      challenge.value = { id: res.challenge_id, emailSent: res.email_sent, inLog: res.code_in_log }
    } else {
      enter(res.token)
    }
  })
}

function submitCode() {
  return run(async () => {
    const res = await apiRequest<{ token: string; device_token?: string }>('/api/v1/admin/auth/verify', {
      method: 'POST',
      body: JSON.stringify({ challenge_id: challenge.value?.id, code: code.value, remember_device: remember.value }),
    })
    if (res.device_token) setDeviceToken(email.value, res.device_token)
    enter(res.token)
  })
}

function back() {
  clear()
  challenge.value = null
}
</script>

<template>
  <AuthCard :subtitle="t('login.subtitle')">
    <form v-if="!challenge" class="ob-page" style="gap: 18px" @submit.prevent="submitPassword">
      <div class="field-wrap">
        <label class="label" for="login-email">{{ t('login.email') }}</label>
        <input
          id="login-email"
          v-model="email"
          type="email"
          required
          placeholder="admin@oxidstore.local"
          autocomplete="username"
          class="field"
          :class="{ 'field--error': Boolean(error) }"
          :aria-invalid="Boolean(error)"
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
          autocomplete="current-password"
          class="field"
          :class="{ 'field--error': Boolean(error) }"
          :aria-invalid="Boolean(error)"
        />
      </div>

      <FeedbackBar :error="error" />

      <button type="submit" :disabled="loading" class="btn btn--primary" style="width: 100%; margin-top: 6px">
        {{ loading ? t('login.submitting') : t('login.submit') }}
      </button>
      <router-link class="muted" style="font-size: 14px" to="/forgot-password">{{ t('login.forgot') }}</router-link>
    </form>

    <form v-else class="ob-page" style="gap: 18px" @submit.prevent="submitCode">
      <p class="muted" style="margin: 0; font-size: 14px">
        {{ challenge.emailSent ? t('login.codeSent', { email }) : t('login.codeNotSent') }}
        <template v-if="challenge.inLog">{{ t('login.codeInLog') }}</template>
        <template v-else-if="!challenge.emailSent">{{ t('login.codeUseCommand') }}</template>
      </p>

      <div class="field-wrap">
        <label class="label" for="login-code">{{ t('login.code') }}</label>
        <input
          id="login-code"
          v-model="code"
          inputmode="numeric"
          autocomplete="one-time-code"
          maxlength="6"
          required
          autofocus
          class="field mono"
          :class="{ 'field--error': Boolean(error) }"
          :aria-invalid="Boolean(error)"
        />
      </div>

      <label class="ob-row" style="gap: 8px; font-size: 14px">
        <input v-model="remember" type="checkbox" />
        {{ t('login.remember') }}
      </label>

      <FeedbackBar :error="error" />

      <button type="submit" :disabled="loading" class="btn btn--primary" style="width: 100%">
        {{ loading ? t('login.submitting') : t('login.verify') }}
      </button>
      <button type="button" class="btn btn--sm" @click="back">{{ t('login.back') }}</button>
    </form>
  </AuthCard>
</template>
