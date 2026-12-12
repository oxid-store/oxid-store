<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { deleteAddress, listAddresses, setDefaultAddress, type CustomerAddress } from '../../lib/api'
import { askConfirm, notify } from '../../lib/ui'
import AddressForm from './AddressForm.vue'

const addresses = ref<CustomerAddress[]>([])
const editing = ref<CustomerAddress | null>(null)
const formOpen = ref(false)
const loading = ref(true)
const error = ref('')

async function load() {
  error.value = ''
  try {
    addresses.value = await listAddresses()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao carregar endereços'
  } finally {
    loading.value = false
  }
}

function open(address: CustomerAddress | null) {
  editing.value = address
  formOpen.value = true
}

async function onSaved() {
  formOpen.value = false
  await load()
}

async function run(action: () => Promise<unknown>, message: string) {
  try {
    await action()
    notify(message, 'success')
    await load()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Erro ao atualizar endereço'
  }
}

async function remove(a: CustomerAddress) {
  const ok = await askConfirm({
    title: 'Excluir este endereço?',
    message: a.label || a.street,
    confirmLabel: 'Excluir',
    cancelLabel: 'Voltar',
    danger: true,
  })
  if (!ok) return
  run(() => deleteAddress(a.id), 'Endereço excluído')
}

onMounted(load)
</script>

<template>
  <section class="bg-white rounded-3xl border border-stone-200 p-6 space-y-5">
    <div class="flex items-center justify-between gap-3">
      <h2 class="font-semibold text-stone-900">
        {{ formOpen ? (editing ? 'Editar endereço' : 'Novo endereço') : 'Meus endereços' }}
      </h2>
      <button v-if="!formOpen" type="button" class="rounded-xl bg-red-700 hover:brightness-110 disabled:opacity-40 text-on-primary font-semibold px-5 py-2.5 text-sm cursor-pointer transition-colors" @click="open(null)">Adicionar</button>
    </div>

    <p v-if="error" class="text-sm text-red-400 bg-red-50 border border-red-200 rounded-xl px-3.5 py-2.5">{{ error }}</p>

    <AddressForm
      v-if="formOpen"
      :key="editing?.id ?? 'new'"
      :address="editing"
      @saved="onSaved"
      @cancel="formOpen = false"
    />
    <p v-else-if="loading" class="text-sm text-stone-500">Carregando endereços...</p>
    <p v-else-if="addresses.length === 0" class="text-sm text-stone-600">
      Nenhum endereço cadastrado.
    </p>
    <ul v-else class="grid grid-cols-1 sm:grid-cols-2 gap-4">
      <li
        v-for="a in addresses"
        :key="a.id"
        class="rounded-2xl border p-4 space-y-3 text-sm"
        :class="a.is_default ? 'border-stone-900' : 'border-stone-200'"
      >
        <div class="flex items-center justify-between gap-2">
          <span class="font-semibold text-stone-900">{{ a.label || 'Endereço' }}</span>
          <span v-if="a.is_default" class="text-[11px] font-mono uppercase text-emerald-700">Padrão</span>
        </div>
        <address class="not-italic text-stone-600 leading-relaxed">
          {{ a.recipient_name }}<br />
          {{ [a.street, a.number, a.complement].filter(Boolean).join(', ') }}<br />
          {{ [a.neighborhood, a.city, a.state].filter(Boolean).join(' · ') }}<br />
          <span class="font-mono">{{ a.zip }}</span>
          <template v-if="a.phone"><br />{{ a.phone }}</template>
        </address>
        <div class="flex flex-wrap gap-3 text-xs font-semibold">
          <button type="button" class="text-stone-900 hover:underline cursor-pointer" @click="open(a)">Editar</button>
          <button
            v-if="!a.is_default"
            type="button"
            class="text-stone-900 hover:underline cursor-pointer"
            @click="run(() => setDefaultAddress(a.id), 'Endereço padrão atualizado')"
          >
            Tornar padrão
          </button>
          <button type="button" class="text-red-400 hover:underline cursor-pointer" @click="remove(a)">Excluir</button>
        </div>
      </li>
    </ul>
  </section>
</template>
