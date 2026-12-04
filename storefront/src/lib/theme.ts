import { ref } from 'vue'

/** Uma página própria do tema. Para criar outra, edite só o `public/theme.json`. */
export interface ThemePage {
  path: string
  title: string
  description?: string
  /** Parágrafos separados por linha em branco, `## ` para títulos e `- ` para listas. */
  content?: string
  layout?: 'text' | 'story' | 'faq' | 'contact'
  /** Mostra a página no menu do topo. */
  menu?: boolean
}

export const themePages = ref<ThemePage[]>([])

let loading: Promise<ThemePage[]> | null = null

export function loadThemePages(): Promise<ThemePage[]> {
  loading ??= fetch('/theme.json')
    .then((response) => (response.ok ? response.json() : {}))
    .then((theme: { pages?: ThemePage[] }) => {
      themePages.value = (theme.pages ?? []).filter((page) => page.path?.startsWith('/') && page.title)
      return themePages.value
    })
    .catch(() => {
      loading = null
      return []
    })
  return loading
}
