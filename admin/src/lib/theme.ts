const PRIMARY_KEY = 'oxidstore_ob_primary'
const ON_PRIMARY_KEY = 'oxidstore_ob_on_primary'

export interface AccentPreset {
  name: string
  hex: string
  onHex: string
}

export const ACCENT_PRESETS: AccentPreset[] = [
  { name: 'Hanko Red', hex: '#A31C1B', onHex: '#f3ece6' },
  { name: 'Amber', hex: '#F59E0B', onHex: '#171717' },
  { name: 'Acid', hex: '#D4FF00', onHex: '#171717' },
]

export function applyPrimaryAccent(hex: string, onHex: string) {
  document.documentElement.style.setProperty('--color-primary', hex)
  document.documentElement.style.setProperty('--color-on-primary', onHex)
  localStorage.setItem(PRIMARY_KEY, hex)
  localStorage.setItem(ON_PRIMARY_KEY, onHex)
}

export function initSavedAccent() {
  const hex = localStorage.getItem(PRIMARY_KEY)
  const onHex = localStorage.getItem(ON_PRIMARY_KEY)
  if (hex && onHex) {
    document.documentElement.style.setProperty('--color-primary', hex)
    document.documentElement.style.setProperty('--color-on-primary', onHex)
  }
}

export function currentPrimaryHex(): string {
  return localStorage.getItem(PRIMARY_KEY) || '#A31C1B'
}
