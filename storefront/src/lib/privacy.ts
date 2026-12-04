import { computed, ref, watch } from 'vue'
import { api, storeSettings } from './api'

export interface TrackingScript {
  category: 'analytics' | 'marketing'
  src: string
  attributes: Record<string, string>
}

export interface LegalPage {
  slug: string
  title: string
  content: string
  updated_at: string
}

export interface Consent {
  analytics: boolean
  marketing: boolean
  /** Version of the privacy policy the visitor answered to */
  version: string
}

const CONSENT_KEY = 'oxidstore_consent'
const VISITOR_KEY = 'oxidstore_visitor'

function stored(): Consent | null {
  try {
    return JSON.parse(localStorage.getItem(CONSENT_KEY) || 'null')
  } catch {
    return null
  }
}

export const consent = ref<Consent | null>(stored())
export const preferencesOpen = ref(false)
const policyVersion = ref<string | null>(null)

/** The choice in force. A new privacy policy asks again. */
export const current = computed(() =>
  consent.value && consent.value.version === policyVersion.value ? consent.value : null,
)

export const needsChoice = computed(
  () => Boolean(storeSettings.value?.show_cookie_notice) && policyVersion.value !== null && !current.value,
)

export function legalPage(slug: string): Promise<LegalPage> {
  return api<LegalPage>(`/api/v1/storefront/pages/${slug}`)
}

export async function initPrivacy() {
  policyVersion.value = await legalPage('privacy').then(
    (page) => page.updated_at,
    () => '',
  )
}

function visitorId(): string {
  let id = localStorage.getItem(VISITOR_KEY)
  if (!id) {
    // `crypto.randomUUID` only exists on https and localhost.
    const bytes = crypto.getRandomValues(new Uint8Array(16))
    bytes[6] = (bytes[6]! & 0x0f) | 0x40
    bytes[8] = (bytes[8]! & 0x3f) | 0x80
    const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('')
    id = `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`
    localStorage.setItem(VISITOR_KEY, id)
  }
  return id
}

const loaded = new Map<string, TrackingScript['category']>()

function load(script: TrackingScript) {
  if (loaded.has(script.src)) return
  loaded.set(script.src, script.category)
  const tag = document.createElement('script')
  tag.src = script.src
  tag.async = true
  for (const [name, value] of Object.entries(script.attributes)) tag.setAttribute(name, value)
  document.head.appendChild(tag)

  // The Google tag also needs its queue started on the page.
  const url = new URL(script.src)
  const id = url.searchParams.get('id')
  if (url.hostname === 'www.googletagmanager.com' && url.pathname === '/gtag/js' && id) {
    const w = window as unknown as { dataLayer?: unknown[] }
    const queue = (w.dataLayer ??= [])
    const gtag = function () {
      // eslint-disable-next-line prefer-rest-params
      queue.push(arguments)
    } as (...args: unknown[]) => void
    gtag('js', new Date())
    gtag('config', id)
  }
}

watch([storeSettings, current], () => {
  const choice = current.value
  if (!choice) return
  for (const script of storeSettings.value?.tracking_scripts ?? []) {
    if (choice[script.category]) load(script)
  }
})

export function saveConsent(analytics: boolean, marketing: boolean) {
  const choice = { analytics, marketing, version: policyVersion.value ?? '' }
  localStorage.setItem(CONSENT_KEY, JSON.stringify(choice))
  const withdrawn = [...loaded.values()].some((category) => !choice[category])
  consent.value = choice
  preferencesOpen.value = false
  const saved = api('/api/v1/storefront/privacy/consent', {
    method: 'POST',
    body: JSON.stringify({ visitor_id: visitorId(), analytics, marketing }),
    keepalive: true,
  }).catch(() => {})
  // A script that already ran can only be removed by loading the page again.
  if (withdrawn) saved.then(() => window.location.reload())
}

/** Plain text of a legal page: paragraphs, `## ` headings and `- ` lists. */
export function textBlocks(content: string) {
  return content
    .split('\n\n')
    .map((block) => block.trim())
    .filter(Boolean)
    .map((block) => {
      if (block.startsWith('## ')) return { kind: 'heading' as const, lines: [block.slice(3)] }
      const lines = block.split('\n')
      if (lines.every((line) => line.startsWith('- '))) {
        return { kind: 'list' as const, lines: lines.map((line) => line.slice(2)) }
      }
      return { kind: 'text' as const, lines: [block] }
    })
}
