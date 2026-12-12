<script setup lang="ts">
import { computed, onBeforeUnmount, reactive, ref } from 'vue'
import {
  BODY_MAX,
  BODY_MIN,
  MAX_PHOTOS,
  TITLE_MAX,
  createReview,
  deleteReviewImage,
  photoProblem,
  reviewErrorText,
  updateReview,
  uploadReviewImage,
  type OwnReview,
} from '../../lib/reviews'

// Create or edit one review. Stars, title (optional), text of 10 to 2000 characters and up to
// 3 photos that are checked here (type and size) before they are sent. Plain text only.
const props = defineProps<{ slug: string; review?: OwnReview | null }>()
const emit = defineEmits<{ saved: [review: OwnReview]; cancel: [] }>()

const form = reactive({
  rating: props.review?.rating ?? 0,
  title: props.review?.title ?? '',
  body: props.review?.body ?? '',
})
const touched = reactive({ rating: false, body: false })
const kept = ref(props.review?.images ?? [])
const removed = ref<string[]>([])
const added = ref<{ file: File; url: string }[]>([])
const photoNotes = ref<string[]>([])
const busy = ref(false)
const error = ref('')
const fileInput = ref<HTMLInputElement | null>(null)

const photoCount = computed(() => kept.value.length + added.value.length)
const bodyLength = computed(() => form.body.trim().length)
const errors = computed(() => ({
  rating: form.rating < 1 ? 'Escolha de 1 a 5 estrelas.' : '',
  body:
    bodyLength.value < BODY_MIN
      ? `Escreva pelo menos ${BODY_MIN} caracteres (faltam ${BODY_MIN - bodyLength.value}).`
      : bodyLength.value > BODY_MAX
        ? `O texto passa de ${BODY_MAX} caracteres.`
        : '',
}))
const valid = computed(() => !errors.value.rating && !errors.value.body)

function pickPhotos(event: Event) {
  const input = event.target as HTMLInputElement
  const notes: string[] = []
  for (const file of Array.from(input.files ?? [])) {
    if (photoCount.value >= MAX_PHOTOS) {
      notes.push(`Limite de ${MAX_PHOTOS} fotos por avaliação.`)
      break
    }
    const problem = photoProblem(file)
    if (problem) notes.push(problem)
    else added.value.push({ file, url: URL.createObjectURL(file) })
  }
  photoNotes.value = notes
  input.value = ''
}

function dropAdded(index: number) {
  const [gone] = added.value.splice(index, 1)
  if (gone) URL.revokeObjectURL(gone.url)
  photoNotes.value = []
}

function dropKept(id: string) {
  removed.value.push(id)
  kept.value = kept.value.filter((i) => i.id !== id)
  photoNotes.value = []
}

onBeforeUnmount(() => added.value.forEach((p) => URL.revokeObjectURL(p.url)))

async function submit() {
  touched.rating = touched.body = true
  if (!valid.value || busy.value) return
  busy.value = true
  error.value = ''
  const input = { rating: form.rating, title: form.title.trim() || undefined, body: form.body.trim() }
  let saved: OwnReview
  try {
    saved = props.review ? await updateReview(props.review.id, { ...input, title: form.title.trim() }) : await createReview(props.slug, input)
  } catch (err) {
    error.value = reviewErrorText(err)
    busy.value = false
    return
  }
  // The review exists; photos go one by one and a failure leaves the others in place.
  const failed: string[] = []
  for (const id of removed.value) {
    try {
      saved = await deleteReviewImage(saved.id, id)
    } catch {
      failed.push('Não foi possível remover uma foto.')
    }
  }
  for (const photo of added.value) {
    try {
      saved = await uploadReviewImage(saved.id, photo.file)
    } catch (err) {
      failed.push(`${photo.file.name}: ${reviewErrorText(err)}`)
    }
  }
  busy.value = false
  if (failed.length) {
    photoNotes.value = failed
    error.value = 'A avaliação foi salva, mas algumas fotos não subiram. Você pode editar e tentar de novo.'
  }
  emit('saved', saved)
}
</script>

<template>
  <form class="space-y-5" novalidate @submit.prevent="submit">
    <fieldset>
      <legend class="field-label">Sua nota</legend>
      <div class="flex items-center gap-1" role="radiogroup" aria-label="Nota de 1 a 5 estrelas">
        <label
          v-for="n in 5"
          :key="n"
          class="relative cursor-pointer p-1"
          :class="form.rating >= n ? 'text-stone-900' : 'text-stone-300'"
        >
          <input
            v-model.number="form.rating"
            type="radio"
            name="rating"
            :value="n"
            class="peer absolute inset-0 opacity-0 cursor-pointer"
            :aria-label="`${n} ${n === 1 ? 'estrela' : 'estrelas'}`"
            @change="touched.rating = true"
          />
          <svg width="30" height="30" viewBox="0 0 24 24" fill="currentColor" class="peer-focus-visible:outline-2 peer-focus-visible:outline peer-focus-visible:outline-red-400" aria-hidden="true">
            <path d="M12 2.5l2.9 6.1 6.6.8-4.9 4.6 1.3 6.6L12 17.3 6.1 20.6l1.3-6.6L2.5 9.4l6.6-.8z" />
          </svg>
        </label>
        <span class="ml-2 font-mono text-sm text-stone-600" aria-live="polite">{{ form.rating ? `${form.rating}/5` : '' }}</span>
      </div>
      <p v-if="touched.rating && errors.rating" class="field-error" role="alert">{{ errors.rating }}</p>
    </fieldset>

    <div>
      <label class="field-label" for="review-title">Título (opcional)</label>
      <input id="review-title" v-model="form.title" class="field" :maxlength="TITLE_MAX" autocomplete="off" placeholder="Resuma em poucas palavras" />
    </div>

    <div>
      <label class="field-label" for="review-body">Sua avaliação</label>
      <textarea
        id="review-body"
        v-model="form.body"
        rows="5"
        class="field"
        :class="touched.body && errors.body ? 'field--error' : ''"
        :aria-invalid="touched.body && !!errors.body"
        aria-describedby="review-body-help"
        placeholder="Conte como foi usar o produto."
        @blur="touched.body = true"
      />
      <div id="review-body-help" class="flex justify-between gap-3">
        <p v-if="touched.body && errors.body" class="field-error" role="alert">{{ errors.body }}</p>
        <p v-else class="field-help">Texto simples, de {{ BODY_MIN }} a {{ BODY_MAX }} caracteres.</p>
        <p class="field-help font-mono tabular-nums shrink-0">{{ bodyLength }}/{{ BODY_MAX }}</p>
      </div>
    </div>

    <div>
      <span class="field-label">Fotos (opcional, até {{ MAX_PHOTOS }})</span>
      <ul v-if="photoCount" class="flex flex-wrap gap-3 mb-3">
        <li v-for="img in kept" :key="img.id" class="relative w-24 h-24">
          <img :src="img.url" alt="Foto já enviada" class="w-full h-full object-cover rounded border border-stone-200" />
          <button type="button" class="absolute -top-2 -right-2 w-7 h-7 rounded bg-stone-900 text-white text-sm cursor-pointer" aria-label="Remover foto" @click="dropKept(img.id)">×</button>
        </li>
        <li v-for="(p, i) in added" :key="p.url" class="relative w-24 h-24">
          <img :src="p.url" :alt="`Prévia da foto ${i + 1}`" class="w-full h-full object-cover rounded border border-stone-200" />
          <button type="button" class="absolute -top-2 -right-2 w-7 h-7 rounded bg-stone-900 text-white text-sm cursor-pointer" aria-label="Remover foto" @click="dropAdded(i)">×</button>
        </li>
      </ul>
      <input ref="fileInput" type="file" class="sr-only" accept="image/jpeg,image/png,image/webp,image/gif" multiple :disabled="photoCount >= MAX_PHOTOS" aria-describedby="review-photo-help" @change="pickPhotos" />
      <button type="button" class="btn btn--sm" :disabled="photoCount >= MAX_PHOTOS" @click="fileInput?.click()">
        Adicionar fotos ({{ photoCount }}/{{ MAX_PHOTOS }})
      </button>
      <p id="review-photo-help" class="field-help">JPEG, PNG, WebP ou GIF, até 5 MB cada.</p>
      <ul v-if="photoNotes.length" class="mt-2 space-y-1" role="alert">
        <li v-for="note in photoNotes" :key="note" class="field-error">{{ note }}</li>
      </ul>
    </div>

    <p v-if="error" class="field-error" role="alert">{{ error }}</p>

    <div class="flex flex-wrap gap-3">
      <button type="submit" class="btn btn--primary" :disabled="busy">
        {{ busy ? 'Enviando...' : review ? 'Salvar alterações' : 'Enviar avaliação' }}
      </button>
      <button v-if="review" type="button" class="btn" :disabled="busy" @click="emit('cancel')">Cancelar</button>
    </div>
    <p class="field-help">
      {{ review ? 'Ao salvar, a avaliação volta para a aprovação da loja.' : 'A avaliação aparece depois que a loja aprovar.' }}
    </p>
  </form>
</template>
