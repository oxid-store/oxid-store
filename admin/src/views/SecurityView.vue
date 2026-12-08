<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import {
  apiRequest,
  type EmailSettings,
  type SecurityStatus,
  type TrustedDevice,
} from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import OwnPassword from '../components/OwnPassword.vue'

const status = ref<SecurityStatus | null>(null)
const devices = ref<TrustedDevice[]>([])
const settings = ref<EmailSettings | null>(null)
const adminOnly = ref(false)
const saving = ref(false)
const testing = ref(false)
const testTo = ref('')
const mail = useFeedback()
const access = useFeedback()

const form = reactive({
  enabled: false,
  smtp_host: '',
  smtp_port: 587,
  smtp_security: 'starttls',
  smtp_username: '',
  smtp_password: '',
  from_email: '',
  from_name: '',
  order_emails: true,
})

function fill(s: EmailSettings) {
  settings.value = s
  Object.assign(form, {
    enabled: s.enabled,
    smtp_host: s.smtp_host ?? '',
    smtp_port: s.smtp_port,
    smtp_security: s.smtp_security,
    smtp_username: s.smtp_username ?? '',
    smtp_password: '',
    from_email: s.from_email ?? '',
    from_name: s.from_name ?? '',
    order_emails: s.order_emails,
  })
}

async function loadAccess() {
  try {
    ;[status.value, devices.value] = await Promise.all([
      apiRequest<SecurityStatus>('/api/v1/admin/auth/security'),
      apiRequest<TrustedDevice[]>('/api/v1/admin/auth/devices'),
    ])
  } catch (err) {
    access.showError(err)
  }
}

async function save() {
  mail.clear()
  saving.value = true
  try {
    fill(
      await apiRequest<EmailSettings>('/api/v1/admin/email/settings', {
        method: 'PUT',
        body: JSON.stringify(form),
      }),
    )
    mail.showSuccess(t('sec.saved'))
    await loadAccess()
  } catch (err) {
    mail.showError(err)
  } finally {
    saving.value = false
  }
}

const usingPlugin = computed(() => Boolean(settings.value?.plugin))

// What the store sends from, and through whom, so the owner sees it before testing.
const summary = computed(() => {
  const s = settings.value
  if (!s) return ''
  const via = s.plugin ? s.plugin : s.enabled && s.smtp_host ? `SMTP (${s.smtp_host})` : ''
  if (!via) return t('sec.sendingNone')
  // The plugin's own sender wins over the store's.
  const email = (s.plugin && s.plugin_from_email) || s.from_email
  const name = (s.plugin && s.plugin_from_email ? s.plugin_from_name : s.from_name) || ''
  const from = email ? (name ? `${name} <${email}>` : email) : ''
  return from ? t('sec.sendingAs', { via, from }) : t('sec.sendingNoSender', { via })
})

async function sendTest() {
  mail.clear()
  testing.value = true
  try {
    await apiRequest('/api/v1/admin/email/test', { method: 'POST', body: JSON.stringify({ to: testTo.value }) })
    mail.showSuccess(t('sec.testSent'))
  } catch (err) {
    mail.showError(err)
  } finally {
    testing.value = false
  }
}

async function revoke(id: string) {
  access.clear()
  try {
    await apiRequest(`/api/v1/admin/auth/devices/${id}`, { method: 'DELETE' })
    await loadAccess()
  } catch (err) {
    access.showError(err)
  }
}

onMounted(async () => {
  await loadAccess()
  try {
    fill(await apiRequest<EmailSettings>('/api/v1/admin/email/settings'))
  } catch {
    // Only the `admin` role reads these settings.
    adminOnly.value = true
  }
})
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('sec.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('sec.title') }}</h1>
      </div>
    </header>

    <div class="bento">
      <OwnPassword />

      <section class="card col-12" style="display: grid; gap: 14px">
        <div class="card__head" style="margin-bottom: 0"><span>{{ t('sec.signInCard') }}</span></div>
        <FeedbackBar :error="access.error.value" />
        <template v-if="status">
          <p style="margin: 0">{{ status.code_required ? t('sec.codeOn') : t('sec.codeOff') }}</p>
          <p v-if="status.production && !status.email_configured" role="alert" style="margin: 0">
            {{ t('sec.noEmailWarning') }}
          </p>
          <p v-if="status.production && status.code_in_log" role="alert" style="margin: 0">
            {{ t('sec.codeInLogWarning') }}
          </p>
        </template>
        <div class="label">{{ t('sec.devices') }}</div>
        <p v-if="!devices.length" class="muted" style="margin: 0; font-size: 14px">{{ t('sec.noDevices') }}</p>
        <ul v-else class="list">
          <li v-for="device in devices" :key="device.id" style="gap: 12px; flex-wrap: wrap">
            <span style="overflow-wrap: anywhere">
              {{ device.label }}
              <span class="muted mono" style="display: block; font-size: 12px">
                {{ device.ip || '-' }} · {{ t('sec.lastUsed') }} {{ formatDateTime(device.last_used_at) }}
              </span>
            </span>
            <button type="button" class="btn btn--sm" @click="revoke(device.id)">{{ t('sec.revoke') }}</button>
          </li>
        </ul>
      </section>

      <section class="card col-12" style="display: grid; gap: 18px">
        <div class="card__head" style="margin-bottom: 0"><span>{{ t('sec.emailCard') }}</span></div>
        <p v-if="adminOnly" class="muted" style="margin: 0">{{ t('sec.adminOnly') }}</p>
        <template v-else>
          <p class="muted" style="margin: 0; font-size: 14px">
            {{ settings?.plugin ? t('sec.pluginInUse', { plugin: settings.plugin }) : t('sec.emailDesc') }}
          </p>
          <p v-if="summary" class="mono" style="margin: 0; font-size: 13px">{{ summary }}</p>
          <FeedbackBar :error="mail.error.value" :feedback="mail.feedback.value" />
          <form style="display: grid; gap: 18px" @submit.prevent="save">
            <label v-if="!usingPlugin" class="ob-row" style="gap: 8px"><input v-model="form.enabled" type="checkbox" /> {{ t('sec.useSmtp') }}</label>
            <div class="ob-grid-auto">
              <div v-if="!usingPlugin" class="field-wrap">
                <label class="label" for="smtp-host">{{ t('sec.host') }}</label>
                <input id="smtp-host" v-model="form.smtp_host" class="field" placeholder="smtp.example.com" />
              </div>
              <div v-if="!usingPlugin" class="field-wrap">
                <label class="label" for="smtp-port">{{ t('sec.port') }}</label>
                <input id="smtp-port" v-model.number="form.smtp_port" type="number" min="1" max="65535" class="field" />
              </div>
              <div v-if="!usingPlugin" class="field-wrap">
                <label class="label" for="smtp-security">{{ t('sec.security') }}</label>
                <select id="smtp-security" v-model="form.smtp_security" class="field">
                  <option value="starttls">STARTTLS (587)</option>
                  <option value="tls">TLS (465)</option>
                  <option value="none">{{ t('sec.noTls') }}</option>
                </select>
              </div>
              <div v-if="!usingPlugin" class="field-wrap">
                <label class="label" for="smtp-user">{{ t('sec.username') }}</label>
                <input id="smtp-user" v-model="form.smtp_username" class="field" autocomplete="off" />
              </div>
              <div v-if="!usingPlugin" class="field-wrap">
                <label class="label" for="smtp-pass">{{ t('login.password') }}</label>
                <input
                  id="smtp-pass"
                  v-model="form.smtp_password"
                  type="password"
                  class="field"
                  autocomplete="new-password"
                  :placeholder="settings?.has_password ? t('sec.keepPassword') : ''"
                />
              </div>
              <div class="field-wrap">
                <label class="label" for="from-email">{{ t('sec.fromEmail') }}</label>
                <input id="from-email" v-model="form.from_email" type="email" class="field" />
              </div>
              <div class="field-wrap">
                <label class="label" for="from-name">{{ t('sec.fromName') }}</label>
                <input id="from-name" v-model="form.from_name" class="field" />
              </div>
            </div>
            <label class="ob-row" style="gap: 8px"><input v-model="form.order_emails" type="checkbox" /> {{ t('sec.orderEmails') }}</label>
            <div class="ob-row">
              <button type="submit" class="btn btn--primary" :disabled="saving">{{ t('sec.save') }}</button>
            </div>
          </form>
          <form class="ob-row" style="gap: 10px; flex-wrap: wrap" @submit.prevent="sendTest">
            <input v-model="testTo" type="email" required class="field" style="max-width: 320px" :aria-label="t('sec.testTo')" :placeholder="t('sec.testTo')" />
            <button type="submit" class="btn" :disabled="testing || !settings?.ready">{{ t('sec.sendTest') }}</button>
          </form>
        </template>
      </section>
    </div>
  </div>
</template>
