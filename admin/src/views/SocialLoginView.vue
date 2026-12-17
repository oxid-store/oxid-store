<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { apiRequest, type SocialLoginSettings } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'

const settings = ref<SocialLoginSettings | null>(null)
const adminOnly = ref(false)
const saving = ref(false)
const copied = ref(false)
const feedback = useFeedback()

// The client secret is write-only: it is never loaded back, only typed to replace the saved one.
const form = reactive({ enabled: false, client_id: '', client_secret: '' })

function fill(s: SocialLoginSettings) {
  settings.value = s
  form.enabled = s.enabled
  form.client_id = s.client_id ?? ''
  form.client_secret = ''
}

async function save() {
  feedback.clear()
  saving.value = true
  try {
    fill(
      await apiRequest<SocialLoginSettings>('/api/v1/admin/social-login/google', {
        method: 'PUT',
        body: JSON.stringify(form),
      }),
    )
    feedback.showSuccess(t('social.saved'))
  } catch (err) {
    feedback.showError(err)
  } finally {
    saving.value = false
  }
}

async function copyRedirect() {
  try {
    await navigator.clipboard.writeText(settings.value?.redirect_uri ?? '')
    copied.value = true
    setTimeout(() => {
      copied.value = false
    }, 1800)
  } catch {
    // The address is selectable in the field.
  }
}

const status = computed(() => {
  if (settings.value?.ready) return t('social.statusOn')
  return settings.value?.enabled ? t('social.statusIncomplete') : t('social.statusOff')
})

onMounted(async () => {
  try {
    fill(await apiRequest<SocialLoginSettings>('/api/v1/admin/social-login/google'))
  } catch {
    adminOnly.value = true
  }
})
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('social.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('social.title') }}</h1>
      </div>
    </header>

    <div class="bento">
      <section class="card col-12" style="display: grid; gap: 18px">
        <div class="card__head" style="margin-bottom: 0"><span>{{ t('social.googleCard') }}</span></div>
        <p v-if="adminOnly" class="muted" style="margin: 0">{{ t('social.adminOnly') }}</p>
        <template v-else>
          <p class="muted" style="margin: 0; font-size: 14px">{{ t('social.desc') }}</p>
          <p style="margin: 0; font-size: 14px">
            <a :href="t('social.guideUrl')" target="_blank" rel="noopener">{{ t('social.guide') }}</a>
          </p>
          <p class="mono" style="margin: 0; font-size: 13px">{{ status }}</p>
          <FeedbackBar :error="feedback.error.value" :feedback="feedback.feedback.value" />
          <form style="display: grid; gap: 18px" @submit.prevent="save">
            <label class="ob-row" style="gap: 8px"><input v-model="form.enabled" type="checkbox" /> {{ t('social.enable') }}</label>
            <div class="ob-grid-auto" style="align-items: start">
              <div class="field-wrap">
                <label class="label" for="social-client-id">{{ t('social.clientId') }}</label>
                <input id="social-client-id" v-model="form.client_id" class="field" autocomplete="off" spellcheck="false" />
              </div>
              <div class="field-wrap">
                <label class="label" for="social-client-secret">{{ t('social.clientSecret') }}</label>
                <input
                  id="social-client-secret"
                  v-model="form.client_secret"
                  type="password"
                  class="field"
                  autocomplete="new-password"
                  :placeholder="settings?.has_secret ? t('social.secretSaved') : ''"
                />
                <span class="muted" style="font-size: 12px">{{ t('social.secretHint') }}</span>
              </div>
            </div>
            <div class="field-wrap">
              <label class="label" for="social-redirect">{{ t('social.redirectUri') }}</label>
              <div class="ob-row" style="gap: 10px; flex-wrap: wrap">
                <input id="social-redirect" :value="settings?.redirect_uri ?? ''" readonly class="field mono" style="flex: 1; min-width: 260px" />
                <button type="button" class="btn btn--sm" @click="copyRedirect">{{ copied ? t('common.copied') : t('common.copy') }}</button>
              </div>
              <span class="muted" style="font-size: 12px; overflow-wrap: anywhere">{{ t('social.redirectHint') }}</span>
              <span class="muted" style="font-size: 12px">{{ t('social.originHint') }}</span>
            </div>
            <div class="ob-row">
              <button type="submit" class="btn btn--primary" :disabled="saving">{{ t('social.save') }}</button>
            </div>
          </form>
        </template>
      </section>
    </div>
  </div>
</template>
