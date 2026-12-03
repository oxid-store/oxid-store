<script setup lang="ts">
import { ref } from 'vue'
import { customer, updateProfile } from '../../lib/api'
import { notify } from '../../lib/ui'

const name = ref(customer.value?.name ?? '')
const document = ref(customer.value?.document ?? '')
const phone = ref(customer.value?.phone ?? '')
const saving = ref(false)
const error = ref('')

async function submit() {
  saving.value = true
  error.value = ''
  try {
    await updateProfile({
      name: name.value,
      document: document.value,
      phone: phone.value,
    })
    document.value = customer.value?.document ?? ''
    phone.value = customer.value?.phone ?? ''
    notify('Dados atualizados', 'success')
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao salvar dados'
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <section class="bg-white rounded-3xl border border-stone-200 p-6 space-y-5">
    <h2 class="font-semibold text-stone-900">Meus dados</h2>
    <form class="space-y-4 max-w-md" @submit.prevent="submit">
      <label class="block">
        <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Nome</span>
        <input v-model="name" required maxlength="150" autocomplete="name" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
      </label>
      <label class="block">
        <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">E-mail</span>
        <input :value="customer?.email" disabled class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900 bg-stone-100 text-stone-500" />
      </label>
      <label class="block">
        <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Documento (CPF/CNPJ ou ID fiscal)</span>
        <input v-model="document" maxlength="64" placeholder="Opcional" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-stone-900" />
      </label>
      <label class="block">
        <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Telefone</span>
        <input v-model="phone" type="tel" maxlength="32" autocomplete="tel" placeholder="Opcional" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
      </label>
      <p v-if="error" class="text-sm text-red-700 bg-red-50 border border-red-200 rounded-xl px-3.5 py-2.5">{{ error }}</p>
      <button type="submit" :disabled="saving" class="rounded-xl bg-stone-900 hover:bg-stone-800 disabled:opacity-40 text-white font-semibold px-5 py-2.5 text-sm cursor-pointer transition-colors">
        {{ saving ? 'Salvando...' : 'Salvar dados' }}
      </button>
    </form>
  </section>
</template>
