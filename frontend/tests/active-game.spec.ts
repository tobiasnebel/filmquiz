import { test, expect, type Page } from '@playwright/test'

const OLD_ID = '00000000-0000-4000-8000-000000000001'
const CURRENT_ID = '00000000-0000-4000-8000-000000000002'
const quiz = (title: string) => ({ title, categories: [{ title: 'Kategorie', questions: [{ question: 'Frage?', answer: 'Antwort', link: null }] }] })
const savedGame = (id: string) => ({
  id, quiz: quiz('Der laufende Filmabend'), teams: [{ id: 'team', token: 'token', name: 'Team', color: '#f69a64', score: 100 }],
  done: [[false]], outcomes: [[null]], active: null, round_id: 'round', phase: 'closed', winner: null, finished: false, revision: 1,
})

async function setup(page: Page) {
  let active: ReturnType<typeof savedGame> | null = savedGame(OLD_ID)
  const deleted: string[] = []
  const reads: string[] = []
  await page.route('**/api/**', route => {
    const path = new URL(route.request().url()).pathname
    if (path === '/api/me') return route.fulfill({ json: { username: 'Vorschau' } })
    if (path === '/api/templates') return route.fulfill({ json: [
      { id: 'other-template', title: 'Ein anderes Quiz', source: JSON.stringify(quiz('Ein anderes Quiz')), valid: true },
      { id: 'third-template', title: 'Noch ein Quiz', source: JSON.stringify(quiz('Noch ein Quiz')), valid: true },
    ] })
    if (path === '/api/games/active') { reads.push(active?.id ?? 'none'); return route.fulfill({ json: active }) }
    if (route.request().method() === 'DELETE' && path.startsWith('/api/games/')) {
      const id = path.split('/').pop()!
      deleted.push(id)
      if (id !== active?.id) return route.fulfill({ status: 404, json: { error: 'game_missing' } })
      active = null
      return route.fulfill({ status: 204 })
    }
    return route.fulfill({ status: 404, json: { error: 'not_found' } })
  })
  await page.goto('/')
  await expect(page.getByRole('heading', { name: 'Deine Quizze' })).toBeVisible()
  return { replaceActive: () => { active = savedGame(CURRENT_ID) }, endActive: () => { active = null }, getActive: () => active, deleted, reads }
}

test('all preparation buttons are disabled while the resume banner is visible', async ({ page }) => {
  await setup(page)
  const buttons = page.getByRole('button', { name: 'Spiel vorbereiten', exact: true })
  await expect(buttons).toHaveCount(2)
  for (const button of await buttons.all()) await expect(button).toBeDisabled()
  await expect(page.getByRole('button', { name: 'Spiel fortsetzen', exact: true })).toBeVisible()
  await expect(page.getByRole('heading', { name: 'Deine Quizze' })).toBeVisible()
  await expect(page.getByRole('dialog')).toHaveCount(0)
})

test('prepare then abort refreshes a stale instance and deletes the actual active game', async ({ page }) => {
  const server = await setup(page)
  server.replaceActive()
  await expect(page.getByRole('button', { name: 'Spiel vorbereiten', exact: true }).first()).toBeDisabled()
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Der laufende Filmabend' })).toBeVisible()
  await page.getByRole('button', { name: 'Spiel abbrechen', exact: true }).click()
  await page.getByRole('dialog').getByRole('button', { name: 'Spiel abbrechen', exact: true }).click()
  expect(server.deleted, 'abort must use the current game instance, never a cached or template ID').toEqual([CURRENT_ID])
  await expect(page.getByRole('alert').filter({ hasText: 'Dieses Spiel existiert nicht mehr' })).toHaveCount(0)
  expect(server.getActive()).toBeNull()
  await expect(page.getByRole('heading', { name: 'Deine Quizze' })).toBeVisible()
  for (const button of await page.getByRole('button', { name: 'Spiel vorbereiten', exact: true }).all()) await expect(button).toBeEnabled()
})

test('preparation clears a cached game that has already ended', async ({ page }) => {
  const server = await setup(page)
  server.endActive()
  await expect(page.getByRole('button', { name: 'Spiel vorbereiten', exact: true }).first()).toBeDisabled()
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await expect(page.getByRole('button', { name: 'Spiel vorbereiten', exact: true }).first()).toBeEnabled()
  await page.getByRole('button', { name: 'Spiel vorbereiten', exact: true }).first().click()
  await expect(page.getByRole('dialog', { name: 'Wer spielt heute mit?', exact: true })).toBeVisible()
  expect(server.deleted).toEqual([])
})

test('resuming a stale game first fetches the actual active instance', async ({ page }) => {
  const server = await setup(page)
  server.replaceActive()
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await page.getByRole('button', { name: 'Spiel abbrechen', exact: true }).click()
  await page.getByRole('dialog').getByRole('button', { name: 'Spiel abbrechen', exact: true }).click()
  expect(server.deleted).toEqual([CURRENT_ID])
  expect(server.getActive()).toBeNull()
})

test('a late abort 404 synchronizes without aborting a replacement game', async ({ page }) => {
  const server = await setup(page)
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await page.getByRole('button', { name: 'Spiel abbrechen', exact: true }).click()
  await expect(page.getByRole('dialog', { name: 'Filmabend abbrechen?', exact: true })).toBeVisible()
  server.replaceActive()
  await page.getByRole('dialog').getByRole('button', { name: 'Spiel abbrechen', exact: true }).click()
  await expect(page.getByRole('dialog')).toHaveCount(0)
  await expect(page.getByRole('heading', { name: 'Deine Quizze' })).toBeVisible()
  await expect(page.getByRole('alert')).toHaveCount(0)
  await expect(page.getByRole('status')).toContainText('aktive Spiel hat sich geändert')
  expect(server.deleted).toEqual([OLD_ID])
  expect(server.getActive()?.id).toBe(CURRENT_ID)
})
