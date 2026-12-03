<script setup lang="ts">
import { t } from '../lib/i18n'

defineProps<{ error?: string; feedback?: string }>()
</script>

<template>
  <div v-if="error" class="toast" role="alert">
    <span class="toast__key">{{ t('common.error') }}</span>
    <span>{{ error }}</span>
  </div>
  <div v-if="feedback" class="toast" role="status">
    <span class="toast__key">{{ t('common.sync') }}</span>
    <span>{{ feedback }}</span>
  </div>
</template>
