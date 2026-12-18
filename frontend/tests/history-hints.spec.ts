import { test, expect } from '@playwright/test'

test('history remains available across visits and shows ties, duplicate names and negative scores', async ({ page }) => {
  const entries = [{ id: 'result', quiz_title: 'Ein Filmabend', finished_at: '2026-12-15T20:30:00Z',
    teams: [{ name: 'Filmfans', score: -200 }, { name: 'Filmfans', score: 400 }, { name: 'Kinofüchse', score: 400 }] }]
  let reads = 0
  await page.route('**/api/**', route => {
    const path = new URL(route.request().url()).pathname
    if (path === '/api/me') return route.fulfill({ json: { username: 'Alice' } })
    if (path === '/api/templates') return route.fulfill({ json: [] })
    if (path === '/api/games/active') return route.fulfill({ json: null })
    if (path === '/api/games/history') { reads++; return route.fulfill({ json: entries }) }
    return route.fulfill({ status: 404, json: { error: 'not_found' } })
  })
  await page.goto('/')
  await page.getByRole('button', { name: 'Spielhistorie', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Ein Filmabend', exact: true })).toBeVisible()
  await expect(page.locator('.history-card time')).toHaveAttribute('datetime', entries[0].finished_at)
  const rows = page.locator('.history-card li')
  await expect(rows).toHaveCount(3)
  await expect(rows.nth(0)).toContainText('400 Punkte')
  await expect(rows.nth(0).locator('.rank-number')).toHaveText('01')
  await expect(rows.nth(1).locator('.rank-number')).toHaveText('01')
  await expect(rows.nth(2)).toContainText('-200 Punkte')
  await expect(rows.nth(2).locator('.rank-number')).toHaveText('03')
  await page.getByRole('button', { name: /^Quizbibliothek/ }).click()
  await page.setViewportSize({ width: 390, height: 844 })
  await page.getByRole('button', { name: 'Spielhistorie', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Ein Filmabend', exact: true })).toBeVisible()
  expect(reads).toBe(2)
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true)
  await page.screenshot({ path: '../artifacts/history-mobile.png', fullPage: true })
})

test('history failures can be retried and are distinct from an empty history', async ({ page }) => {
  let fail = true
  await page.route('**/api/**', route => {
    const path = new URL(route.request().url()).pathname
    if (path === '/api/me') return route.fulfill({ json: { username: 'Alice' } })
    if (path === '/api/templates') return route.fulfill({ json: [] })
    if (path === '/api/games/active') return route.fulfill({ json: null })
    if (path === '/api/games/history') return fail
      ? route.fulfill({ status: 500, json: { error: 'server_error' } }) : route.fulfill({ json: [] })
    return route.fulfill({ status: 404, json: { error: 'not_found' } })
  })
  await page.goto('/')
  await page.getByRole('button', { name: 'Spielhistorie', exact: true }).click()
  await expect(page.getByText('Die Spielhistorie konnte nicht geladen werden. Bitte versuche es erneut.')).toBeVisible()
  await expect(page.getByText('Du hast noch keine abgeschlossenen Spiele.')).toHaveCount(0)
  fail = false
  await page.getByRole('button', { name: 'Aktualisieren', exact: true }).click()
  await expect(page.getByText('Du hast noch keine abgeschlossenen Spiele.')).toBeVisible()
  await expect(page.getByRole('alert')).toHaveCount(0)
})

test('an expired session and a new login do not retain another account history', async ({ page }) => {
  let expired = false
  let username = 'Alice'
  await page.route('**/api/**', route => {
    const path = new URL(route.request().url()).pathname
    if (path === '/api/me') return route.fulfill({ json: { username } })
    if (path === '/api/login') { username = 'Bob'; expired = false; return route.fulfill({ json: { username } }) }
    if (path === '/api/templates') return route.fulfill({ json: [] })
    if (path === '/api/games/active') return route.fulfill({ json: null })
    if (path === '/api/games/history') {
      if (expired) return route.fulfill({ status: 401, json: { error: 'unauthorized' } })
      return route.fulfill({ json: username === 'Alice'
        ? [{ id: 'alice-result', quiz_title: 'Nur für Alice', finished_at: '2026-12-15T20:30:00Z', teams: [{ name: 'Team Alice', score: 100 }] }] : [] })
    }
    return route.fulfill({ status: 404, json: { error: 'not_found' } })
  })
  await page.goto('/')
  await page.getByRole('button', { name: 'Spielhistorie', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Nur für Alice', exact: true })).toBeVisible()
  expired = true
  await page.getByRole('button', { name: 'Aktualisieren', exact: true }).click()
  await page.getByLabel('Benutzername', { exact: true }).fill('Bob')
  await page.getByLabel('Passwort', { exact: true }).fill('test-password')
  await page.getByRole('button', { name: 'Anmelden', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Deine Quizze' })).toBeVisible()
  await page.getByRole('button', { name: 'Spielhistorie', exact: true }).click()
  await expect(page.getByText('Du hast noch keine abgeschlossenen Spiele.')).toBeVisible()
  await expect(page.getByText('Nur für Alice', { exact: true })).toHaveCount(0)
})

test('question hint opens separately before revealing answers and is absent on questions without a hint', async ({ page, context }) => {
  const state = { id: 'game', quiz: { title: 'Hinweisquiz', categories: [{ title: 'Klassiker', questions: [
    { question: 'Welcher Film?', answer: '', link: null, hint_link: 'https://example.com/hinweis' },
    { question: 'Welcher andere Film?', answer: '', link: null },
  ] }] }, teams: [{ id: 'team', token: 'token', name: 'Filmfans', color: '#fa9962', score: 0 }],
  done: [[false, false]], outcomes: [[null, null]], active: { category: 0, level: 0 } as { category: number; level: number } | null,
  round_id: 'round', phase: 'open', winner: null, finished: false, revision: 1 }
  await context.route('https://example.com/hinweis', route => route.fulfill({ contentType: 'text/html', body: '<p>Ein Hinweis</p>' }))
  await page.route('**/api/**', route => {
    const path = new URL(route.request().url()).pathname
    if (path === '/api/me') return route.fulfill({ json: { username: 'Alice' } })
    if (path === '/api/templates') return route.fulfill({ json: [] })
    if (path === '/api/games/active') return route.fulfill({ json: state })
    if (path.endsWith('/buzzer-state')) return route.fulfill({ json: { round_id: state.round_id, phase: state.phase, team: null, revision: state.revision } })
    if (path.endsWith('/actions')) {
      const body = route.request().postDataJSON()
      state.active = body.action === 'close' ? null : body.cell
      state.phase = state.active ? 'open' : 'closed'
      state.round_id += '-next'; state.revision++
      return route.fulfill({ json: state })
    }
    return route.fulfill({ status: 404, json: { error: 'not_found' } })
  })
  await page.goto('/')
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  const hint = page.getByRole('link', { name: 'Hinweis ansehen', exact: true })
  await expect(hint).toHaveAttribute('href', 'https://example.com/hinweis')
  await expect(hint).toHaveAttribute('target', '_blank')
  await expect(hint).toHaveAttribute('rel', 'noopener noreferrer')
  await expect(page.locator('.answer-box')).toHaveCount(0)
  await expect(page.getByRole('link', { name: 'Nachweis ansehen', exact: true })).toHaveCount(0)
  const popupPromise = page.waitForEvent('popup')
  await hint.click()
  const popup = await popupPromise
  await popup.waitForLoadState()
  expect(await popup.evaluate(() => window.opener)).toBeNull()
  await popup.close()
  await page.getByRole('button', { name: 'Für später schließen', exact: true }).click()
  await page.getByRole('button', { name: 'Klassiker, 200 Punkte', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Welcher andere Film?', exact: true })).toBeVisible()
  await expect(page.getByRole('link', { name: 'Hinweis ansehen', exact: true })).toHaveCount(0)
})
