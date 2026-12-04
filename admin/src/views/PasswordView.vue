<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { apiRequest, clearToken } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import AuthCard from '../components/AuthCard.vue'

const route = useRoute()
const token = computed(() => (typeof route.query.token === 'string' ? route.query.token : ''))
const resetting = computed(() => route.name === 'reset-password')
const email = ref('')
const password = ref('')
const done = ref(false)
const loading = ref(false)
const { error, showError, clear } = useFeedback()

async function submit() {
  clear()
  loading.value = true
  try {
    if (resetting.value) {
      await apiRequest('/api/v1/storefront/auth/password/reset', {
        method: 'POST',
        body: JSON.stringify({ token: token.value, password: password.value }),
      })
      // The new password ends every session, including one open in this browser.
      clearToken()
    } else {
      await apiRequest('/api/v1/storefront/auth/password/forgot', {
        method: 'POST',
        body: JSON.stringify({ email: email.value }),
      })
    }
    done.value = true
  } catch (err) {
    showError(err)
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <AuthCard :subtitle="resetting ? t('pw.resetTitle') : t('pw.forgotTitle')">
    <p v-if="done" role="status" style="margin: 0 0 18px; font-size: 14px">
      {{ resetting ? t('pw.resetDone') : t('pw.forgotDone') }}
    </p>
    <form v-else class="ob-page" style="gap: 18px" @submit.prevent="submit">
      <div v-if="resetting" class="field-wrap">
        <label class="label" for="pw-new">{{ t('pw.newPassword') }}</label>
        <input id="pw-new" v-model="password" type="password" minlength="8" required autocomplete="new-password" class="field" />
      </div>
      <div v-else class="field-wrap">
        <label class="label" for="pw-email">{{ t('login.email') }}</label>
        <input id="pw-email" v-model="email" type="email" required autocomplete="username" class="field" />
      </div>
      <FeedbackBar :error="error" />
      <button type="submit" :disabled="loading" class="btn btn--primary" style="width: 100%">
        {{ resetting ? t('pw.save') : t('pw.send') }}
      </button>
    </form>
    <router-link class="muted" style="font-size: 14px; display: inline-block; margin-top: 14px" to="/login">
      {{ t('login.back') }}
    </router-link>
  </AuthCard>
</template>
