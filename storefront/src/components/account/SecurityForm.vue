<script setup lang="ts">
import { reactive, ref } from 'vue'
import { changePassword, customer } from '../../lib/api'
import { notify, notifyError } from '../../lib/ui'

const form = reactive({ current: '', next: '', confirm: '' })
const saving = ref(false)

async function submit() {
  if (form.next !== form.confirm) {
    notify('A confirmação não confere com a nova senha.', 'error', { title: 'Senhas diferentes' })
    return
  }
  saving.value = true
  try {
    await changePassword(form.current, form.next)
    Object.assign(form, { current: '', next: '', confirm: '' })
    notify('Senha alterada. As outras sessões foram encerradas.', 'success')
  } catch (err) {
    notifyError(err, 'Não foi possível trocar a senha', 'Tente de novo.')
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
      <button type="submit" :disabled="saving" class="rounded-xl bg-stone-900 hover:bg-stone-800 disabled:opacity-40 text-white font-semibold px-5 py-2.5 text-sm cursor-pointer transition-colors">
        {{ saving ? 'Salvando...' : 'Alterar senha' }}
      </button>
    </form>
  </section>
</template>
