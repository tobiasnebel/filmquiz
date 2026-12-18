import { test, expect, type Page } from '@playwright/test'
import { mkdirSync } from 'node:fs'
import { resolve } from 'node:path'

const artifacts = resolve(import.meta.dirname, '../../artifacts')
mkdirSync(artifacts, { recursive: true })
const sample = (categories = 1, levels = 4) => ({
  title: 'Filmwissen für alle',
  categories: Array.from({ length: categories }, (_, c) => ({
    title: `Kategorie ${c + 1}`,
    questions: Array.from({ length: levels }, (_, q) => ({ question: `Frage ${c + 1}/${q + 1}?`, answer: `Antwort ${c + 1}/${q + 1}`, link: 'https://example.com/nachweis', hint_link: null })),
  })),
})

async function mockEditor(page: Page, initialSource?: string) {
  const saved: string[] = []
  let templates = initialSource === undefined ? [] : [{ id: 'template', title: 'Filmwissen für alle', source: initialSource, valid: true }]
  await page.route('**/api/**', async route => {
    const path = new URL(route.request().url()).pathname
    const method = route.request().method()
    if (path === '/api/me') return route.fulfill({ json: { username: 'Vorschau' } })
    if (path === '/api/games/active') return route.fulfill({ json: null })
    if (path === '/api/templates' && method === 'GET') return route.fulfill({ json: templates })
    if (path === '/api/templates/validate') return route.fulfill({ json: { valid: true } })
    if ((path === '/api/templates' && method === 'POST') || (path === '/api/templates/template' && method === 'PUT')) {
      const { source } = route.request().postDataJSON()
      saved.push(source)
      const template = { id: 'template', title: JSON.parse(source).title, source, valid: true }
      templates = [template]
      return route.fulfill({ json: template })
    }
    return route.fulfill({ status: 404, json: { error: 'not_found' } })
  })
  await page.goto('/')
  await expect(page.getByRole('heading', { name: 'Deine Quizze' })).toBeVisible()
  return saved
}

test('form generates JSON, both editors stay in sync and save one payload', async ({ page }) => {
  const saved = await mockEditor(page)
  await page.getByRole('button', { name: 'Neues Quiz', exact: true }).click()
  await expect(page.getByRole('tab', { name: 'Formular' })).toHaveAttribute('aria-selected', 'true')
  await page.getByLabel('Quiztitel', { exact: true }).fill('Kino mit „Zitaten“')
  await page.getByRole('combobox', { name: 'Schwierigkeitsstufen', exact: true }).selectOption('2')
  await page.getByLabel('Kategorie 1', { exact: true }).fill('Klassiker')
  let category = page.locator('.category-editor').nth(0)
  await category.getByLabel('Fragetext', { exact: true }).nth(0).fill('Eine Frage mit "Anführungszeichen"\nund Zeilenumbruch?')
  await category.getByLabel('Antworttext', { exact: true }).nth(0).fill('Die Antwort')
  await category.getByLabel('Nachweislink (optional)', { exact: true }).nth(0).fill('https://example.com/beweis')
  await category.getByLabel('Hinweislink (optional)', { exact: true }).nth(0).fill('https://example.com/hinweis')
  await category.locator('summary').nth(1).click()
  await category.getByLabel('Fragetext', { exact: true }).nth(1).fill('Zweite Frage?')
  await category.getByLabel('Antworttext', { exact: true }).nth(1).fill('Zweite Antwort')
  await page.getByRole('button', { name: 'Kategorie hinzufügen' }).click()
  await page.getByLabel('Kategorie 2', { exact: true }).fill('Animation')
  category = page.locator('.category-editor').nth(1)
  for (let q = 0; q < 2; q++) {
    await category.locator('summary').nth(q).click()
    await category.getByLabel('Fragetext', { exact: true }).nth(q).fill(`Animationsfrage ${q + 1}?`)
    await category.getByLabel('Antworttext', { exact: true }).nth(q).fill(`Animationsantwort ${q + 1}`)
  }
  await page.getByRole('tab', { name: 'JSON', exact: true }).click()
  const generated = JSON.parse(await page.getByLabel('Quizvorlage · JSON').inputValue())
  expect(generated.title).toBe('Kino mit „Zitaten“')
  expect(generated.categories.map((item: { questions: unknown[] }) => item.questions.length)).toEqual([2, 2])
  expect(generated.categories[0].questions[0]).toEqual({ question: 'Eine Frage mit "Anführungszeichen"\nund Zeilenumbruch?', answer: 'Die Antwort', link: 'https://example.com/beweis', hint_link: 'https://example.com/hinweis' })
  generated.title = 'Im JSON geändert'
  await page.getByLabel('Quizvorlage · JSON').fill(JSON.stringify(generated))
  await page.getByRole('tab', { name: 'Formular', exact: true }).click()
  await expect(page.getByLabel('Quiztitel', { exact: true })).toHaveValue('Im JSON geändert')
  await expect(page.getByLabel('Hinweislink (optional)', { exact: true }).first()).toHaveValue('https://example.com/hinweis')
  await page.screenshot({ path: resolve(artifacts, 'quiz-form-editor.png'), fullPage: true })
  await page.getByRole('button', { name: 'Speichern', exact: true }).click()
  await expect(page.getByRole('dialog')).toHaveCount(0)
  expect(saved).toHaveLength(1)
  expect(JSON.parse(saved[0])).toEqual(generated)
})

test('overfull examples can be repaired and deleting content needs confirmation', async ({ page }) => {
  const original = sample(7, 6)
  const saved = await mockEditor(page, JSON.stringify(original))
  await page.getByRole('button', { name: 'Bearbeiten: Filmwissen für alle', exact: true }).click()
  await expect(page.locator('.category-editor')).toHaveCount(7)
  await expect(page.getByRole('button', { name: 'Kategorie hinzufügen' })).toBeDisabled()
  await page.getByRole('button', { name: 'Kategorie 7 entfernen', exact: true }).click()
  await page.getByRole('button', { name: 'Abbrechen', exact: true }).click()
  await expect(page.locator('.category-editor')).toHaveCount(7)
  await page.getByRole('button', { name: 'Kategorie 7 entfernen', exact: true }).click()
  await page.getByRole('button', { name: 'Inhalte entfernen', exact: true }).click()
  await expect(page.locator('.category-editor')).toHaveCount(6)
  await page.getByRole('combobox', { name: 'Schwierigkeitsstufen', exact: true }).selectOption('4')
  await page.getByRole('button', { name: 'Abbrechen', exact: true }).click()
  await expect(page.getByRole('combobox', { name: 'Schwierigkeitsstufen', exact: true })).toHaveValue('6')
  await page.getByRole('combobox', { name: 'Schwierigkeitsstufen', exact: true }).selectOption('4')
  await page.getByRole('button', { name: 'Inhalte entfernen', exact: true }).click()
  await page.getByRole('tab', { name: 'JSON', exact: true }).click()
  const changed = JSON.parse(await page.getByLabel('Quizvorlage · JSON').inputValue())
  expect(changed.categories).toHaveLength(6)
  expect(changed.categories.every((item: { questions: unknown[] }) => item.questions.length === 4)).toBe(true)
  expect(saved).toHaveLength(0)
  expect(original.categories).toHaveLength(7)
  expect(changed.categories[0].questions[0]).toEqual(original.categories[0].questions[0])
})

test('invalid or unknown JSON stays untouched until it can be represented safely', async ({ page }) => {
  await mockEditor(page, '{"title":"Unvollständig",')
  await page.getByRole('button', { name: 'Bearbeiten: Filmwissen für alle', exact: true }).click()
  await expect(page.getByRole('tab', { name: 'JSON', exact: true })).toHaveAttribute('aria-selected', 'true')
  await expect(page.getByRole('tab', { name: 'Formular', exact: true })).toBeDisabled()
  await expect(page.getByLabel('Quizvorlage · JSON')).toHaveValue('{"title":"Unvollständig",')
  const unknown = { ...sample(), customField: 'Nicht verwerfen' }
  await page.getByLabel('Quizvorlage · JSON').fill(JSON.stringify(unknown))
  await expect(page.getByRole('tab', { name: 'Formular', exact: true })).toBeDisabled()
  await expect(page.getByLabel('Quizvorlage · JSON')).toHaveValue(JSON.stringify(unknown))
  await page.getByLabel('Quizvorlage · JSON').fill(JSON.stringify(sample(1, 1)))
  await page.getByRole('tab', { name: 'Formular', exact: true }).click()
  await expect(page.getByRole('combobox', { name: 'Schwierigkeitsstufen', exact: true })).toHaveValue('1')
  await expect(page.locator('.question-editor')).toHaveCount(1)
  await page.setViewportSize({ width: 390, height: 844 })
  await page.screenshot({ path: resolve(artifacts, 'quiz-form-mobile.png'), fullPage: true })
  await expect(page.locator('body')).toHaveJSProperty('scrollWidth', 390)
})

test('public buzzer shows team name and public cheatsheet reveals all answers once', async ({ page }) => {
  const fixture = sample(2, 6)
  let meRequests = 0
  await page.route('**/api/**', route => {
    const path = new URL(route.request().url()).pathname
    if (path === '/api/me') meRequests++
    if (path.includes('/buzzer/')) return route.fulfill({ json: { exists: true, name: 'Die Filmfüchse' } })
    if (path.endsWith('/answers')) return route.fulfill({ json: { ...fixture, categories: fixture.categories.map(category => ({ ...category, questions: category.questions.map((question, i) => ({ ...question, points: (i + 1) * 100 })) })) } })
    if (path.includes('/moderator/')) return route.fulfill({ json: { title: fixture.title } })
    return route.fulfill({ status: 404, json: { error: 'not_found' } })
  })
  await page.goto('/buzzer/00000000-0000-4000-8000-000000000001')
  await expect(page.getByRole('heading', { name: 'Die Filmfüchse' })).toBeVisible()
  await page.goto('/moderator/00000000-0000-4000-8000-000000000002')
  await expect(page.getByText('Antwort 1/1', { exact: true })).toHaveCount(0)
  await page.getByRole('button', { name: 'Alle Antworten anzeigen', exact: true }).click()
  await expect(page.locator('.cheatsheet-answer')).toHaveCount(12)
  expect(meRequests).toBe(0)
  await page.setViewportSize({ width: 390, height: 844 })
  await page.screenshot({ path: resolve(artifacts, 'cheatsheet-mobile.png'), fullPage: true })
})

test('discard cancellation does not call API and menu collapse survives reload', async ({ page }) => {
  const quiz = sample(1, 6)
  let state = { id: 'game', quiz, teams: [], done: [Array(6).fill(false)], outcomes: [Array(6).fill(null)], active: { category: 0, level: 5 }, round_id: 'round', phase: 'open', winner: null, finished: false, revision: 1 }
  const actions: unknown[] = []
  await page.route('**/api/**', async route => {
    const path = new URL(route.request().url()).pathname
    if (path === '/api/me') return route.fulfill({ json: { username: 'Vorschau' } })
    if (path === '/api/templates') return route.fulfill({ json: [] })
    if (path === '/api/games/active') return route.fulfill({ json: state })
    if (path.endsWith('/buzzer-state')) return route.fulfill({ json: { round_id: state.round_id, phase: state.phase, team: null, revision: state.revision } })
    if (path.endsWith('/actions')) {
      actions.push(route.request().postDataJSON())
      state = { ...state, phase: 'revealed', done: [[false,false,false,false,false,true]], revision: 2 }
      return route.fulfill({ json: state })
    }
    return route.fulfill({ status: 404, json: { error: 'not_found' } })
  })
  await page.goto('/')
  await page.getByRole('button', { name: 'Menü ausblenden', exact: true }).click()
  await expect(page.locator('.sidebar')).not.toBeVisible()
  await page.reload()
  await expect(page.getByRole('button', { name: 'Menü einblenden', exact: true })).toBeVisible()
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await page.getByRole('button', { name: 'Frage unbeantwortet', exact: true }).click()
  await page.getByRole('button', { name: 'Abbrechen', exact: true }).click()
  expect(actions).toHaveLength(0)
  await page.getByRole('button', { name: 'Frage unbeantwortet', exact: true }).click()
  await page.screenshot({ path: resolve(artifacts, 'discard-confirmation.png'), fullPage: true })
  await page.getByRole('button', { name: 'Unbeantwortet abschließen', exact: true }).click()
  await expect(page.getByText('Antwort 1/6', { exact: true })).toBeVisible()
  expect(actions).toEqual([{ action: 'discard', round_id: 'round' }])
})

test('completed tile previews are read-only and moderator QR works inside buzzer dialog', async ({ page }) => {
  const team = { id: 'team', token: 'team-token', name: 'Filmfüchse', color: '#f69a64', score: -100 }
  const quiz = sample(1, 6)
  let state = { id: 'game', quiz, teams: [team], done: [[true,true,false,false,false,false]], outcomes: [['correct','unanswered',null,null,null,null]], active: null as null | { category: number; level: number }, round_id: 'round', phase: 'closed', winner: null as string | null, finished: false, revision: 1 }
  const writes: string[] = []
  await page.route('**/api/**', route => {
    const path = new URL(route.request().url()).pathname
    if (route.request().method() !== 'GET') writes.push(path)
    if (path === '/api/me') return route.fulfill({ json: { username: 'Vorschau' } })
    if (path === '/api/templates') return route.fulfill({ json: [] })
    if (path === '/api/games/active') return route.fulfill({ json: state })
    if (path.includes('/answers/0/')) return route.fulfill({ json: { category: 'Kategorie 1', points: 100, answer: 'Die angefragte Antwort', link: 'https://example.com/nachweis' } })
    if (path.endsWith('/moderator-link')) return route.fulfill({ json: { token: '00000000-0000-4000-8000-000000000002' } })
    if (path.endsWith('/buzzer-state')) return route.fulfill({ json: { round_id: state.round_id, phase: state.phase, team, revision: state.revision } })
    return route.fulfill({ status: 404, json: { error: 'not_found' } })
  })
  await page.goto('/')
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await expect(page.locator('.question-tile')).toHaveCount(6)
  await expect(page.locator('.tile-correct')).toHaveCount(1)
  await expect(page.locator('.tile-unanswered')).toHaveCount(1)
  await expect(page.getByRole('button', { name: /^Antwort ansehen:/ })).toHaveCount(2)
  await page.getByRole('button', { name: 'Antwort ansehen: Kategorie 1, 100 Punkte', exact: true }).click()
  await expect(page.getByRole('dialog').getByText('Die angefragte Antwort')).toBeVisible()
  await expect(page.getByRole('dialog').getByRole('link', { name: 'Nachweis ansehen' })).toHaveAttribute('href', 'https://example.com/nachweis')
  await page.getByRole('button', { name: 'Schließen', exact: true }).click()
  expect(writes).toEqual([])
  await page.getByRole('button', { name: 'Menü ausblenden', exact: true }).click()
  await page.screenshot({ path: resolve(artifacts, 'board-completed-previews.png'), fullPage: true })
  state = { ...state, active: { category: 0, level: 2 }, phase: 'buzzed', winner: team.id }
  await page.reload()
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await page.getByRole('dialog', { name: 'FRAGE', exact: true }).getByRole('button', { name: 'Moderator-Cheatsheet', exact: true }).click()
  await expect(page.getByRole('dialog', { name: 'Moderator-Cheatsheet', exact: true }).getByRole('img')).toBeVisible()
  await expect(page.getByRole('link', { name: 'Cheatsheet öffnen', exact: true })).toHaveAttribute('href', /\/moderator\/00000000-0000-4000-8000-000000000002$/)
  await page.getByRole('button', { name: 'Schließen', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Filmfüchse war zuerst!' })).toBeVisible()
  expect(writes).toEqual([])
})
