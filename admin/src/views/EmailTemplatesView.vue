<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { apiRequest, type EmailPreview, type EmailTemplate } from '../lib/api'
import { t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import { confirmDanger } from '../lib/confirm'
import FeedbackBar from '../components/FeedbackBar.vue'

const templates = ref<EmailTemplate[]>([])
const selected = ref('')
const subject = ref('')
const body = ref('')
const preview = ref<EmailPreview | null>(null)
const testTo = ref('')
const busy = ref(false)
const loading = ref(true)
const bodyBox = ref<HTMLTextAreaElement | null>(null)
const { error, feedback, showError, showSuccess, clear } = useFeedback()

const current = computed(() => templates.value.find((x) => x.key === selected.value) ?? null)
const changed = computed(
  () => !!current.value && (subject.value !== current.value.subject || body.value !== current.value.body),
)
const label = (key: string) => t(`emails.name.${key}`)
const fromTheme = computed(() => current.value?.source === 'theme')

function open(key: string) {
  const found = templates.value.find((x) => x.key === key)
  if (!found) return
  selected.value = key
  subject.value = found.subject
  body.value = found.body
  preview.value = null
  clear()
}

async function load() {
  try {
    templates.value = await apiRequest<EmailTemplate[]>('/api/v1/admin/email-templates')
    open(selected.value || templates.value[0]?.key || '')
  } catch (err) {
    showError(err)
  } finally {
    loading.value = false
  }
}

const draft = () => ({ subject: subject.value, body: body.value })

async function run(action: () => Promise<void>) {
  busy.value = true
  clear()
  try {
    await action()
  } catch (err) {
    showError(err)
  } finally {
    busy.value = false
  }
}

const save = () =>
  run(async () => {
    await apiRequest(`/api/v1/admin/email-templates/${selected.value}`, {
      method: 'PUT',
      body: JSON.stringify(draft()),
    })
    const key = selected.value
    await load()
    open(key)
    showSuccess(t('emails.saved'))
  })

const reset = async () => {
  if (!(await confirmDanger(t('emails.resetConfirm')))) return
  await run(async () => {
    await apiRequest(`/api/v1/admin/email-templates/${selected.value}`, { method: 'DELETE' })
    const key = selected.value
    await load()
    open(key)
    showSuccess(t('emails.resetDone'))
  })
}

const setEnabled = (enabled: boolean) =>
  run(async () => {
    await apiRequest(`/api/v1/admin/email-templates/${selected.value}/enabled`, {
      method: 'PUT',
      body: JSON.stringify({ enabled }),
    })
    const key = selected.value
    await load()
    open(key)
    showSuccess(t(enabled ? 'emails.switchedOn' : 'emails.switchedOff'))
  })

const showPreview = () =>
  run(async () => {
    preview.value = await apiRequest<EmailPreview>(`/api/v1/admin/email-templates/${selected.value}/preview`, {
      method: 'POST',
      body: JSON.stringify(draft()),
    })
  })

const sendTest = () =>
  run(async () => {
    await apiRequest(`/api/v1/admin/email-templates/${selected.value}/test`, {
      method: 'POST',
      body: JSON.stringify({ ...draft(), to: testTo.value }),
    })
    showSuccess(t('emails.testSent', { to: testTo.value }))
  })

function insertVar(name: string) {
  const box = bodyBox.value
  const text = `{${name}}`
  if (!box) {
    body.value += text
    return
  }
  const start = box.selectionStart
  body.value = body.value.slice(0, start) + text + body.value.slice(box.selectionEnd)
  requestAnimationFrame(() => {
    box.focus()
    box.setSelectionRange(start + text.length, start + text.length)
  })
}

onMounted(load)
</script>

<template>
  <div>
    <header class="ob-head">
      <div>
        <h1 class="ob-title">{{ t('emails.title') }}</h1>
        <p class="muted" style="margin: 4px 0 0; max-width: 62ch">{{ t('emails.intro') }}</p>
      </div>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />
    <p v-if="loading" class="muted">{{ t('common.loading') }}</p>

    <div v-else class="bento">
      <nav class="card col-4" style="display: grid; gap: 4px; align-content: start" :aria-label="t('emails.title')">
        <button
          v-for="item in templates"
          :key="item.key"
          type="button"
          class="btn"
          :class="{ 'btn--primary': item.key === selected }"
          style="justify-content: space-between; text-align: left"
          @click="open(item.key)"
        >
          <span>{{ label(item.key) }}</span>
          <span class="muted" style="font-size: 12px">{{ !item.enabled ? t('emails.off') : item.source === 'theme' ? t('emails.source.theme') : item.source === 'admin' ? t('emails.edited') : '' }}</span>
        </button>
      </nav>

      <section v-if="current" class="card col-8" style="display: grid; gap: 16px">
        <div class="card__head" style="margin-bottom: 0">
          <span>{{ label(current.key) }}</span>
        </div>

        <label v-if="current.can_switch" class="ob-row" style="gap: 8px">
          <input type="checkbox" :checked="current.enabled" :disabled="busy" @change="setEnabled(($event.target as HTMLInputElement).checked)" />
          {{ t('emails.enabled') }}
        </label>
        <p v-else class="muted" style="margin: 0; font-size: 13px">{{ t('emails.alwaysOn') }}</p>
        <p v-if="!current.enabled" role="status" style="margin: 0; font-size: 13px">{{ t('emails.offNote') }}</p>
        <p v-if="fromTheme" role="status" style="margin: 0; font-size: 13px">
          {{ t('emails.fromTheme', { file: current.theme_file ?? '' }) }}
        </p>

        <div class="field-wrap">
          <label class="label" for="em-subject">{{ t('emails.subject') }}</label>
          <input id="em-subject" v-model="subject" class="field" maxlength="200" />
        </div>

        <div class="field-wrap">
          <label class="label" for="em-body">{{ t('emails.text') }}</label>
          <textarea id="em-body" ref="bodyBox" v-model="body" class="field" rows="9" maxlength="5000" style="height: auto; padding-block: 12px; resize: vertical"></textarea>
          <div v-if="current.vars.length" class="ob-row" style="gap: 6px; flex-wrap: wrap; margin-top: 6px">
            <span class="muted" style="font-size: 12px">{{ t('emails.variables') }}</span>
            <button v-for="v in current.vars" :key="v" type="button" class="btn mono" style="padding: 2px 8px; font-size: 12px" @click="insertVar(v)">{{ '{' + v + '}' }}</button>
          </div>
          <p class="muted" style="margin: 6px 0 0; font-size: 12px">{{ t('emails.autoNote') }}</p>
        </div>

        <div class="ob-row" style="gap: 10px; flex-wrap: wrap">
          <button type="button" class="btn btn--primary" :disabled="busy || !changed" @click="save">{{ t('emails.save') }}</button>
          <button type="button" class="btn" :disabled="busy" @click="showPreview">{{ t('emails.preview') }}</button>
          <button v-if="current.customized" type="button" class="btn" :disabled="busy" @click="reset">{{ t('emails.reset') }}</button>
        </div>

        <form class="ob-row" style="gap: 10px; flex-wrap: wrap" @submit.prevent="sendTest">
          <input v-model="testTo" type="email" required class="field" style="max-width: 300px" :aria-label="t('emails.testTo')" :placeholder="t('emails.testTo')" />
          <button type="submit" class="btn" :disabled="busy">{{ t('emails.sendTest') }}</button>
        </form>

        <div v-if="preview" style="display: grid; gap: 8px">
          <p class="mono" style="margin: 0; font-size: 13px">{{ preview.subject }}</p>
          <iframe :srcdoc="preview.html" sandbox="" :title="t('emails.preview')" style="width: 100%; height: 460px; border: 1px solid var(--color-border, #e5e7eb); border-radius: 8px; background: #fff"></iframe>
        </div>
      </section>
    </div>
  </div>
</template>
