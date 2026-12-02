<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { apiRequest, type ApiTokenView, type CreatedApiToken } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'

const ALL_SCOPES = ['catalog', 'orders', 'customers', 'discounts', 'plugins'] as const

const tokens = ref<ApiTokenView[]>([])
const loading = ref(true)
const error = ref('')
const newlyCreated = ref<CreatedApiToken | null>(null)
const activeClient = ref<'claude' | 'antigravity' | 'opencode'>('claude')
const copiedKey = ref('')

const form = reactive({
  name: '',
  scopes: [...ALL_SCOPES] as string[],
})

const mcpEndpoint = computed(() => `${window.location.origin}/api/v1/mcp`)
const displayToken = computed(() => newlyCreated.value?.token || 'SEU_TOKEN_OXID_MCP')

const snippetText = computed(() => {
  if (activeClient.value === 'claude') {
    return `claude mcp add --transport http oxidstore ${mcpEndpoint.value} \\\n  --header "Authorization: Bearer ${displayToken.value}"`
  }
  return JSON.stringify(
    {
      mcpServers: {
        oxidstore: {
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

async function loadTokens() {
  loading.value = true
  error.value = ''
  try {
    tokens.value = await apiRequest<ApiTokenView[]>('/api/v1/admin/ai/tokens')
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
}

async function createToken() {
  error.value = ''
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
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function revokeToken(tok: ApiTokenView) {
  if (!confirm(`Revogar o token "${tok.name}"? Agentes usando esta chave perderão acesso imediatamente.`)) return
  try {
    await apiRequest(`/api/v1/admin/ai/tokens/${tok.id}`, { method: 'DELETE' })
    await loadTokens()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

onMounted(loadTokens)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">09 / AI-NATIVE · MODEL CONTEXT PROTOCOL</div>
        <h1 class="display display--md">IA &amp; MCP</h1>
      </div>
      <span class="status status--on">MCP SERVER ATIVO</span>
    </header>

    <div v-if="error" class="toast">
      <span class="toast__key">{{ t('common.error') }}</span>
      <span>{{ error }}</span>
    </div>

    <!-- Token recém-gerado (exibido 1 única vez) -->
    <section
      v-if="newlyCreated"
      class="card"
      style="border-color: var(--color-primary); display: grid; gap: 14px"
    >
      <div class="card__head" style="margin-bottom: 0">
        <span style="color: var(--color-primary)">TOKEN CRIADO · COPIE AGORA (EXIBIDO APENAS UMA VEZ)</span>
        <button type="button" class="btn btn--primary btn--sm" @click="copyText(newlyCreated.token, 'token')">
          {{ copiedKey === 'token' ? t('common.copied') : 'Copiar Token' }}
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
        <div class="card__head" style="margin-bottom: 0"><span>NOVO TOKEN DE AGENTE IA</span><span>01</span></div>
        <form style="display: grid; gap: 16px" @submit.prevent="createToken">
          <div class="field-wrap">
            <label class="label">Nome do agente / máquina</label>
            <input v-model="form.name" required placeholder="Ex.: Claude Code - Workstation" class="field" />
          </div>

          <div class="field-wrap">
            <label class="label">Escopos permitidos</label>
            <div class="ob-row" style="gap: 8px">
              <button
                v-for="s in ALL_SCOPES"
                :key="s"
                type="button"
                class="tag"
                :class="{ 'tag--primary': form.scopes.includes(s) }"
                style="cursor: pointer; background: transparent"
                @click="toggleScope(s)"
              >
                {{ form.scopes.includes(s) ? '✓ ' : '+ ' }}{{ s }}
              </button>
            </div>
          </div>

          <button type="submit" class="btn btn--primary" :disabled="form.scopes.length === 0">
            + Gerar Token MCP
          </button>
        </form>
      </section>

      <!-- Snippets prontos de conexão -->
      <section class="card col-7" style="display: grid; gap: 16px">
        <div class="card__head" style="margin-bottom: 0">
          <span>CONECTAR CLI / IDE</span>
          <button type="button" class="btn btn--sm" @click="copyText(snippetText, 'snippet')">
            {{ copiedKey === 'snippet' ? t('common.copied') : t('common.copy') }}
          </button>
        </div>

        <div class="tabs" role="tablist">
          <button type="button" class="tab" :aria-selected="activeClient === 'claude'" @click="activeClient = 'claude'">
            Claude Code
          </button>
          <button type="button" class="tab" :aria-selected="activeClient === 'antigravity'" @click="activeClient = 'antigravity'">
            Antigravity
          </button>
          <button type="button" class="tab" :aria-selected="activeClient === 'opencode'" @click="activeClient = 'opencode'">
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
          Endpoint MCP: <code class="mono">{{ mcpEndpoint }}</code> · Expõe <strong>18 tools</strong> administrativas + <strong>2 resources</strong> de documentação (Storefront &amp; AI Guide).
        </div>
      </section>

      <!-- Tokens ativos -->
      <section class="card col-12">
        <div class="card__head">
          <span>TOKENS ATIVOS</span>
          <span>{{ tokens.length }} {{ t('common.records') }}</span>
        </div>

        <div v-if="loading" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
        <p v-else-if="tokens.length === 0" class="muted">
          Nenhum token MCP criado ainda. Gere um acima para conectar seu Antigravity, Claude Code ou OpenCode.
        </p>

        <table v-else class="table">
          <thead>
            <tr>
              <th>Nome</th>
              <th>Prefixo</th>
              <th>Escopos</th>
              <th>Último Uso</th>
              <th class="num">Ações</th>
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
                  Revogar
                </button>
              </td>
            </tr>
          </tbody>
        </table>
      </section>

      <div class="col-12 cross">+ + + + + + + + + + + +</div>
    </div>
  </div>
</template>
