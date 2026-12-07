<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { apiRequest, currentUser, type PublicUser } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import { confirmDialog } from '../lib/confirm'

const members = ref<PublicUser[]>([])
const saving = ref(false)
const resetting = ref<string | null>(null)
const newPassword = ref('')
const form = reactive({ name: '', email: '', role: 'operator', password: '' })
const { error, feedback, showError, showSuccess, clear } = useFeedback()

async function load() {
  try {
    members.value = await apiRequest<PublicUser[]>('/api/v1/admin/team')
  } catch (err) {
    showError(err)
  }
}

async function send(method: 'POST' | 'PATCH', path: string, body: unknown, message: string) {
  clear()
  saving.value = true
  try {
    await apiRequest(path, { method, body: JSON.stringify(body) })
    showSuccess(message)
    return true
  } catch (err) {
    showError(err)
    return false
  } finally {
    saving.value = false
    await load()
  }
}

async function add() {
  if (await send('POST', '/api/v1/admin/team', form, t('team.added'))) {
    Object.assign(form, { name: '', email: '', role: 'operator', password: '' })
  }
}

async function change(member: PublicUser, body: Record<string, unknown>, question: string) {
  if (!await confirmDialog(t(question, { name: member.name }))) return load()
  await send('PATCH', `/api/v1/admin/team/${member.id}`, body, t('team.saved'))
}

async function resetPassword(member: PublicUser) {
  if (await send('PATCH', `/api/v1/admin/team/${member.id}`, { password: newPassword.value }, t('team.saved'))) {
    resetting.value = null
    newPassword.value = ''
  }
}

onMounted(load)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('nav.group.system') }}</div>
        <h1 class="display display--md">{{ t('nav.team') }}</h1>
      </div>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <section class="card" style="display: grid; gap: 14px">
      <p class="muted" style="margin: 0; font-size: 14px">{{ t('team.roles') }}</p>
      <ul class="list">
        <li v-for="member in members" :key="member.id" style="gap: 12px; flex-wrap: wrap">
          <span style="overflow-wrap: anywhere">
            {{ member.name }}
            <span class="muted mono" style="display: block; font-size: 12px">{{ member.email }}</span>
          </span>
          <span v-if="member.id === currentUser?.id" class="tag">{{ t('team.you') }}</span>
          <span v-else class="ob-row" style="gap: 10px; flex-wrap: wrap">
            <select
              class="field field--sm"
              style="width: auto"
              :value="member.role"
              :disabled="saving"
              :aria-label="t('team.role')"
              @change="change(member, { role: ($event.target as HTMLSelectElement).value }, 'team.confirmRole')"
            >
              <option value="operator">{{ t('team.operator') }}</option>
              <option value="admin">{{ t('team.admin') }}</option>
            </select>
            <button type="button" class="btn btn--sm" :disabled="saving" @click="change(member, { is_active: !member.is_active }, member.is_active ? 'team.confirmBlock' : 'team.confirmUnblock')">
              {{ member.is_active ? t('team.block') : t('team.unblock') }}
            </button>
            <button type="button" class="btn btn--sm" :aria-expanded="resetting === member.id" @click="resetting = resetting === member.id ? null : member.id; newPassword = ''">
              {{ t('team.newPassword') }}
            </button>
            <span class="status" :class="{ 'status--on': member.is_active }">{{ member.is_active ? t('team.active') : t('team.blocked') }}</span>
          </span>
          <form v-if="resetting === member.id" class="ob-row" style="gap: 10px; flex-basis: 100%" @submit.prevent="resetPassword(member)">
            <input v-model="newPassword" type="password" required minlength="8" autocomplete="new-password" class="field field--sm" style="max-width: 320px" :aria-label="t('team.newPassword')" :placeholder="t('team.newPassword')" />
            <button type="submit" class="btn btn--primary btn--sm" :disabled="saving">{{ t('sec.save') }}</button>
          </form>
        </li>
      </ul>
    </section>

    <section class="card" style="display: grid; gap: 14px">
      <div class="card__head" style="margin-bottom: 0"><span>{{ t('team.add') }}</span></div>
      <form class="ob-grid-4" style="align-items: end" @submit.prevent="add">
        <label class="field-wrap"><span class="label">{{ t('team.name') }}</span><input v-model="form.name" required maxlength="150" class="field" /></label>
        <label class="field-wrap"><span class="label">E-mail</span><input v-model="form.email" type="email" required autocomplete="off" class="field" /></label>
        <label class="field-wrap">
          <span class="label">{{ t('team.role') }}</span>
          <select v-model="form.role" class="field"><option value="operator">{{ t('team.operator') }}</option><option value="admin">{{ t('team.admin') }}</option></select>
        </label>
        <label class="field-wrap"><span class="label">{{ t('team.initialPassword') }}</span><input v-model="form.password" type="password" required minlength="8" autocomplete="new-password" class="field" /></label>
        <div><button type="submit" class="btn btn--primary" :disabled="saving">{{ t('team.add') }}</button></div>
      </form>
    </section>
  </div>
</template>
