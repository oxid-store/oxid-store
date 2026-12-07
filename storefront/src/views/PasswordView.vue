<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { api, logoutCustomer } from '../lib/api'

const route = useRoute()
const resetting = computed(() => route.name === 'reset-password')
const token = computed(() => (typeof route.query.token === 'string' ? route.query.token : ''))
const email = ref('')
const password = ref('')
const error = ref('')
const done = ref(false)
const sending = ref(false)

watch(resetting, () => {
  done.value = false
  error.value = ''
})

async function submit() {
  error.value = ''
  sending.value = true
  try {
    if (resetting.value) {
      await api('/api/v1/storefront/auth/password/reset', {
        method: 'POST',
        body: JSON.stringify({ token: token.value, password: password.value }),
      })
      // A new password ends every open session.
      logoutCustomer()
      password.value = ''
    } else {
      await api('/api/v1/storefront/auth/password/forgot', {
        method: 'POST',
        body: JSON.stringify({ email: email.value }),
      })
    }
    done.value = true
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Não foi possível concluir'
  } finally {
    sending.value = false
  }
}
</script>

<template>
  <section class="max-w-md mx-auto bg-white rounded-3xl border border-stone-200 p-7 sm:p-8 space-y-6">
    <h1 class="text-2xl font-bold tracking-tight text-stone-900">
      {{ resetting ? 'Criar nova senha' : 'Recuperar senha' }}
    </h1>

    <p v-if="done" role="status" class="text-sm text-stone-700">
      {{
        resetting
          ? 'Senha salva. Entre com a nova senha.'
          : 'Se o e-mail estiver cadastrado, o link chegará em instantes.'
      }}
    </p>

    <form v-else class="space-y-4" @submit.prevent="submit">
      <label v-if="resetting" class="block">
        <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Nova senha (mínimo 8 caracteres)</span>
        <input v-model="password" type="password" required minlength="8" autocomplete="new-password" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
      </label>
      <label v-else class="block">
        <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">E-mail</span>
        <input v-model="email" type="email" required autocomplete="email" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
      </label>
      <p v-if="error" class="text-sm text-red-700 bg-red-50 border border-red-200 rounded-xl px-3.5 py-2.5">{{ error }}</p>
      <button type="submit" :disabled="sending" class="w-full rounded-xl bg-stone-900 hover:bg-stone-800 disabled:opacity-40 text-white font-semibold px-5 py-2.5 text-sm cursor-pointer transition-colors">
        {{ sending ? 'Enviando...' : resetting ? 'Salvar nova senha' : 'Enviar link' }}
      </button>
    </form>

    <router-link to="/account" class="inline-block text-sm text-stone-600 underline">Voltar para a conta</router-link>
  </section>
</template>
