<script setup lang="ts">
import { computed, ref } from 'vue'
import { applyCoupon, cart, formatCents, pendingCoupon, removeCoupon } from '../lib/api'
import { notify } from '../lib/ui'

// The coupon field of the cart and the drawer. The core refuses with a sentence the buyer can
// act on (first purchase only, already used, enter your e-mail, minimum order, does not apply),
// and a guest's first-purchase coupon is only checked at checkout, so the box says so.
const props = withDefaults(defineProps<{ idPrefix?: string }>(), { idPrefix: 'coupon' })

const code = ref('')
const busy = ref(false)
const error = ref('')

const applied = computed(() => cart.value?.discount_code ?? '')
const zeroDiscount = computed(() => !!applied.value && !(cart.value?.discount_cents && cart.value.discount_cents > 0))

async function apply() {
  const value = code.value.trim()
  if (!value) {
    error.value = 'Digite o código do cupom.'
    return
  }
  busy.value = true
  error.value = ''
  try {
    await applyCoupon(value)
    notify(`Cupom ${value.toUpperCase()} aplicado`, 'success')
    code.value = ''
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Cupom inválido'
  } finally {
    busy.value = false
  }
}

async function remove() {
  busy.value = true
  error.value = ''
  try {
    await removeCoupon()
    notify('Cupom removido')
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Não foi possível remover o cupom'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="space-y-2">
    <div v-if="applied" class="rounded border border-emerald-200 bg-emerald-50 px-3.5 py-2.5 text-sm space-y-1.5" role="status">
      <div class="flex items-center justify-between gap-3">
        <span class="text-emerald-800">
          Cupom <span class="font-mono font-semibold">{{ applied }}</span> aplicado
        </span>
        <button type="button" class="text-emerald-800 underline text-xs cursor-pointer" :disabled="busy" @click="remove">
          Remover
        </button>
      </div>
      <p v-if="cart?.discount_cents && cart.discount_cents > 0" class="text-xs text-emerald-800">
        Desconto de <span class="font-mono">{{ formatCents(cart.discount_cents) }}</span> neste pedido.
      </p>
      <p v-else-if="zeroDiscount" class="text-xs text-emerald-800">
        O desconto deste cupom (como o frete grátis) é calculado no checkout, quando o frete é conhecido.
      </p>
      <p v-if="cart?.discount_first_order_only" class="text-xs text-stone-600">
        Vale só para a primeira compra. Conferimos ao finalizar o pedido.
      </p>
      <p v-if="cart?.discount_max_uses_per_customer" class="text-xs text-stone-600">
        Cada cliente pode usar este cupom {{ cart.discount_max_uses_per_customer }}
        {{ cart.discount_max_uses_per_customer === 1 ? 'vez' : 'vezes' }}. Conferimos ao finalizar o pedido.
      </p>
    </div>

    <form v-else class="space-y-2" novalidate @submit.prevent="apply">
      <label :for="`${props.idPrefix}-code`" class="field-label">Cupom de desconto</label>
      <div class="flex gap-2">
        <input
          :id="`${props.idPrefix}-code`"
          v-model="code"
          type="text"
          autocomplete="off"
          autocapitalize="characters"
          spellcheck="false"
          placeholder="CÓDIGO"
          class="field font-mono uppercase placeholder:normal-case"
          :class="error ? 'field--error' : ''"
          :aria-invalid="!!error"
          :aria-describedby="error ? `${props.idPrefix}-error` : undefined"
          @input="error = ''"
        />
        <button type="submit" class="btn" :disabled="busy">{{ busy ? '...' : 'Aplicar' }}</button>
      </div>
      <p v-if="pendingCoupon" class="field-help">
        O cupom <span class="font-mono">{{ pendingCoupon }}</span> do seu link entra assim que o pedido atingir o mínimo.
      </p>
    </form>
    <p v-if="error" :id="`${props.idPrefix}-error`" class="field-error" role="alert">{{ error }}</p>
  </div>
</template>
