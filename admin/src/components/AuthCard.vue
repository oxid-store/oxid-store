<script setup lang="ts">
import { AVAILABLE_LOCALES, currentLocale, setLocale, t } from '../lib/i18n'

defineProps<{ subtitle: string }>()
</script>

<template>
  <div class="ob-auth-wrap">
    <section class="card ob-auth-card enter">
      <div class="card__head">
        <span>{{ t('login.badge') }}</span>
        <div class="ob-row" style="gap: 6px">
          <button
            v-for="loc in AVAILABLE_LOCALES"
            :key="loc.code"
            type="button"
            class="tag"
            :class="{ 'tag--primary': currentLocale === loc.code }"
            style="cursor: pointer; background: transparent"
            :aria-pressed="currentLocale === loc.code"
            :aria-label="loc.label"
            :lang="loc.code"
            @click="setLocale(loc.code)"
          >
            {{ loc.short }}
          </button>
        </div>
      </div>

      <div class="ob-row" style="justify-content: space-between; margin-bottom: 28px">
        <div>
          <h1 class="display display--sm">OxidStore</h1>
          <p class="muted" style="margin: 8px 0 0; font-size: 14px">{{ subtitle }}</p>
        </div>
        <div class="hanko hanko--slam" lang="ja" aria-hidden="true">
          <span>間</span><span>禅</span><span>運</span><span>用</span>
        </div>
      </div>

      <slot />

      <div class="cross" style="margin-top: 28px" aria-hidden="true">+ + + + + +</div>
    </section>
  </div>
</template>
