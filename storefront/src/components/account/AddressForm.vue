<script setup lang="ts">
import { reactive, ref } from 'vue'
import { customer, lookupZip, saveAddress, type CustomerAddress } from '../../lib/api'
import { notify } from '../../lib/ui'

const props = defineProps<{ address: CustomerAddress | null }>()
const emit = defineEmits<{ saved: []; cancel: [] }>()

const a = props.address
const form = reactive({
  label: a?.label ?? '',
  recipient_name: a?.recipient_name ?? customer.value?.name ?? '',
  phone: a?.phone ?? '',
  zip: a?.zip ?? '',
  street: a?.street ?? '',
  number: a?.number ?? '',
  complement: a?.complement ?? '',
  neighborhood: a?.neighborhood ?? '',
  city: a?.city ?? '',
  state: a?.state ?? '',
  is_default: a?.is_default ?? false,
})

const saving = ref(false)
const lookingUp = ref(false)
const error = ref('')

// Só no evento de digitação: abrir um endereço salvo não sobrescreve o que o cliente ajustou.
async function onZipInput() {
  const zip = form.zip.replace(/\D/g, '')
  if (zip.length !== 8) return
  lookingUp.value = true
  try {
    const found = await lookupZip(zip)
    if (form.zip.replace(/\D/g, '') !== zip) return
    form.street = found.street || form.street
    form.neighborhood = found.neighborhood || form.neighborhood
    form.city = found.city
    form.state = found.state
  } catch {
    // CEP não encontrado ou plugin indisponível: preenchimento manual
  } finally {
    lookingUp.value = false
  }
}

async function submit() {
  saving.value = true
  error.value = ''
  try {
    await saveAddress({ ...form }, props.address?.id)
    notify('Endereço salvo', 'success')
    emit('saved')
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao salvar endereço'
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <form class="grid grid-cols-1 sm:grid-cols-6 gap-4" @submit.prevent="submit">
    <label class="sm:col-span-3">
      <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">CEP {{ lookingUp ? '· buscando...' : '' }}</span>
      <input v-model="form.zip" required maxlength="20" autocomplete="postal-code" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" @input="onZipInput" />
    </label>
    <label class="sm:col-span-3">
      <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Identificação</span>
      <input v-model="form.label" maxlength="60" placeholder="Casa, Trabalho..." class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
    </label>
    <label class="sm:col-span-4">
      <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Rua / Avenida</span>
      <input v-model="form.street" required maxlength="200" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
    </label>
    <label class="sm:col-span-2">
      <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Número</span>
      <input v-model="form.number" required maxlength="30" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
    </label>
    <label class="sm:col-span-3">
      <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Complemento</span>
      <input v-model="form.complement" maxlength="120" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
    </label>
    <label class="sm:col-span-3">
      <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Bairro</span>
      <input v-model="form.neighborhood" maxlength="120" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
    </label>
    <label class="sm:col-span-4">
      <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Cidade</span>
      <input v-model="form.city" required maxlength="120" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
    </label>
    <label class="sm:col-span-2">
      <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Estado</span>
      <input v-model="form.state" required maxlength="60" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
    </label>
    <label class="sm:col-span-3">
      <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Destinatário</span>
      <input v-model="form.recipient_name" required maxlength="150" autocomplete="name" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
    </label>
    <label class="sm:col-span-3">
      <span class="block text-xs font-mono uppercase text-stone-500 mb-1.5">Telefone</span>
      <input v-model="form.phone" type="tel" maxlength="32" autocomplete="tel" class="w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-stone-900" />
    </label>

    <label v-if="!address?.is_default" class="sm:col-span-6 flex items-center gap-2 text-sm text-stone-700">
      <input v-model="form.is_default" type="checkbox" />
      Usar como endereço padrão
    </label>

    <p v-if="error" class="sm:col-span-6 text-sm text-red-700 bg-red-50 border border-red-200 rounded-xl px-3.5 py-2.5">{{ error }}</p>

    <div class="sm:col-span-6 flex gap-3">
      <button type="submit" :disabled="saving" class="rounded-xl bg-stone-900 hover:bg-stone-800 disabled:opacity-40 text-white font-semibold px-5 py-2.5 text-sm cursor-pointer transition-colors">
        {{ saving ? 'Salvando...' : 'Salvar endereço' }}
      </button>
      <button type="button" class="rounded-xl border border-stone-300 bg-white hover:border-stone-900 px-5 py-2.5 text-sm font-medium cursor-pointer transition-colors" @click="emit('cancel')">Cancelar</button>
    </div>
  </form>
</template>
