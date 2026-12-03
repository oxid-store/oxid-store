<script setup lang="ts">
import MarkdownIt from 'markdown-it'
import { computed } from 'vue'

const props = defineProps<{ source: string }>()

// O texto vem de terceiros: HTML bruto fica escapado e imagens remotas não carregam.
const md = new MarkdownIt({ html: false, linkify: false }).disable('image')
md.renderer.rules.link_open = (tokens, idx, options, _env, self) => {
  tokens[idx].attrSet('target', '_blank')
  tokens[idx].attrSet('rel', 'noopener noreferrer')
  return self.renderToken(tokens, idx, options)
}

const html = computed(() => md.render(props.source))
</script>

<template>
  <div class="markdown" v-html="html"></div>
</template>

<style scoped>
.markdown { font-size: 14px; line-height: 1.6; overflow-wrap: anywhere; }
.markdown :deep(h1) { font-size: 22px; font-weight: 500; }
.markdown :deep(h2) { font-size: 18px; font-weight: 500; margin-top: 24px; }
.markdown :deep(pre) { overflow-x: auto; padding: 12px; background: var(--color-surface2); border: 1px solid var(--color-hairline); font-size: 12px; }
.markdown :deep(code) { font-size: 0.92em; }
.markdown :deep(table) { border-collapse: collapse; display: block; overflow-x: auto; }
.markdown :deep(th), .markdown :deep(td) { border: 1px solid var(--color-hairline); padding: 6px 10px; text-align: left; }
.markdown :deep(a) { color: var(--color-primary); }
</style>
