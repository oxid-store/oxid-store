// Favoritos e vistos recentemente ficam só neste navegador.
import { ref } from 'vue'

const FAVORITES_KEY = 'oxidstore_favorites'
const RECENT_KEY = 'oxidstore_recent'
const LIMIT = 48

function read(key: string): string[] {
  try {
    const list = JSON.parse(localStorage.getItem(key) ?? '[]')
    return Array.isArray(list) ? list.filter((item) => typeof item === 'string').slice(0, LIMIT) : []
  } catch {
    return []
  }
}

function write(key: string, list: string[]) {
  try {
    localStorage.setItem(key, JSON.stringify(list))
  } catch {
    // Navegação privada sem armazenamento: a lista vale só nesta visita.
  }
}

export const favorites = ref(read(FAVORITES_KEY))
export const recent = ref(read(RECENT_KEY))

export function toggleFavorite(slug: string) {
  favorites.value = favorites.value.includes(slug)
    ? favorites.value.filter((item) => item !== slug)
    : [slug, ...favorites.value].slice(0, LIMIT)
  write(FAVORITES_KEY, favorites.value)
}

export function rememberViewed(slug: string) {
  recent.value = [slug, ...recent.value.filter((item) => item !== slug)].slice(0, 12)
  write(RECENT_KEY, recent.value)
}
