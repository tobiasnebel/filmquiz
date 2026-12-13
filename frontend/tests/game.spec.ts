import { test, expect } from '@playwright/test'
import { readFileSync, mkdirSync } from 'node:fs'
import { resolve } from 'node:path'

const root = resolve(import.meta.dirname, '../..')
const env = Object.fromEntries(readFileSync(resolve(root, '.env'), 'utf8').split(/\r?\n/).filter(line => line && !line.startsWith('#')).map(line => {
  const index = line.indexOf('='); return [line.slice(0, index), line.slice(index + 1)]
}))
const artifacts = resolve(root, 'artifacts')
mkdirSync(artifacts, { recursive: true })
let templateId: string | null = null
let ownedGameId: string | null = null

test.beforeEach(async ({ page }) => {
  await page.goto('/')
  await page.getByLabel('Benutzername', { exact: true }).fill(process.env.E2E_USERNAME ?? env.ADMIN_USERNAME ?? 'admin')
  await page.getByLabel('Passwort', { exact: true }).fill(process.env.E2E_PASSWORD ?? env.ADMIN_PASSWORD)
  await page.getByRole('button', { name: 'Anmelden', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Deine Quizze' })).toBeVisible()
})

test.afterEach(async ({ page }) => {
  const active = await page.request.get('/api/games/active')
  if (active.ok()) {
    const game = await active.json()
    if (game && (game.id === ownedGameId || game.quiz.title.startsWith('Browser-Test'))) await page.request.delete(`/api/games/${game.id}`)
  }
  if (templateId) { await page.request.delete(`/api/templates/${templateId}`); templateId = null }
  ownedGameId = null
})

test('editor, polling, repeated wrong answers, resume, QR, themes and invalid links', async ({ page, context }) => {
  const errors: string[] = []
  page.on('pageerror', error => errors.push(error.message))
  await page.screenshot({ path: resolve(artifacts, 'library-dark.png'), fullPage: true })
  await page.getByRole('button', { name: 'Heller Modus' }).click()
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light')
  await page.reload()
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light')
  await expect(page.getByRole('heading', { name: 'Deine Quizze' })).toBeVisible()
  await page.screenshot({ path: resolve(artifacts, 'library-light.png'), fullPage: true })
  await page.getByRole('button', { name: 'Dunkler Modus' }).click()

  await page.getByRole('button', { name: 'Neues Quiz', exact: true }).click()
  await page.getByRole('tab', { name: 'JSON', exact: true }).click()
  await page.getByLabel('Quizvorlage · JSON').fill('{broken')
  await page.getByRole('button', { name: 'Prüfen', exact: true }).click()
  await expect(page.getByText('quiz fehlerhaft', { exact: true })).toBeVisible()
  const fixture = {
    title: 'Browser-Test Filmabend',
    categories: [{ title: 'Filmklassiker', questions: [100, 200, 300, 400].map(points => ({
      question: `Testfrage für ${points} Punkte?`, answer: `Antwort für ${points}`, link: 'https://example.com/nachweis',
    })) }],
  }
  await page.getByLabel('Quizvorlage · JSON').fill(JSON.stringify(fixture, null, 2))
  await page.getByRole('button', { name: 'Prüfen', exact: true }).click()
  await expect(page.getByText('quiz ok', { exact: true })).toBeVisible()
  await page.getByRole('button', { name: 'Speichern', exact: true }).click()
  await expect(page.getByRole('dialog')).toHaveCount(0)
  const rows = await (await page.request.get('/api/templates')).json()
  templateId = rows.find((item: { title: string }) => item.title === fixture.title).id
  await page.locator('article').filter({ has: page.getByRole('heading', { name: fixture.title }) }).getByRole('button', { name: 'Spiel vorbereiten' }).click()
  await page.getByLabel('Teamname 1', { exact: true }).fill('Die Filmfüchse')
  await page.getByLabel('Teamname 2', { exact: true }).fill('Popcorn Crew')
  await page.getByRole('button', { name: 'Licht aus, los geht’s' }).click()
  await expect(page.getByRole('dialog')).toHaveCount(0)
  await expect(page.getByRole('heading', { name: fixture.title })).toBeVisible()
  let game = await (await page.request.get('/api/games/active')).json()
  const token = game.teams[0].token
  await page.getByRole('button', { name: /Die Filmfüchse/ }).click()
  await expect(page.getByRole('dialog').getByRole('img')).toBeVisible()
  await page.getByRole('button', { name: 'Schließen', exact: true }).click()
  await page.getByRole('button', { name: 'Filmklassiker, 100 Punkte', exact: true }).click()
  await expect(page.getByText('Buzzer sind freigegeben')).toBeVisible()
  await expect(page.getByText('Antwort für 100', { exact: true })).toHaveCount(0)
  const phone = await context.newPage()
  await phone.setViewportSize({ width: 390, height: 844 })
  await phone.goto(`/buzzer/${token}`)
  await expect(phone.getByRole('heading', { name: 'Die Filmfüchse', exact: true })).toBeVisible()
  await phone.screenshot({ path: resolve(artifacts, 'buzzer-mobile.png'), fullPage: true })
  await phone.getByRole('button', { name: 'BUZZ!', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Die Filmfüchse war zuerst!' })).toBeVisible()
  await page.screenshot({ path: resolve(artifacts, 'question-buzzed.png'), fullPage: true })
  await page.getByRole('button', { name: /^Falsch/ }).click()
  await expect(page.getByText('Antwort bewertet · erneut freigeben oder auflösen')).toBeVisible()
  await page.reload()
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await expect(page.getByText('Antwort bewertet · erneut freigeben oder auflösen')).toBeVisible()
  await expect(page.getByRole('heading', { name: 'Die Filmfüchse war zuerst!' })).toHaveCount(0)
  await page.getByRole('button', { name: 'Neu buzzern', exact: true }).click()
  await phone.getByRole('button', { name: 'BUZZ!', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Die Filmfüchse war zuerst!' })).toBeVisible()
  await page.getByRole('button', { name: /^Korrekt/ }).click()
  await expect(page.getByText('Antwort für 100', { exact: true })).toBeVisible()
  await expect(page.getByRole('link', { name: 'Nachweis ansehen' })).toHaveAttribute('href', 'https://example.com/nachweis')
  await page.getByRole('button', { name: 'Weiter zur Fragetafel' }).click()
  await expect(page.getByRole('button', { name: 'Filmklassiker, 100 Punkte, Gespielt', exact: true })).toBeDisabled()
  const beforePreview = await (await page.request.get('/api/games/active')).json()
  await page.getByRole('button', { name: 'Antwort ansehen: Filmklassiker, 100 Punkte', exact: true }).click()
  await expect(page.getByRole('dialog').getByText('Antwort für 100', { exact: true })).toBeVisible()
  await page.getByRole('dialog').getByRole('button', { name: 'Schließen', exact: true }).click()
  expect(await (await page.request.get('/api/games/active')).json()).toEqual(beforePreview)
  await expect(page.getByRole('button', { name: 'Antwort ansehen: Filmklassiker, 200 Punkte', exact: true })).toHaveCount(0)
  await page.getByRole('button', { name: 'Filmklassiker, 200 Punkte', exact: true }).click()
  await page.getByRole('button', { name: 'Für später schließen' }).click()
  await expect(page.getByRole('button', { name: 'Filmklassiker, 200 Punkte', exact: true })).toBeEnabled()
  await page.screenshot({ path: resolve(artifacts, 'board-dark.png'), fullPage: true })
  await page.setViewportSize({ width: 390, height: 844 })
  await page.screenshot({ path: resolve(artifacts, 'board-mobile.png'), fullPage: true })
  await expect(page.locator('body')).toHaveJSProperty('scrollWidth', 390)
  await page.setViewportSize({ width: 1440, height: 1000 })
  await page.getByRole('button', { name: 'Spiel abbrechen', exact: true }).click()
  await page.getByRole('dialog').getByRole('button', { name: 'Spiel abbrechen', exact: true }).click()
  await phone.reload()
  await expect(phone.getByText('Team existiert nicht.', { exact: true })).toBeVisible()
  await expect(phone.getByRole('button', { name: 'BUZZ!', exact: true })).toHaveCount(0)
  await phone.close()
  expect(errors).toEqual([])
})

test('last answer reveals proof before final results and tied teams share rank', async ({ page }) => {
  const fixture = { title: 'Browser-Test Finale', categories: [{ title: 'Finale', questions: [1,2,3,4].map(() => ({ question: 'Finale Frage?', answer: 'Finale Antwort', link: 'https://example.com' })) }] }
  const created = await (await page.request.post('/api/templates', { data: { source: JSON.stringify(fixture) } })).json()
  templateId = created.id
  await page.request.post('/api/games', { data: { template_id: templateId, teams: [{ name: 'Team A', color: '#f69a64' }, { name: 'Team B', color: '#8ca8ff' }] } })
  await page.reload()
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  for (const points of [100,200,300,400]) {
    await page.getByRole('button', { name: `Finale, ${points} Punkte`, exact: true }).click()
    await page.getByRole('button', { name: 'Frage unbeantwortet', exact: true }).click()
    await page.getByRole('button', { name: 'Unbeantwortet abschließen', exact: true }).click()
    await expect(page.getByText('Finale Antwort', { exact: true })).toBeVisible()
    await expect(page.getByRole('link', { name: 'Nachweis ansehen' })).toBeVisible()
    await page.getByRole('button', { name: 'Weiter zur Fragetafel' }).click()
  }
  await expect(page.getByRole('heading', { name: 'Applaus für euer Filmwissen.' })).toBeVisible()
  await expect(page.locator('.rank-number')).toHaveText(['01', '01'])
  await page.screenshot({ path: resolve(artifacts, 'results-dark.png'), fullPage: true })
  const active = await (await page.request.get('/api/games/active')).json()
  expect(active).toBeNull()
  await page.reload()
  await expect(page.getByRole('heading', { name: 'Deine Quizze' })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Spiel fortsetzen', exact: true })).toHaveCount(0)
})

test('four-category board, mobile navigation and signed result bars', async ({ page }) => {
  const rows = await (await page.request.get('/api/templates')).json()
  const demo = rows.find((item: { title: string; valid: boolean }) => item.title === 'Ein Abend im Kino' && item.valid)
  test.skip(!demo, 'The optional initial demo template has been deleted')
  let game = await (await page.request.post('/api/games', { data: { template_id: demo.id,
    teams: [{ name: 'Die Filmfüchse', color: '#f69a64' }, { name: 'Popcorn Crew', color: '#8ca8ff' }, { name: 'Team Abspann', color: '#b5cf7a' }],
  } })).json()
  ownedGameId = game.id
  async function act(action: string, category = 0, level = 0) {
    const response = await page.request.post(`/api/games/${game.id}/actions`, { data: { action, round_id: game.round_id, cell: { category, level } } })
    expect(response.ok()).toBeTruthy(); game = await response.json()
  }
  await act('open', 0, 0)
  await page.request.post(`/api/buzzer/${game.teams[0].token}`)
  await act('wrong')
  await act('discard'); await act('next')
  await act('open', 0, 1)
  await page.request.post(`/api/buzzer/${game.teams[1].token}`)
  await act('correct'); await act('next')
  await page.reload()
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await expect(page.locator('.board-column')).toHaveCount(4)
  await page.screenshot({ path: resolve(artifacts, 'board-demo-dark.png'), fullPage: true })
  await page.getByRole('button', { name: 'Heller Modus' }).click()
  await page.screenshot({ path: resolve(artifacts, 'board-demo-light.png'), fullPage: true, animations: 'disabled' })
  await page.getByRole('button', { name: 'Dunkler Modus' }).click()
  await page.setViewportSize({ width: 390, height: 844 })
  await expect(page.locator('.mobile-navigation')).toBeVisible()
  await expect(page.locator('body')).toHaveJSProperty('scrollWidth', 390)
  await page.screenshot({ path: resolve(artifacts, 'board-demo-mobile.png'), fullPage: true })
  await page.setViewportSize({ width: 1440, height: 1000 })
  for (let category = 0; category < 4; category++) {
    for (let level = 0; level < 4; level++) {
      if (game.done[category][level] || (category === 3 && level === 3)) continue
      await act('open', category, level); await act('discard'); await act('next')
    }
  }
  await page.reload()
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await page.getByRole('button', { name: 'Hinter der Kamera, 400 Punkte', exact: true }).click()
  await page.getByRole('button', { name: 'Frage unbeantwortet', exact: true }).click()
  await page.getByRole('button', { name: 'Unbeantwortet abschließen', exact: true }).click()
  await page.getByRole('button', { name: 'Weiter zur Fragetafel' }).click()
  await expect(page.locator('.result-team strong')).toHaveText(['Popcorn Crew', 'Team Abspann', 'Die Filmfüchse'])
  await expect(page.locator('.result-team > div:first-child > span')).toHaveText(['200 Punkte', '0 Punkte', '-100 Punkte'])
  const bars = await page.locator('.result-bar').evaluateAll(elements => elements.map(element => {
    const style = (element as HTMLElement).style
    return { left: parseFloat(style.left), width: parseFloat(style.width) }
  }))
  expect(bars[2].left).toBe(0)
  expect(bars[2].width).toBeGreaterThan(0)
  expect(bars[1].width).toBe(0)
  expect(bars[0].left).toBeGreaterThan(0)
  await page.screenshot({ path: resolve(artifacts, 'results-signed.png'), fullPage: true })
})

test('six levels, discard confirmation, completed previews, menu and public cheatsheet', async ({ page, browser }) => {
  const fixture = { title: 'Browser-Test Sechs Stufen', categories: ['Filmklassiker', 'Regie'].map(title => ({
    title, questions: [100,200,300,400,500,600].map(points => ({
      question: `${title}: Frage ${points}?`, answer: `${title}: Antwort ${points}`, link: 'https://example.com/nachweis',
    })),
  })) }
  templateId = (await (await page.request.post('/api/templates', { data: { source: JSON.stringify(fixture) } })).json()).id
  let game = await (await page.request.post('/api/games', { data: { template_id: templateId,
    teams: [{ name: 'Team Sechs', color: '#f69a64' }, { name: 'Team Kino', color: '#8ca8ff' }],
  } })).json()
  ownedGameId = game.id
  await page.reload()
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await expect(page.locator('.question-tile')).toHaveCount(12)
  await expect(page.getByRole('button', { name: 'Filmklassiker, 600 Punkte', exact: true })).toBeVisible()
  await expect(page.getByRole('button', { name: /^Antwort ansehen:/ })).toHaveCount(0)
  await page.getByRole('button', { name: 'Menü ausblenden', exact: true }).click()
  await expect(page.locator('.sidebar')).not.toBeVisible()
  await page.reload()
  await expect(page.getByRole('button', { name: 'Menü einblenden', exact: true })).toBeVisible()
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await page.getByRole('button', { name: 'Moderator-Cheatsheet', exact: true }).click()
  const sheetLink = await page.getByRole('link', { name: 'Cheatsheet öffnen', exact: true }).getAttribute('href')
  expect(sheetLink).toBeTruthy()
  await expect(page.getByRole('link', { name: 'Cheatsheet öffnen', exact: true })).toHaveAttribute('target', '_blank')
  await page.getByRole('button', { name: 'Schließen', exact: true }).click()
  const guest = await browser.newContext({ viewport: { width: 390, height: 844 }, colorScheme: 'dark' })
  const sheetPage = await guest.newPage()
  await sheetPage.goto(sheetLink!)
  await expect(sheetPage.getByRole('heading', { name: fixture.title })).toBeVisible()
  await expect(sheetPage.getByRole('button', { name: 'Anmelden', exact: true })).toHaveCount(0)
  await expect(sheetPage.getByText('Filmklassiker: Antwort 600', { exact: true })).toHaveCount(0)
  await sheetPage.getByRole('button', { name: 'Alle Antworten anzeigen', exact: true }).click()
  await expect(sheetPage.locator('.cheatsheet-answer')).toHaveCount(12)
  await expect(sheetPage.getByText('Regie: Antwort 600', { exact: true })).toBeVisible()
  await expect(sheetPage.getByRole('link', { name: 'Nachweis ansehen' })).toHaveCount(12)
  await sheetPage.screenshot({ path: resolve(artifacts, 'moderator-cheatsheet-mobile.png'), fullPage: true })
  await page.getByRole('button', { name: 'Filmklassiker, 600 Punkte', exact: true }).click()
  await sheetPage.request.post(`${new URL(sheetLink!).origin}/api/buzzer/${game.teams[0].token}`)
  await expect(page.getByRole('heading', { name: 'Team Sechs war zuerst!' })).toBeVisible()
  await page.getByRole('dialog', { name: 'FRAGE', exact: true }).getByRole('button', { name: 'Moderator-Cheatsheet', exact: true }).click()
  await expect(page.getByRole('link', { name: 'Cheatsheet öffnen', exact: true })).toHaveAttribute('href', sheetLink!)
  await page.getByRole('button', { name: 'Schließen', exact: true }).click()
  await page.getByRole('button', { name: /^Falsch/ }).click()
  game = await (await page.request.get('/api/games/active')).json()
  expect(game.teams[0].score).toBe(-600)
  await page.getByRole('button', { name: 'Frage unbeantwortet', exact: true }).click()
  await expect(page.getByRole('dialog', { name: 'Frage endgültig unbeantwortet abschließen?', exact: true })).toBeVisible()
  await page.getByRole('button', { name: 'Abbrechen', exact: true }).click()
  expect(await (await page.request.get('/api/games/active')).json()).toEqual(game)
  await page.getByRole('button', { name: 'Frage unbeantwortet', exact: true }).click()
  await page.getByRole('button', { name: 'Unbeantwortet abschließen', exact: true }).click()
  await page.getByRole('button', { name: 'Weiter zur Fragetafel' }).click()
  await expect(page.locator('.tile-unanswered')).toHaveCount(1)
  await page.getByRole('button', { name: 'Antwort ansehen: Filmklassiker, 600 Punkte', exact: true }).click()
  await expect(page.getByRole('dialog').getByText('Filmklassiker: Antwort 600', { exact: true })).toBeVisible()
  await expect(page.getByRole('dialog').getByRole('link', { name: 'Nachweis ansehen' })).toBeVisible()
  await page.getByRole('button', { name: 'Schließen', exact: true }).click()
  await page.getByRole('button', { name: 'Filmklassiker, 500 Punkte', exact: true }).click()
  await sheetPage.request.post(`${new URL(sheetLink!).origin}/api/buzzer/${game.teams[1].token}`)
  await expect(page.getByRole('heading', { name: 'Team Kino war zuerst!' })).toBeVisible()
  await page.getByRole('button', { name: /^Korrekt/ }).click()
  await page.getByRole('button', { name: 'Weiter zur Fragetafel' }).click()
  await expect(page.locator('.tile-correct')).toHaveCount(1)
  await page.screenshot({ path: resolve(artifacts, 'board-six-levels.png'), fullPage: true })
  await page.getByRole('button', { name: 'Spiel abbrechen', exact: true }).click()
  await page.getByRole('dialog').getByRole('button', { name: 'Spiel abbrechen', exact: true }).click()
  await sheetPage.reload()
  await expect(sheetPage.getByText('Dieses Moderator-Cheatsheet existiert nicht mehr.', { exact: true })).toBeVisible()
  await guest.close()
})
