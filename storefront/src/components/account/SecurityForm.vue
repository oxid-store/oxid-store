<script setup lang="ts">
import { reactive, ref } from 'vue'
import { changePassword, customer } from '../../lib/api'
import { notify } from '../../lib/ui'

const form = reactive({ current: '', next: '', confirm: '' })
const saving = ref(false)
const error = ref('')

async function submit() {
  error.value = ''
  if (form.next !== form.confirm) {
    error.value = 'A confirmação não confere com a nova senha.'
    return
  }
  saving.value = true
  try {
    await changePassword(form.current, form.next)
    Object.assign(form, { current: '', next: '', confirm: '' })
    notify('Senha alterada. As outras sessões foram encerradas.', 'success')
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao trocar a senha'
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <section class="bg-white rounded-3xl border border-stone-200 p-6 space-y-5">
    <h2 class="font-semibold text-stone-900">Trocar senha</h2>
    <form class="space-y-4 max-w-md" @submit.prevent="submit">
      <input :value="customer?.email" autocomplete="username" class="hidden" readonly />
      <label class="block">
        <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Senha atual</span>
        <input v-model="form.current" type="password" required autocomplete="current-password" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
      </label>
      <label class="block">
        <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Nova senha</span>
        <input v-model="form.next" type="password" required minlength="8" autocomplete="new-password" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
      </label>
      <label class="block">
        <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Confirmar nova senha</span>
        <input v-model="form.confirm" type="password" required minlength="8" autocomplete="new-password" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
      </label>
      <p v-if="error" class="text-sm text-red-700 bg-red-50 border border-red-200 rounded-xl px-3.5 py-2.5">{{ error }}</p>
      <button type="submit" :disabled="saving" class="rounded-xl bg-stone-900 hover:bg-stone-800 disabled:opacity-40 text-white font-semibold px-5 py-2.5 text-sm cursor-pointer transition-colors">
        {{ saving ? 'Salvando...' : 'Alterar senha' }}
      </button>
    </form>
  </section>
</template>
