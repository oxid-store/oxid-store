<script setup lang="ts">
import { ref } from 'vue'
import { googleEnabled, startGoogleLogin } from '../lib/social'
import { notifyError } from '../lib/ui'

const props = withDefaults(defineProps<{ next?: string }>(), { next: '/' })
const busy = ref(false)

async function go() {
  busy.value = true
  try {
    await startGoogleLogin(props.next)
  } catch (err) {
    busy.value = false
    notifyError(err, 'Não foi possível abrir o Google', 'Use o e-mail e a senha, ou o código.')
  }
}
</script>

<template>
  <button v-if="googleEnabled()" type="button" class="btn btn--block" :disabled="busy" @click="go">
    <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
      <path fill="#4285F4" d="M22.5 12.2c0-.8-.1-1.5-.2-2.2H12v4.2h5.9a5 5 0 0 1-2.2 3.3v2.7h3.5c2.1-1.9 3.3-4.7 3.3-8z" />
      <path fill="#34A853" d="M12 23c3 0 5.4-1 7.2-2.7l-3.5-2.7c-1 .7-2.2 1-3.7 1-2.8 0-5.2-1.9-6-4.5H2.4v2.8A11 11 0 0 0 12 23z" />
      <path fill="#FBBC05" d="M6 14.1a6.6 6.6 0 0 1 0-4.2V7.1H2.4a11 11 0 0 0 0 9.8z" />
      <path fill="#EA4335" d="M12 5.4c1.6 0 3.1.6 4.2 1.7l3.1-3.1A11 11 0 0 0 2.4 7.1L6 9.9c.8-2.6 3.2-4.5 6-4.5z" />
    </svg>
    {{ busy ? 'Abrindo o Google...' : 'Entrar com o Google' }}
  </button>
</template>
