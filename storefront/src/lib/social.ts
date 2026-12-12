import { api, saveCustomerAuth, storeSettings, type AuthResponse } from './api'

const BINDING_KEY = 'oxidstore_social_binding'
const NEXT_KEY = 'oxidstore_social_next'

/** The page of this theme that finishes the sign-in. It is on the store's own address. */
export const SOCIAL_RETURN_PATH = '/account'

/** Show the Google button only when the store lists it (on, with Client ID and Secret). */
export function googleEnabled(): boolean {
  return storeSettings.value?.social_logins?.includes('google') === true
}

/** 32 random bytes as base64url: 43 characters of A-Z a-z 0-9 - _. Never Math.random. */
export function makeBinding(): string {
  const bytes = new Uint8Array(32)
  crypto.getRandomValues(bytes)
  let text = ''
  for (const b of bytes) text += String.fromCharCode(b)
  return btoa(text).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
}

/** Ties the sign-in to this browser, then sends the customer to Google. `next` is where to go after. */
export async function startGoogleLogin(next = '/'): Promise<void> {
  const binding = makeBinding()
  sessionStorage.setItem(BINDING_KEY, binding)
  sessionStorage.setItem(NEXT_KEY, next)
  const returnTo = `${window.location.origin}${SOCIAL_RETURN_PATH}`
  const qs = new URLSearchParams({ binding, return_to: returnTo })
  try {
    const res = await api<{ authorization_url: string }>(`/api/v1/storefront/auth/google/start?${qs}`)
    window.location.assign(res.authorization_url)
  } catch (err) {
    sessionStorage.removeItem(BINDING_KEY)
    sessionStorage.removeItem(NEXT_KEY)
    throw err
  }
}

const ERROR_TEXT: Record<string, string> = {
  denied: 'Você cancelou a entrada com o Google. Tente de novo quando quiser.',
  email_not_verified: 'O Google não confirmou o seu e-mail. Entre com o e-mail e a senha, ou com o código.',
  login_failed: 'Não foi possível entrar com o Google. Tente de novo ou use outra forma de entrar.',
}

export type SocialResult =
  | { kind: 'none' }
  | { kind: 'ok'; next: string }
  | { kind: 'error'; message: string }

/**
 * Call it on the return page. Reads `login_code` or `social_login_error`, removes them from the
 * address bar at once, trades the code (with the binding kept in sessionStorage) for the session
 * and clears the binding.
 */
export async function finishSocialLogin(): Promise<SocialResult> {
  const url = new URL(window.location.href)
  const code = url.searchParams.get('login_code')
  const failure = url.searchParams.get('social_login_error')
  if (!code && !failure) return { kind: 'none' }
  url.searchParams.delete('login_code')
  url.searchParams.delete('social_login_error')
  window.history.replaceState(window.history.state, '', `${url.pathname}${url.search}${url.hash}`)

  const binding = sessionStorage.getItem(BINDING_KEY)
  const next = sessionStorage.getItem(NEXT_KEY) || '/'
  sessionStorage.removeItem(NEXT_KEY)
  if (failure) {
    sessionStorage.removeItem(BINDING_KEY)
    return { kind: 'error', message: ERROR_TEXT[failure] ?? ERROR_TEXT.login_failed }
  }
  try {
    const res = await api<AuthResponse>('/api/v1/storefront/auth/exchange', {
      method: 'POST',
      body: JSON.stringify({ login_code: code, binding }),
    })
    await saveCustomerAuth(res)
    return { kind: 'ok', next: next.startsWith('/') && !next.startsWith('//') ? next : '/' }
  } catch {
    return { kind: 'error', message: ERROR_TEXT.login_failed }
  } finally {
    sessionStorage.removeItem(BINDING_KEY)
  }
}
