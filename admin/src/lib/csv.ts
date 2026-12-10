import { apiRequest, storeLocale, type Paginated } from './api'

/** A value in cents, written as a number the spreadsheet can add up. */
export const money = (cents: number | null | undefined) => (cents == null ? null : { cents })

export type Cell = string | number | null | undefined | { cents: number }

/** Portuguese and Spanish spreadsheets expect `;` between columns and a decimal comma. */
function format(cell: Cell, comma: boolean): string {
  if (cell == null) return ''
  if (typeof cell === 'number') return String(cell)
  if (typeof cell === 'object') {
    const value = (cell.cents / 100).toFixed(2)
    return comma ? value.replace('.', ',') : value
  }
  // A text that starts like a formula would run when the file is opened (CSV injection).
  const text = /^[=+\-@\t\r]/.test(cell) ? `'${cell}` : cell
  return /[";,\n\r]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text
}

export function downloadCsv(name: string, header: string[], rows: Cell[][]) {
  const comma = /^(pt|es)/i.test(storeLocale.value)
  const lines = [header, ...rows].map((row) => row.map((cell) => format(cell, comma)).join(comma ? ';' : ','))
  // The byte order mark makes Excel read the accents.
  const blob = new Blob(['﻿' + lines.join('\r\n')], { type: 'text/csv;charset=utf-8' })
  const link = document.createElement('a')
  link.href = URL.createObjectURL(blob)
  link.download = `${name}-${new Date().toLocaleDateString('sv')}.csv`
  link.click()
  URL.revokeObjectURL(link.href)
}

/** Every page of a list, with the filters already in `query`. */
export async function fetchAll<T>(path: string, query: URLSearchParams): Promise<T[]> {
  const all: T[] = []
  const params = new URLSearchParams(query)
  params.set('per_page', '100')
  for (let page = 1; ; page++) {
    params.set('page', String(page))
    const res = await apiRequest<Paginated<T>>(`${path}?${params}`)
    all.push(...res.items)
    if (!res.items.length || all.length >= res.total) return all
  }
}
