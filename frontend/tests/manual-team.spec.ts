import { test, expect, type Page } from '@playwright/test'
import { mkdirSync } from 'node:fs'
import { resolve } from 'node:path'
import type { Game } from '../src/types'

const artifacts = resolve(import.meta.dirname, '../../artifacts')
mkdirSync(artifacts, { recursive: true })
const ROUND = '00000000-0000-4000-8000-000000000001'
const NEXT_ROUND = '00000000-0000-4000-8000-000000000002'

async function waitingGame(page: Page, phoneFirst = false) {
  let state: Game = {
    id: '00000000-0000-4000-8000-000000000010',
    quiz: { title: 'Filmabend ohne Handy', categories: [{ title: 'Klassiker', questions: [{ question: 'Welches Team möchte antworten?', answer: '', link: null }] }] },
    teams: ['Die Filmfüchse', 'Popcorn Crew', 'Team Abspann', 'Kinohelden', 'Filmfreunde'].map((name, i) => ({
      id: `00000000-0000-4000-8000-00000000010${i}`, token: `token-${i}`, name, color: ['#f69a64','#8ca8ff','#b5cf7a','#d2a4e8','#64c9c4'][i], score: 0,
    })),
    done: [[false]], outcomes: [[null]], active: { category: 0, level: 0 }, round_id: ROUND,
    phase: 'open', winner: null, finished: false, revision: 1,
  }
  const actions: { action: string; round_id: string; team_id?: string }[] = []
  await page.route('**/api/**', route => {
    const path = new URL(route.request().url()).pathname
    if (path === '/api/me') return route.fulfill({ json: { username: 'Moderation' } })
    if (path === '/api/templates') return route.fulfill({ json: [] })
    if (path === '/api/games/active') return route.fulfill({ json: state })
    if (path.endsWith('/buzzer-state')) return route.fulfill({ json: { phase: state.phase, round_id: state.round_id, revision: state.revision, team: state.teams.find(team => team.id === state.winner) ?? null } })
    if (path.endsWith('/actions') && route.request().method() === 'POST') {
      const body = route.request().postDataJSON()
      actions.push(body)
      if (body.action === 'select_team') {
        state = { ...state, phase: 'buzzed', winner: phoneFirst ? state.teams[0].id : body.team_id, revision: state.revision + 1 }
        if (phoneFirst) return route.fulfill({ status: 409, json: { error: 'buzzer_closed' } })
      } else if (body.action === 'wrong') {
        state = { ...state, phase: 'judged', teams: state.teams.map(team => ({ ...team, score: team.id === state.winner ? -100 : 0 })), revision: state.revision + 1 }
      } else if (body.action === 'rebuzz') {
        state = { ...state, phase: 'open', winner: null, round_id: NEXT_ROUND, revision: state.revision + 1 }
      }
      return route.fulfill({ json: state })
    }
    return route.fulfill({ status: 404, json: { error: 'not_found' } })
  })
  await page.goto('/')
  await page.getByRole('button', { name: 'Spiel fortsetzen', exact: true }).click()
  await expect(page.getByText('Buzzer sind freigegeben', { exact: true })).toBeVisible()
  return { actions, teams: state.teams }
}

test('all teams can be selected while waiting and require rebuzz after a wrong answer', async ({ page }) => {
  const { actions, teams } = await waitingGame(page)
  await expect(page.locator('.manual-team-button')).toHaveCount(5)
  for (const team of teams) await expect(page.getByRole('button', { name: `${team.name} auswählen`, exact: true })).toBeVisible()
  await page.screenshot({ path: resolve(artifacts, 'manual-team-selection.png'), fullPage: true })
  await page.setViewportSize({ width: 390, height: 844 })
  for (const team of teams) await expect(page.getByRole('button', { name: `${team.name} auswählen`, exact: true })).toBeVisible()
  await expect(page.locator('body')).toHaveJSProperty('scrollWidth', 390)
  await page.getByRole('button', { name: 'Filmfreunde auswählen', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Filmfreunde war zuerst!' })).toBeVisible()
  await expect(page.locator('.manual-team-button')).toHaveCount(0)
  expect(actions[0]).toEqual({ action: 'select_team', round_id: ROUND, team_id: teams[4].id })
  await page.getByRole('button', { name: /^Falsch/ }).click()
  await expect(page.getByText('Antwort bewertet · erneut freigeben oder auflösen')).toBeVisible()
  await expect(page.locator('.manual-team-button')).toHaveCount(0)
  await page.getByRole('button', { name: 'Neu buzzern', exact: true }).click()
  await expect(page.locator('.manual-team-button')).toHaveCount(5)
  await page.getByRole('button', { name: 'Popcorn Crew auswählen', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Popcorn Crew war zuerst!' })).toBeVisible()
  expect(actions[3]).toEqual({ action: 'select_team', round_id: NEXT_ROUND, team_id: teams[1].id })
})

test('a concurrent phone buzzer keeps its team and the UI synchronizes without an error', async ({ page }) => {
  await waitingGame(page, true)
  await page.getByRole('button', { name: 'Filmfreunde auswählen', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Die Filmfüchse war zuerst!' })).toBeVisible()
  await expect(page.getByRole('alert')).toHaveCount(0)
  await expect(page.locator('.manual-team-button')).toHaveCount(0)
})
