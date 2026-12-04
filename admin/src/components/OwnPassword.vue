<script setup lang="ts">
import { reactive, ref } from 'vue'
import { apiRequest, setToken } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from './FeedbackBar.vue'

const form = reactive({ current_password: '', new_password: '' })
const saving = ref(false)
const { error, feedback, showError, showSuccess, clear } = useFeedback()

async function save() {
  clear()
  saving.value = true
  try {
    const session = await apiRequest<{ token: string }>('/api/v1/admin/auth/password', { method: 'POST', body: JSON.stringify(form) })
    setToken(session.token)
    Object.assign(form, { current_password: '', new_password: '' })
    showSuccess(t('team.passwordChanged'))
  } catch (err) {
    showError(err)
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <section class="card col-12" style="display: grid; gap: 14px">
    <div class="card__head" style="margin-bottom: 0"><span>{{ t('team.ownPassword') }}</span></div>
    <FeedbackBar :error="error" :feedback="feedback" />
    <form class="ob-grid-4" style="align-items: end" @submit.prevent="save">
      <label class="field-wrap"><span class="label">{{ t('team.currentPassword') }}</span><input v-model="form.current_password" type="password" required autocomplete="current-password" class="field" /></label>
      <label class="field-wrap"><span class="label">{{ t('team.newPassword') }}</span><input v-model="form.new_password" type="password" required minlength="8" autocomplete="new-password" class="field" /></label>
      <div><button type="submit" class="btn btn--primary" :disabled="saving">{{ t('sec.save') }}</button></div>
    </form>
  </section>
</template>
