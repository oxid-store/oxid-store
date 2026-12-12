<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, type AdminReview, type ReviewPage, type StoreSettings } from '../lib/api'
import { formatDateTime, t } from '../lib/i18n'
import { confirmDialog } from '../lib/confirm'
import { pendingReviews } from '../composables/useReviewsInbox'
import { useFeedback } from '../composables/useFeedback'
import FeedbackBar from '../components/FeedbackBar.vue'
import PagerBar from '../components/PagerBar.vue'

const PER_PAGE = 20
const TABS = ['pending', 'approved', 'rejected', 'all'] as const

const tab = ref<(typeof TABS)[number]>('pending')
const page = ref(1)
const total = ref(0)
const items = ref<AdminReview[]>([])
const counts = ref({ pending: 0, approved: 0, rejected: 0 })
const enabled = ref(true)
const loading = ref(true)
const busy = ref(false)
const replies = ref<Record<string, string>>({})
const { error, feedback, showError, showSuccess, clear } = useFeedback()

let seq = 0
async function load() {
  const mine = ++seq
  loading.value = true
  try {
    const status = tab.value === 'all' ? '' : `status=${tab.value}&`
    const res = await apiRequest<ReviewPage>(`/api/v1/admin/reviews?${status}page=${page.value}&per_page=${PER_PAGE}`)
    if (mine !== seq) return
    items.value = res.items
    total.value = res.total
    counts.value = res.counts
    enabled.value = res.enabled
    pendingReviews.value = res.counts.pending
    for (const r of res.items) replies.value[r.id] ??= r.owner_reply ?? ''
  } catch (err) {
    if (mine === seq) showError(err)
  } finally {
    if (mine === seq) loading.value = false
  }
}

function selectTab(next: (typeof TABS)[number]) {
  tab.value = next
  page.value = 1
  clear()
  load()
}

function changePage(p: number) {
  page.value = p
  load()
}

async function run(action: () => Promise<unknown>, message: string) {
  busy.value = true
  clear()
  try {
    await action()
    showSuccess(message)
    await load()
  } catch (err) {
    showError(err)
  } finally {
    busy.value = false
  }
}

const moderate = (r: AdminReview, status: 'approved' | 'rejected') =>
  run(() => apiRequest(`/api/v1/admin/reviews/${r.id}/moderate`, { method: 'POST', body: JSON.stringify({ status }) }), t('reviews.saved'))

const saveReply = (r: AdminReview) =>
  run(
    () => apiRequest(`/api/v1/admin/reviews/${r.id}/reply`, { method: 'POST', body: JSON.stringify({ reply: replies.value[r.id] ?? '' }) }),
    t('reviews.saved'),
  )

async function remove(r: AdminReview) {
  if (!(await confirmDialog(t('reviews.deleteConfirm'), { tone: 'danger', confirmLabel: t('common.delete') }))) return
  await run(() => apiRequest(`/api/v1/admin/reviews/${r.id}`, { method: 'DELETE' }), t('reviews.deleted'))
}

async function setEnabled(value: boolean) {
  busy.value = true
  clear()
  try {
    await apiRequest<StoreSettings>('/api/v1/admin/settings', { method: 'PUT', body: JSON.stringify({ reviews_enabled: value }) })
    enabled.value = value
  } catch (err) {
    showError(err)
    await load()
  } finally {
    busy.value = false
  }
}

function stars(n: number) {
  return '★'.repeat(n) + '☆'.repeat(5 - n)
}

onMounted(load)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('reviews.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('nav.reviews') }}</h1>
      </div>
      <label class="reviews-toggle">
        <input type="checkbox" :checked="enabled" :disabled="busy" @change="setEnabled(($event.target as HTMLInputElement).checked)" />
        <span>
          <strong>{{ t('reviews.enable') }}</strong>
          <span class="muted reviews-toggle__hint">{{ t('reviews.enableHint') }}</span>
        </span>
      </label>
    </header>

    <FeedbackBar :error="error" :feedback="feedback" />

    <p v-if="!enabled" class="card muted" role="status" style="margin: 0; font-size: 14px">{{ t('reviews.disabledBanner') }}</p>

    <section class="card">
      <div class="tabs" role="tablist" style="margin-bottom: 16px">
        <button v-for="name in TABS" :key="name" type="button" role="tab" class="tab" :aria-selected="tab === name" @click="selectTab(name)">
          {{ t(`reviews.tab.${name}`) }}<template v-if="name !== 'all'"> ({{ counts[name] }})</template>
        </button>
      </div>

      <div v-if="loading && items.length === 0" class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
      <div v-else-if="items.length === 0" class="ob-ma"><span class="label">{{ t('reviews.empty') }}</span></div>

      <ul v-else class="reviews">
        <li v-for="r in items" :key="r.id" class="review" :class="{ 'review--pending': r.status === 'pending' }">
          <div class="review__head">
            <span class="review__stars" :aria-label="t('reviews.stars', { n: r.rating })">{{ stars(r.rating) }}</span>
            <span class="tag" :class="{ 'tag--primary': r.status === 'pending' }">{{ t(`reviews.status.${r.status}`) }}</span>
            <router-link :to="`/products/${r.product_id}`" class="review__product">{{ r.product_title }}</router-link>
            <span class="mono muted">{{ formatDateTime(r.created_at) }}</span>
          </div>
          <p class="muted review__who">{{ t('reviews.by', { name: r.customer_name }) }} · {{ r.customer_email }}</p>
          <strong v-if="r.title">{{ r.title }}</strong>
          <p class="review__body">{{ r.body }}</p>
          <div v-if="r.images.length" class="review__photos">
            <a v-for="img in r.images" :key="img.id" :href="img.url" target="_blank" rel="noopener">
              <img :src="img.url" :alt="t('reviews.photoAlt')" loading="lazy" />
            </a>
          </div>
          <div class="field-wrap">
            <label class="label" :for="`reply-${r.id}`">{{ t('reviews.replyLabel') }}</label>
            <textarea :id="`reply-${r.id}`" v-model="replies[r.id]" class="field" rows="2" maxlength="1000"></textarea>
          </div>
          <div class="review__actions">
            <button v-if="r.status !== 'approved'" type="button" class="btn btn--primary btn--sm" :disabled="busy" @click="moderate(r, 'approved')">{{ t('reviews.approve') }}</button>
            <button v-if="r.status !== 'rejected'" type="button" class="btn btn--sm" :disabled="busy" @click="moderate(r, 'rejected')">{{ t('reviews.reject') }}</button>
            <button type="button" class="btn btn--sm" :disabled="busy || (replies[r.id] ?? '') === (r.owner_reply ?? '')" @click="saveReply(r)">{{ t('reviews.saveReply') }}</button>
            <button type="button" class="btn btn--ghost btn--sm" :disabled="busy" @click="remove(r)">{{ t('common.delete') }}</button>
          </div>
        </li>
      </ul>

      <PagerBar :page="page" :per-page="PER_PAGE" :total="total" @update:page="changePage" />
    </section>
  </div>
</template>

<style scoped>
.reviews-toggle { display: flex; gap: 10px; align-items: flex-start; max-width: 360px; cursor: pointer; }
.reviews-toggle__hint { display: block; font-size: 12px; margin-top: 2px; }
.reviews { list-style: none; margin: 0; padding: 0; display: grid; gap: 12px; }
.review { border: 1px solid var(--color-hairline); border-radius: var(--radius-control); padding: 14px 16px; display: grid; gap: 8px; }
.review--pending { border-left: 3px solid var(--color-primary); background: var(--color-primary-soft); }
.review__head { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; }
.review__stars { color: var(--color-primary); letter-spacing: 2px; }
.review__product { font-weight: 600; }
.review__who { margin: 0; font-size: 12px; }
.review__body { margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; }
.review__photos { display: flex; flex-wrap: wrap; gap: 8px; }
.review__photos img { width: 96px; height: 96px; object-fit: cover; border: 1px solid var(--color-hairline); border-radius: var(--radius-control); display: block; }
.review__actions { display: flex; flex-wrap: wrap; gap: 8px; }
</style>
