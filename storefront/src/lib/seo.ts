import { storeSettings } from './api'

const MARK = 'data-theme-rating'

/** The tab title: "Page · Store". Used on client-side navigation; the core writes it for crawlers. */
export function setPageTitle(page?: string | null) {
  const store = storeSettings.value?.store_name
  document.title = page ? (store ? `${page} · ${store}` : page) : store ? `${store} · Loja` : 'Loja'
}

export interface LdReview {
  author: string
  rating: number
  body: string
}

/**
 * Adds `aggregateRating` (and the visible approved reviews) to the product's JSON-LD, only when
 * there is at least one approved review. If the core already wrote a `Product` block for this page it
 * is extended, otherwise a small one is added. Returns a function that puts everything back.
 */
export function applyProductRatingLd(
  product: { title: string; slug: string },
  average: number | null | undefined,
  count: number | undefined,
  reviews: LdReview[] = [],
): () => void {
  if (average == null || !count || count < 1) return () => {}
  const rating = {
    '@type': 'AggregateRating',
    ratingValue: Number(average.toFixed(2)),
    reviewCount: count,
  }
  const review = reviews.map((r) => ({
    '@type': 'Review',
    author: { '@type': 'Person', name: r.author },
    reviewRating: { '@type': 'Rating', ratingValue: r.rating },
    reviewBody: r.body,
  }))

  const scripts = Array.from(document.querySelectorAll<HTMLScriptElement>('script[type="application/ld+json"]'))
  for (const script of scripts) {
    try {
      const data = JSON.parse(script.textContent || '{}')
      if (data && data['@type'] === 'Product' && data.name === product.title) {
        const original = script.textContent
        data.aggregateRating = rating
        if (review.length) data.review = review
        script.textContent = JSON.stringify(data)
        return () => {
          script.textContent = original
        }
      }
    } catch {
      // not ours to parse
    }
  }

  const own = document.createElement('script')
  own.type = 'application/ld+json'
  own.setAttribute(MARK, '')
  own.textContent = JSON.stringify({
    '@context': 'https://schema.org',
    '@type': 'Product',
    name: product.title,
    url: `${window.location.origin}/p/${product.slug}`,
    aggregateRating: rating,
    ...(review.length ? { review } : {}),
  })
  document.head.appendChild(own)
  return () => own.remove()
}
