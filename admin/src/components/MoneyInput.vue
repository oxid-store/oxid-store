<script lang="ts">
/** Parse user text (pt-BR or en) into integer cents. `null` = empty, `undefined` = invalid. */
export function parseMoney(raw: string): number | null | undefined {
  let s = raw.replace(/[^\d.,-]/g, '')
  if (!s) return raw.trim() ? undefined : null
  if (s.includes('-')) return undefined
  const lastDot = s.lastIndexOf('.')
  const lastComma = s.lastIndexOf(',')
  let intPart = s
  let frac = ''
  const sep = Math.max(lastDot, lastComma)
  if (sep >= 0) {
    const sepChar = s[sep]
    const count = s.split(sepChar).length - 1
    const other = sepChar === '.' ? ',' : '.'
    const after = s.length - sep - 1
    const hasOther = s.includes(other)
    // Last separator is decimal when the other one is present, or it is unique with 1-2 digits after.
    const isDecimal = hasOther ? count === 1 : count === 1 && after !== 3
    if (isDecimal) {
      intPart = s.slice(0, sep)
      frac = s.slice(sep + 1)
    } else {
      // Thousands only: every separator must be followed by exactly 3 digits.
      const groups = s.split(/[.,]/)
      if (groups.slice(1).some((g) => g.length !== 3) || groups[0].length === 0) return undefined
      intPart = groups.join('')
    }
    if (isDecimal && (/[.,]/.test(intPart) ? !/^\d{1,3}([.,]\d{3})*$/.test(intPart) : false)) {
      return undefined
    }
  }
  intPart = intPart.replace(/[.,]/g, '')
  if (!/^\d*$/.test(intPart) || !/^\d*$/.test(frac) || frac.length > 2) return undefined
  if (!intPart && !frac) return undefined
  const cents = Number(intPart || '0') * 100 + Number((frac + '00').slice(0, 2))
  return Number.isSafeInteger(cents) ? cents : undefined
}
</script>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { currencySymbol, storeLocale } from '../lib/api'
import { t } from '../lib/i18n'

const props = defineProps<{
  modelValue: number | null
  id?: string
  required?: boolean
  disabled?: boolean
  placeholder?: string
  ariaLabel?: string
}>()

const emit = defineEmits<{
  (e: 'update:modelValue', value: number | null): void
  (e: 'invalid', value: boolean): void
}>()

function format(cents: number | null): string {
  if (cents === null || cents === undefined) return ''
  return (cents / 100).toLocaleString(storeLocale.value, {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })
}

const text = ref(format(props.modelValue))
const invalid = ref(false)
const errorId = computed(() => (props.id ? `${props.id}-err` : undefined))

watch(
  () => props.modelValue,
  (value) => {
    const parsed = parseMoney(text.value)
    if (parsed === undefined || parsed !== value) {
      text.value = format(value)
      setInvalid(false)
    }
  },
)

function setInvalid(value: boolean) {
  if (invalid.value !== value) {
    invalid.value = value
    emit('invalid', value)
  }
}

function onInput() {
  const parsed = parseMoney(text.value)
  if (parsed === undefined) {
    setInvalid(true)
    return
  }
  setInvalid(false)
  emit('update:modelValue', parsed)
}

function onBlur() {
  const parsed = parseMoney(text.value)
  if (parsed === undefined) {
    setInvalid(true)
    return
  }
  text.value = format(parsed)
}
</script>

<template>
  <div class="money">
    <div class="money__box">
      <span class="money__sym mono" aria-hidden="true">{{ currencySymbol() }}</span>
      <input
        :id="id"
        v-model="text"
        type="text"
        inputmode="decimal"
        autocomplete="off"
        class="field mono money__input"
        :class="{ 'field--error': invalid }"
        :required="required"
        :disabled="disabled"
        :placeholder="placeholder"
        :aria-label="ariaLabel"
        :aria-invalid="invalid"
        :aria-describedby="invalid ? errorId : undefined"
        @input="onInput"
        @blur="onBlur"
      />
    </div>
    <span v-if="invalid" :id="errorId" class="help help--error" role="alert">{{ t('money.invalid') }}</span>
  </div>
</template>

<style scoped>
.money { display: grid; gap: 6px; }
.money__box { position: relative; }
.money__sym { position: absolute; left: 14px; top: 50%; transform: translateY(-50%); color: var(--color-text-muted); font-size: 13px; pointer-events: none; }
.money__input { padding-left: 44px; }
</style>
