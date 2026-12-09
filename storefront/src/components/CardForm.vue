<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import type { CardInput } from '../lib/api'

/** Card fields of the checkout. The card goes to the server once, to be charged, and is never kept. */
const model = defineModel<CardInput | null>({ required: true })
/**
 * `hasDelivery`: the order has a delivery address, so the billing address can be "the same", which
 * is the default. Without it (a digital order) the billing address is always asked, because the
 * gateway needs the zip code, street number and phone of whoever holds the card.
 */
const props = defineProps<{ hasDelivery?: boolean }>()
const sameAsDelivery = ref(true)
const askAddress = computed(() => !props.hasDelivery || !sameAsDelivery.value)

const form = reactive({ holder_name: '', number: '', expiry: '', cvv: '', zip: '', street_number: '', phone: '' })

function maskNumber(value: string): string {
  return value.replace(/\D/g, '').slice(0, 19).replace(/(.{4})/g, '$1 ').trim()
}
function maskZip(value: string): string {
  const digits = value.replace(/\D/g, '').slice(0, 8)
  return digits.length > 5 ? `${digits.slice(0, 5)}-${digits.slice(5)}` : digits
}
function maskExpiry(value: string): string {
  const digits = value.replace(/\D/g, '').slice(0, 4)
  return digits.length > 2 ? `${digits.slice(0, 2)}/${digits.slice(2)}` : digits
}

const complete = computed(() => {
  const [month, year] = form.expiry.split('/')
  return (
    form.holder_name.trim().length > 1 &&
    form.number.replace(/\D/g, '').length >= 12 &&
    month?.length === 2 &&
    year?.length === 2 &&
    form.cvv.length >= 3 &&
    (!askAddress.value || (form.zip.replace(/\D/g, '').length === 8 && form.street_number.trim() !== '' && form.phone.replace(/\D/g, '').length >= 10))
  )
})

watch(
  [form, sameAsDelivery],
  () => {
    const [month = '', year = ''] = form.expiry.split('/')
    model.value = complete.value
      ? {
          holder_name: form.holder_name.trim(),
          number: form.number.replace(/\s/g, ''),
          expiry_month: month,
          expiry_year: year,
          cvv: form.cvv,
          ...(askAddress.value ? { billing_zip: form.zip, billing_number: form.street_number.trim(), billing_phone: form.phone } : {}),
        }
      : null
  },
  { deep: true, immediate: true },
)

const input = 'w-full rounded-xl border border-stone-300 px-3.5 py-2.5 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-stone-900'
const label = 'block text-xs font-mono uppercase text-stone-500 mb-1.5'
</script>

<template>
  <fieldset class="space-y-3" aria-label="Dados do cartão">
    <div>
      <label :class="label" for="card-number">Número do cartão</label>
      <input id="card-number" :value="form.number" required inputmode="numeric" autocomplete="cc-number" placeholder="0000 0000 0000 0000" :class="input" @input="form.number = maskNumber(($event.target as HTMLInputElement).value)" />
    </div>
    <div>
      <label :class="label" for="card-name">Nome impresso no cartão</label>
      <input id="card-name" v-model="form.holder_name" required maxlength="100" autocomplete="cc-name" :class="input.replace('font-mono', '')" />
    </div>
    <div class="grid grid-cols-2 gap-3">
      <div>
        <label :class="label" for="card-expiry">Validade</label>
        <input id="card-expiry" :value="form.expiry" required inputmode="numeric" autocomplete="cc-exp" placeholder="MM/AA" :class="input" @input="form.expiry = maskExpiry(($event.target as HTMLInputElement).value)" />
      </div>
      <div>
        <label :class="label" for="card-cvv">Código de segurança</label>
        <input id="card-cvv" v-model="form.cvv" required inputmode="numeric" autocomplete="cc-csc" maxlength="4" placeholder="CVV" :class="input" @input="form.cvv = form.cvv.replace(/\D/g, '')" />
      </div>
    </div>
    <label v-if="hasDelivery" class="flex items-center gap-2 text-sm text-stone-700 cursor-pointer">
      <input v-model="sameAsDelivery" type="checkbox" class="rounded border-stone-300" />
      O endereço de fatura é o mesmo da entrega
    </label>
    <div v-if="askAddress" class="grid grid-cols-2 gap-3">
      <div>
        <label :class="label" for="card-zip">CEP</label>
        <input id="card-zip" :value="form.zip" required inputmode="numeric" autocomplete="postal-code" placeholder="00000-000" :class="input" @input="form.zip = maskZip(($event.target as HTMLInputElement).value)" />
      </div>
      <div>
        <label :class="label" for="card-street-number">Número</label>
        <input id="card-street-number" v-model="form.street_number" required maxlength="20" autocomplete="off" :class="input" />
      </div>
      <div class="col-span-2">
        <label :class="label" for="card-phone">Telefone</label>
        <input id="card-phone" v-model="form.phone" required inputmode="tel" autocomplete="tel" placeholder="(11) 91234-5678" :class="input" />
      </div>
    </div>
    <p class="text-xs text-stone-500">Os dados do cartão são enviados com segurança só para cobrar e não ficam guardados na loja.</p>
  </fieldset>
</template>
