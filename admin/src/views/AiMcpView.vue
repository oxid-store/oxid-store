<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { apiRequest, type ApiTokenView, type CreatedApiToken, type StoreSettings } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import { confirmDanger } from '../lib/confirm'

const ALL_SCOPES = ['catalog', 'orders', 'customers', 'discounts', 'plugins', 'webhooks', 'after_sales', 'system', 'reviews'] as const

const tokens = ref<ApiTokenView[]>([])
const loading = ref(true)
const { error, feedback, showError, showSuccess, clear } = useFeedback()
const newlyCreated = ref<CreatedApiToken | null>(null)
const activeClient = ref<'claude' | 'antigravity' | 'opencode'>('claude')
const copiedKey = ref('')

const form = reactive({
  name: '',
  scopes: [...ALL_SCOPES] as string[],
})

const mcpEndpoint = computed(() => `${window.location.origin}/api/v1/mcp`)
const displayToken = computed(() => newlyCreated.value?.token || 'YOUR_OXID_MCP_TOKEN')

// The server is registered with the store's name, so several stores can be told apart.
const storeName = ref('')
const serverName = computed(
  () =>
    storeName.value
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-+|-+$/g, '') || 'oxidstore',
)

const snippetText = computed(() => {
  if (activeClient.value === 'claude') {
    return `claude mcp add --transport http ${serverName.value} ${mcpEndpoint.value} \\\n  --header "Authorization: Bearer ${displayToken.value}"`
  }
  return JSON.stringify(
    {
      mcpServers: {
        [serverName.value]: {
          url: mcpEndpoint.value,
          headers: {
            Authorization: `Bearer ${displayToken.value}`,
          },
        },
      },
    },
    null,
    2,
  )
})

function toggleScope(scope: string) {
  const idx = form.scopes.indexOf(scope)
  if (idx >= 0) form.scopes.splice(idx, 1)
  else form.scopes.push(scope)
}

async function copyText(text: string, key: string) {
  try {
    await navigator.clipboard.writeText(text)
    copiedKey.value = key
    setTimeout(() => {
      copiedKey.value = ''
    }, 1800)
  } catch {
    // ignore
  }
}

async function loadStoreName() {
  try {
    storeName.value = (await apiRequest<StoreSettings>('/api/v1/admin/settings')).store_name
  } catch {
    // keeps the default name
  }
}

async function loadTokens() {
  loading.value = true
  clear()
  try {
    tokens.value = await apiRequest<ApiTokenView[]>('/api/v1/admin/ai/tokens')
  } catch (err) {
    showError(err)
  } finally {
    loading.value = false
  }
}

async function createToken() {
  clear()
  try {
    const res = await apiRequest<CreatedApiToken>('/api/v1/admin/ai/tokens', {
      method: 'POST',
      body: JSON.stringify({
        name: form.name,
        scopes: form.scopes,
      }),
    })
    newlyCreated.value = res
    form.name = ''
    await loadTokens()
    showSuccess(t('ai.created', { name: res.meta.name }))
  } catch (err) {
    showError(err)
  }
}

async function revokeToken(tok: ApiTokenView) {
  if (!await confirmDanger(t('ai.confirmRevoke', { name: tok.name }))) return
  clear()
  try {
    await apiRequest(`/api/v1/admin/ai/tokens/${tok.id}`, { method: 'DELETE' })
    await loadTokens()
    showSuccess(t('ai.revoked', { name: tok.name }))
  } catch (err) {
    showError(err)
  }
}

onMounted(() => {
  loadTokens()
  loadStoreName()
})
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('ai.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('nav.ai') }}</h1>
      </div>
      <span class="status status--on">{{ t('ai.serverOn') }}</span>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <!-- Token recém-gerado (exibido 1 única vez) -->
    <section
      v-if="newlyCreated"
      class="card"
      style="border-color: var(--color-primary); display: grid; gap: 14px"
    >
      <div class="card__head" style="margin-bottom: 0">
        <span style="color: var(--color-primary)">{{ t('ai.createdTitle') }}</span>
        <button type="button" class="btn btn--primary btn--sm" @click="copyText(newlyCreated.token, 'token')">
          {{ copiedKey === 'token' ? t('common.copied') : t('ai.copyToken') }}
        </button>
      </div>
      <pre
        class="mono"
        style="
          margin: 0;
          padding: 14px;
          background: var(--color-surface2);
          border: 1px solid var(--color-hairline-strong);
          border-radius: var(--radius-control);
          font-size: 13px;
          word-break: break-all;
        "
      >{{ newlyCreated.token }}</pre>
    </section>

    <div class="bento">
      <!-- Gerar novo token -->
      <section class="card col-5" style="display: grid; gap: 16px">
        <div class="card__head" style="margin-bottom: 0"><span>{{ t('ai.newCard') }}</span></div>
        <form style="display: grid; gap: 16px" @submit.prevent="createToken">
          <div class="field-wrap">
            <label class="label" for="ai-name">{{ t('ai.agentName') }}</label>
            <input id="ai-name" v-model="form.name" required :placeholder="t('ai.agentNamePh')" class="field" />
          </div>

          <div class="field-wrap" role="group" aria-labelledby="ai-scopes-label">
            <span id="ai-scopes-label" class="label">{{ t('ai.scopes') }}</span>
            <div class="ob-row" style="gap: 8px">
              <button
                v-for="s in ALL_SCOPES"
                :key="s"
                type="button"
                class="tag"
                :class="{ 'tag--primary': form.scopes.includes(s) }"
                style="cursor: pointer; background: transparent"
                :aria-pressed="form.scopes.includes(s)"
                @click="toggleScope(s)"
              >
                {{ form.scopes.includes(s) ? '✓ ' : '+ ' }}{{ s }}
              </button>
            </div>
          </div>

          <button type="submit" class="btn btn--primary" :disabled="form.scopes.length === 0">
            {{ t('ai.generate') }}
          </button>
        </form>
      </section>

      <!-- Snippets prontos de conexão -->
      <section class="card col-7" style="display: grid; gap: 16px">
        <div class="card__head" style="margin-bottom: 0">
          <span>{{ t('ai.connectCard') }}</span>
          <button type="button" class="btn btn--sm" @click="copyText(snippetText, 'snippet')">
            {{ copiedKey === 'snippet' ? t('common.copied') : t('common.copy') }}
          </button>
        </div>

        <div class="tabs" role="tablist">
          <button type="button" role="tab" class="tab" :aria-selected="activeClient === 'claude'" @click="activeClient = 'claude'">
            Claude Code
          </button>
          <button type="button" role="tab" class="tab" :aria-selected="activeClient === 'antigravity'" @click="activeClient = 'antigravity'">
            Antigravity
          </button>
          <button type="button" role="tab" class="tab" :aria-selected="activeClient === 'opencode'" @click="activeClient = 'opencode'">
            OpenCode / Cursor
          </button>
        </div>

        <pre
          class="mono"
          style="
            margin: 0;
            padding: 16px;
            background: var(--color-surface2);
            border: 1px solid var(--color-hairline);
            border-radius: var(--radius-control);
            font-size: 12px;
            overflow-x: auto;
          "
        >{{ snippetText }}</pre>

        <div class="muted" style="font-size: 13px">
          {{ t('ai.endpoint') }}: <code class="mono">{{ mcpEndpoint }}</code> · {{ t('ai.endpointInfo') }}
        </div>
      </section>

      <!-- Tokens ativos -->
      <section class="card col-12">
        <div class="card__head">
          <span>{{ t('ai.activeCard') }}</span>
          <span>{{ tokens.length }} {{ t('common.records') }}</span>
        </div>

        <div v-if="loading" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
        <p v-else-if="tokens.length === 0" class="muted">{{ t('ai.noTokens') }}</p>

        <table v-else class="table">
          <thead>
            <tr>
              <th>{{ t('ai.colName') }}</th>
              <th>{{ t('ai.colPrefix') }}</th>
              <th>{{ t('ai.colScopes') }}</th>
              <th>{{ t('ai.colLastUsed') }}</th>
              <th class="num">{{ t('ai.colActions') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="tok in tokens" :key="tok.id">
              <td>{{ tok.name }}</td>
              <td class="mono muted">{{ tok.token_prefix }}…</td>
              <td>
                <div class="ob-row" style="gap: 6px">
                  <span v-for="s in tok.scopes" :key="s" class="tag">{{ s }}</span>
                </div>
              </td>
              <td class="mono muted" style="font-size: 12px">{{ formatDateTime(tok.last_used_at) }}</td>
              <td class="num">
                <button type="button" class="btn btn--ghost btn--sm" @click="revokeToken(tok)">
                  {{ t('ai.revoke') }}
                </button>
              </td>
            </tr>
          </tbody>
        </table>
      </section>

      <div class="col-12 cross" aria-hidden="true">+ + + + + + + + + + + +</div>
    </div>
  </div>
</template>
