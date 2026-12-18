<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { Clapperboard, Moon, Sun, LogOut, Plus, Play, PencilLine, Trash2, ArrowLeft, ArrowRight, Check, X, QrCode, RotateCcw, Trophy, LoaderCircle, Copy, Maximize, Film, Library, History, ExternalLink, Circle, TriangleAlert, CircleSlash, Eye, BookOpen, PanelLeftClose, PanelLeftOpen } from '@lucide/vue'
import QRCode from 'qrcode'
import Modal from './components/Modal.vue'
import CheatsheetPage from './components/CheatsheetPage.vue'
import QuizEditor from './components/QuizEditor.vue'
import GameHistory from './components/GameHistory.vue'
import { api, ApiError } from './api'
import { rankTeams } from './ranking'
import { t } from './i18n'
import type { BuzzerState, Cell, Game, GameResult, Quiz, Team, TeamInput, Template } from './types'

const loading = ref(true)
const busy = ref(false)
const error = ref('')
const notice = ref('')
const username = ref('')
const credentials = ref({ username: '', password: '' })
const templates = ref<Template[]>([])
const game = ref<Game | null>(null)
const view = ref<'library' | 'game' | 'history'>('library')
const history = ref<GameResult[] | null>(null)
const theme = ref(document.documentElement.dataset.theme ?? 'dark')
const editing = ref(false)
const editId = ref<string | null>(null)
const source = ref('')
const validity = ref<boolean | null>(null)
const setup = ref<Template | null>(null)
const teams = ref<TeamInput[]>([])
const confirmation = ref<{ kind: 'delete' | 'abort' | 'discard'; id: string; round_id?: string } | null>(null)
const qr = ref<{ title: string; text: string; kind: 'team' | 'moderator'; image: string; url: string } | null>(null)
const answerPreview = ref<{ category: string; points: number; answer: string; link: string | null } | null>(null)
const menuCollapsed = ref(localStorage.getItem('filmquiz-menu-collapsed') === 'true')
const copied = ref(false)
const pollError = ref(false)
const colors = ['#fa9962', '#8ca8ff', '#b5cf7a', '#d2a4e8', '#64c9c4']
let epoch = 0
let noticeTimer: ReturnType<typeof setTimeout>
const buzzerMatch = location.pathname.match(/^\/buzzer\/([0-9a-f-]+)\/?$/i)
const isBuzzer = location.pathname.startsWith('/buzzer/')
const buzzerToken = buzzerMatch?.[1]
const buzzerExists = ref(false)
const buzzerName = ref('')
const buzzerFeedback = ref('')
const isModerator = location.pathname.startsWith('/moderator/')
const moderatorToken = location.pathname.match(/^\/moderator\/([0-9a-f-]+)\/?$/i)?.[1]
const points = computed(() => Array.from({ length: game.value?.quiz.categories[0]?.questions.length ?? 4 }, (_, i) => (i + 1) * 100))
const hasActiveGame = computed(() => game.value !== null && !game.value.finished)
const confirmationTitle = computed(() => t(confirmation.value?.kind === 'discard' ? 'discardTitle' : confirmation.value?.kind === 'delete' ? 'deleteTitle' : 'abortTitle'))
const confirmationText = computed(() => t(confirmation.value?.kind === 'discard' ? 'discardText' : confirmation.value?.kind === 'delete' ? 'deleteText' : 'abortText'))

const activeQuestion = computed(() => {
  const g = game.value
  if (!g?.active) return null
  return g.quiz.categories[g.active.category].questions[g.active.level]
})
const winner = computed(() => game.value?.teams.find(team => team.id === game.value?.winner))
const doneCount = computed(() => game.value?.done.flat().filter(Boolean).length ?? 0)
const ranked = computed(() => rankTeams(game.value?.teams ?? []))

function showError(cause: unknown) {
  const code = cause instanceof ApiError ? cause.code : 'server_error'
  error.value = t(`error_${code}`)
  if (cause instanceof ApiError && cause.status === 401) {
    username.value = ''; game.value = null; history.value = null; view.value = 'library'
  }
}
function flash(message: string) {
  notice.value = message
  clearTimeout(noticeTimer)
  noticeTimer = setTimeout(() => { notice.value = '' }, 3000)
}
async function perform(fn: () => Promise<void>) {
  if (busy.value) return
  busy.value = true; error.value = ''; epoch++
  try { await fn() } catch (cause) { showError(cause) } finally { busy.value = false }
}
function toggleTheme() {
  theme.value = theme.value === 'dark' ? 'light' : 'dark'
  document.documentElement.dataset.theme = theme.value
  localStorage.setItem('filmquiz-theme', theme.value)
}
function reloadPage() { location.reload() }
function toggleMenu() {
  menuCollapsed.value = !menuCollapsed.value
  localStorage.setItem('filmquiz-menu-collapsed', String(menuCollapsed.value))
}
async function loadLibrary() { templates.value = await api<Template[]>('/templates') }
async function showHistory() {
  await perform(async () => {
    view.value = 'history'; history.value = null
    history.value = await api<GameResult[]>('/games/history')
  })
}
async function loadSession() {
  loading.value = true; error.value = ''
  try {
    const user = await api<{ username: string }>('/me'); username.value = user.username
    const [, active] = await Promise.all([loadLibrary(), api<Game | null>('/games/active')])
    game.value = active
  } catch (cause) {
    if (!(cause instanceof ApiError && cause.status === 401)) showError(cause)
  } finally { loading.value = false }
}
async function login() {
  await perform(async () => {
    const user = await api<{ username: string }>('/login', 'POST', credentials.value)
    username.value = user.username; history.value = null; view.value = 'library'; credentials.value.password = ''; await loadLibrary()
    game.value = await api<Game | null>('/games/active')
  })
}
async function logout() {
  await perform(async () => { await api('/logout', 'POST'); username.value = ''; game.value = null; history.value = null; view.value = 'library' })
}
function newSource() {
  return JSON.stringify({ title: '', categories: [{ title: '', questions: Array.from({ length: 4 }, () => ({ question: '', answer: '', link: null, hint_link: null })) }] }, null, 2)
}
function editQuiz(template?: Template) {
  editId.value = template?.id ?? null; source.value = template?.source ?? newSource()
  validity.value = template?.valid ?? null; error.value = ''; editing.value = true
}
watch(source, () => { validity.value = null })
async function validate() { await perform(async () => { validity.value = (await api<{ valid: boolean }>('/templates/validate', 'POST', { source: source.value })).valid }) }
async function save() {
  await perform(async () => {
    await api(editId.value ? `/templates/${editId.value}` : '/templates', editId.value ? 'PUT' : 'POST', { source: source.value })
    editing.value = false; await loadLibrary(); flash(t('saved'))
  })
}
async function prepare(template: Template) {
  await perform(async () => {
    game.value = await api<Game | null>('/games/active')
    if (game.value) {
      view.value = 'library'
      error.value = t('error_active_game_exists')
      return
    }
    setup.value = template
    teams.value = [0, 1].map(i => ({ name: t('teamNumber', { number: i + 1 }), color: colors[i] }))
  })
}
async function resumeGame() {
  if (game.value?.finished) { view.value = 'game'; return }
  await perform(async () => {
    game.value = await api<Game | null>('/games/active')
    view.value = game.value ? 'game' : 'library'
    if (!game.value) flash(t('gameNoLongerActive'))
  })
}
async function requestAbort() {
  if (!game.value) return
  const displayedId = game.value.id
  await perform(async () => {
    game.value = await api<Game | null>('/games/active')
    if (!game.value || game.value.id !== displayedId) {
      view.value = 'library'
      flash(t(game.value ? 'activeGameChanged' : 'gameNoLongerActive'))
      return
    }
    confirmation.value = { kind: 'abort', id: displayedId }
  })
}
async function start() {
  await perform(async () => {
    game.value = await api<Game>('/games', 'POST', { template_id: setup.value!.id, teams: teams.value })
    setup.value = null; view.value = 'game'
  })
}
async function act(action: string, cell?: Cell, teamId?: string) {
  if (!game.value) return
  await perform(async () => {
    const current = game.value!
    try { game.value = await api<Game>(`/games/${current.id}/actions`, 'POST', { action, cell, team_id: teamId, round_id: current.round_id }) }
    catch (cause) {
      if (cause instanceof ApiError && cause.code === 'buzzer_closed') {
        game.value = await api<Game | null>('/games/active')
        if (!game.value) view.value = 'library'
        return
      }
      if (cause instanceof ApiError && cause.code === 'stale_round') game.value = await api<Game | null>('/games/active')
      throw cause
    }
  })
}
async function confirmAction() {
  const item = confirmation.value; if (!item) return
  await perform(async () => {
    if (item.kind === 'delete') { await api(`/templates/${item.id}`, 'DELETE'); await loadLibrary() }
    else if (item.kind === 'abort') {
      try {
        await api(`/games/${item.id}`, 'DELETE')
        game.value = null; view.value = 'library'
      } catch (cause) {
        if (!(cause instanceof ApiError && cause.status === 404)) throw cause
        // Another tab may already have ended this instance and started a new
        // one. Synchronize, but never retry DELETE against an unconfirmed game.
        game.value = await api<Game | null>('/games/active')
        view.value = 'library'
        flash(t(game.value ? 'activeGameChanged' : 'gameNoLongerActive'))
      }
    }
    else {
      try { game.value = await api<Game>(`/games/${item.id}/actions`, 'POST', { action: 'discard', round_id: item.round_id }) }
      catch (cause) {
        if (cause instanceof ApiError && cause.code === 'stale_round') {
          confirmation.value = null; game.value = await api<Game | null>('/games/active')
        }
        throw cause
      }
    }
    confirmation.value = null
  })
}
async function showQr(team: Team) {
  const url = `${location.origin}/buzzer/${team.token}`
  qr.value = { title: team.name, text: t('qrText'), kind: 'team', url, image: await QRCode.toDataURL(url, { width: 320, margin: 3, errorCorrectionLevel: 'M' }) }
  copied.value = false
}
async function showModeratorQr() {
  if (!game.value) return
  await perform(async () => {
    const { token } = await api<{ token: string }>(`/games/${game.value!.id}/moderator-link`)
    const url = `${location.origin}/moderator/${token}`
    qr.value = { title: t('moderatorSheet'), text: t('moderatorQrText'), kind: 'moderator', url,
      image: await QRCode.toDataURL(url, { width: 320, margin: 3, errorCorrectionLevel: 'M' }) }
    copied.value = false
  })
}
async function showAnswer(category: number, level: number) {
  if (!game.value?.done[category][level]) return
  await perform(async () => {
    answerPreview.value = await api(`/games/${game.value!.id}/answers/${category}/${level}`)
  })
}
function outcome(category: number, level: number) { return game.value?.outcomes?.[category]?.[level] ?? null }
function confirmDiscard() {
  if (game.value) confirmation.value = { kind: 'discard', id: game.value.id, round_id: game.value.round_id }
}
async function copyLink() {
  try { await navigator.clipboard.writeText(qr.value!.url); copied.value = true }
  catch { flash(qr.value!.url) }
}
async function buzz() {
  await perform(async () => {
    try {
      const result = await api<{ accepted: boolean }>(`/buzzer/${buzzerToken}`, 'POST')
      buzzerFeedback.value = t(result.accepted ? 'buzzAccepted' : 'buzzIgnored')
      if (result.accepted && 'vibrate' in navigator) navigator.vibrate(100)
    } catch (cause) {
      if (cause instanceof ApiError && [400, 404].includes(cause.status)) buzzerExists.value = false
      else throw cause
    }
  })
}
async function fullscreen() {
  try { if (document.fullscreenElement) await document.exitFullscreen(); else await document.documentElement.requestFullscreen() }
  catch { /* Fullscreen is optional on devices without support. */ }
}
function templateStats(template: Template) {
  try { const quiz: Quiz = JSON.parse(template.source); return { categories: quiz.categories?.length ?? 0,
    questions: quiz.categories?.reduce((sum, item) => sum + (item.questions?.length ?? 0), 0) ?? 0 } }
  catch { return { categories: 0, questions: 0 } }
}

watch(() => [game.value?.id, game.value?.round_id, game.value?.phase, view.value, username.value], (_, __, cleanup) => {
  let stopped = false
  let timer: ReturnType<typeof setTimeout>
  cleanup(() => { stopped = true; clearTimeout(timer) })
  const g = game.value
  if (!g || g.finished || view.value !== 'game' || !username.value || !['open', 'buzzed', 'judged'].includes(g.phase)) return
  async function poll() {
    const version = epoch
    if (busy.value) { timer = setTimeout(poll, 1000); return }
    try {
      const state = await api<BuzzerState>(`/games/${g!.id}/buzzer-state`)
      if (stopped || version !== epoch) return
      pollError.value = false
      if (state.revision !== game.value?.revision) {
        const fresh = await api<Game | null>('/games/active')
        if (!stopped && version === epoch && (!fresh || fresh.revision >= game.value!.revision)) game.value = fresh
      }
    } catch (cause) {
      if (!stopped && version === epoch) {
        pollError.value = true
        if (cause instanceof ApiError && cause.status === 401) showError(cause)
        if (cause instanceof ApiError && cause.status === 404) { game.value = null; view.value = 'library' }
      }
    } finally { if (!stopped) timer = setTimeout(poll, 1000) }
  }
  timer = setTimeout(poll, 1000)
}, { immediate: true })

onMounted(async () => {
  if (isModerator) { loading.value = false; return }
  if (isBuzzer) {
    try { if (buzzerToken) { buzzerName.value = (await api<{ name: string }>(`/buzzer/${buzzerToken}`)).name; buzzerExists.value = true } }
    catch (cause) { if (!(cause instanceof ApiError && [400, 404].includes(cause.status))) showError(cause) }
    finally { loading.value = false }
  } else { await loadSession() }
})
onUnmounted(() => { epoch++; clearTimeout(noticeTimer) })
</script>

<template>
  <div v-if="loading" class="loading-screen"><Clapperboard :size="36" /><LoaderCircle class="spin" :size="24" /><span>{{ t('loading') }}</span></div>

  <CheatsheetPage v-else-if="isModerator" :token="moderatorToken" :theme="theme" @toggle-theme="toggleTheme" />

  <main v-else-if="isBuzzer" class="buzzer-page">
    <button class="icon-button theme-floating" :aria-label="t('theme')" @click="toggleTheme"><Sun v-if="theme === 'dark'" /><Moon v-else /></button>
    <p v-if="!buzzerExists && !error" class="missing-team">{{ t('teamMissing') }}</p>
    <template v-else-if="buzzerExists">
      <Clapperboard class="buzzer-brand" :size="32" />
      <h1 class="buzzer-team-name">{{ buzzerName }}</h1>
      <button class="big-buzzer" :disabled="busy" @click="buzz">{{ t('buzzer') }}</button>
      <p class="buzzer-feedback" role="status">{{ buzzerFeedback }}</p>
    </template>
    <div v-if="error" class="error-banner" role="alert">{{ error }}<button @click="reloadPage">{{ t('retry') }}</button></div>
  </main>

  <div v-else-if="!username" class="login-page">
    <button class="icon-button theme-floating" :aria-label="t('theme')" @click="toggleTheme"><Sun v-if="theme === 'dark'" /><Moon v-else /></button>
    <div class="login-art"><div class="film-orbit orbit-one"></div><div class="film-orbit orbit-two"></div><div class="login-brand"><span class="brand-mark"><Clapperboard /></span>{{ t('app') }}<span class="brand-dot">.</span></div><div class="login-art-copy"><span class="eyebrow">{{ t('tagline') }}</span><h1>{{ t('heroTitle') }}<br /><em>{{ t('heroTitleAccent') }}</em></h1><p>{{ t('footer') }}</p></div><div class="art-ticket"><Film :size="36" /><span>100 · 200 · 300 · 400</span><Clapperboard :size="36" /></div></div>
    <div class="login-panel"><form class="login-form" @submit.prevent="login"><span class="eyebrow">{{ t('app') }}</span><h2>{{ t('loginTitle') }}</h2><p class="muted">{{ t('loginText') }}</p>
      <label>{{ t('username') }}<input v-model="credentials.username" name="username" autocomplete="username" required autofocus /></label>
      <label>{{ t('password') }}<input v-model="credentials.password" name="password" type="password" autocomplete="current-password" required /></label>
      <div v-if="error" class="error-banner" role="alert">{{ error }}</div>
      <button class="button primary login-submit" :disabled="busy"><LoaderCircle v-if="busy" class="spin" :size="18" />{{ t('login') }}<ArrowRight :size="18" /></button>
    </form></div>
  </div>

  <div v-else :class="['app-shell', { 'menu-collapsed': menuCollapsed }]">
    <aside class="sidebar">
      <a class="brand" href="/" @click.prevent="view = 'library'"><span class="brand-mark"><Clapperboard :size="23" /></span>{{ t('app') }}<span class="brand-dot">.</span></a>
      <div class="sidebar-group-label">{{ t('moderator') }}</div>
      <nav><button :class="['nav-item', { selected: view === 'library' }]" @click="view = 'library'"><Library :size="19" />{{ t('library') }}<span class="nav-count">{{ templates.length }}</span></button><button :class="['nav-item', { selected: view === 'game' }]" :disabled="!game || busy" @click="resumeGame"><Play :size="18" />{{ t('game') }}<span v-if="game && !game.finished" class="live-dot"></span></button><button :class="['nav-item', { selected: view === 'history' }]" :disabled="busy" @click="showHistory"><History :size="18" />{{ t('history') }}</button></nav>
      <div class="sidebar-bottom"><div class="sidebar-note"><Film :size="22" /><p>{{ t('heroBadge') }}</p><span>{{ t('footer') }}</span></div><button class="theme-button" @click="toggleTheme"><Sun v-if="theme === 'dark'" :size="18" /><Moon v-else :size="18" />{{ t(theme === 'dark' ? 'themeLight' : 'themeDark') }}</button><div class="profile"><span class="avatar">{{ username.slice(0, 1).toUpperCase() }}</span><span><strong>{{ username }}</strong><small>{{ t('moderator') }}</small></span><button class="icon-button" :aria-label="t('logout')" :disabled="busy" @click="logout"><LogOut :size="17" /></button></div></div>
    </aside>

    <div class="workspace">
      <header class="topbar">
        <div>
          <button class="icon-button menu-toggle" :aria-label="t(menuCollapsed ? 'showMenu' : 'hideMenu')" :aria-expanded="!menuCollapsed" @click="toggleMenu">
            <PanelLeftOpen v-if="menuCollapsed" :size="19" /><PanelLeftClose v-else :size="19" />
          </button>
          <span class="breadcrumb">{{ t('app') }}</span><span class="breadcrumb-slash">/</span><strong>{{ t(view) }}</strong>
        </div>
        <div class="topbar-actions">
          <span class="topbar-caption">{{ t('tagline') }}</span>
          <button v-if="view === 'library'" class="button primary compact" @click="editQuiz()"><Plus :size="17" />{{ t('newQuiz') }}</button>
          <button v-else class="icon-button" :aria-label="t('fullscreen')" @click="fullscreen"><Maximize :size="19" /></button>
          <button class="icon-button mobile-theme" :aria-label="t('theme')" @click="toggleTheme"><Sun v-if="theme === 'dark'" :size="19" /><Moon v-else :size="19" /></button>
        </div>
      </header>
      <nav class="mobile-navigation" :aria-label="t('moderator')">
        <button :class="{ selected: view === 'library' }" @click="view = 'library'"><Library :size="16" />{{ t('library') }}</button>
        <button :class="{ selected: view === 'game' }" :disabled="!game || busy" @click="resumeGame"><Play :size="15" />{{ t('game') }}</button>
        <button :class="{ selected: view === 'history' }" :disabled="busy" @click="showHistory"><History :size="15" />{{ t('history') }}</button>
        <button :aria-label="t('logout')" :disabled="busy" @click="logout"><LogOut :size="16" /></button>
      </nav>
      <div v-if="error" class="error-banner global-error" role="alert">{{ error }}<button class="icon-button" :aria-label="t('close')" @click="error = ''"><X :size="16" /></button></div>
      <div v-if="notice" class="toast" role="status"><Check :size="17" />{{ notice }}</div>

      <GameHistory v-if="view === 'history'" :entries="history" :busy="busy" @refresh="showHistory" />
      <main v-else-if="view === 'library'" class="library-page">
        <section class="hero"><div class="hero-copy"><span class="eyebrow"><span class="small-line"></span>{{ t('heroEyebrow') }}</span><h1>{{ t('heroTitle') }}<br /><em>{{ t('heroTitleAccent') }}</em></h1><p>{{ t('heroText') }}</p><div class="hero-note"><span class="tiny-star">✦</span>{{ t('heroBadge') }}</div></div><div class="hero-art" aria-hidden="true"><div class="art-ring"></div><div class="ticket ticket-back"><span>FILMQUIZ</span><Film :size="58" /></div><div class="ticket ticket-front"><div class="ticket-top">FILMQUIZ<span>{{ t('ticketAccess') }}</span></div><Clapperboard :size="70" :stroke-width="1.3" /><div class="ticket-rule"></div><span class="ticket-title">{{ t('ticketTitle') }}</span><div class="ticket-bottom"><span>100 / 200 / 300 / 400</span><span>✦</span></div></div><span class="art-spark spark-one">✦</span><span class="art-spark spark-two">+</span></div></section>

        <section v-if="game && !game.finished" class="resume-banner"><span class="resume-icon"><Play :size="20" fill="currentColor" /></span><div><h3>{{ t('resumeTitle') }}</h3><p>{{ game.quiz.title }} · {{ t('progress', { done: doneCount, total: game.done.flat().length }) }}</p></div><button class="button secondary" :disabled="busy" @click="resumeGame">{{ t('resume') }}<ArrowRight :size="17" /></button></section>

        <section class="quiz-library"><div class="section-heading"><div><h2>{{ t('yourQuizzes') }}<span class="count-pill">{{ templates.length }}</span></h2><p>{{ t('librarySubtitle') }}</p></div><span class="section-caption">{{ t('quizCount', { count: templates.length }) }}</span></div>
          <div class="quiz-grid"><article v-for="(quiz, index) in templates" :key="quiz.id" class="quiz-card"><div :class="['quiz-cover', `cover-${index % 4}`]"><div class="cover-grain"></div><span class="cover-label">{{ t('coverCollection') }}</span><div class="cover-symbol"><Film v-if="index % 2" :size="62" :stroke-width="1" /><Clapperboard v-else :size="62" :stroke-width="1" /></div><span class="cover-number">{{ String(index + 1).padStart(2, '0') }}</span><span :class="['status-badge', { draft: !quiz.valid }]"><span></span>{{ t(quiz.valid ? 'quizReady' : 'quizDraft') }}</span></div><div class="quiz-card-content"><h3>{{ quiz.title || t('quizDraft') }}</h3><div class="quiz-meta"><span><Library :size="14" />{{ templateStats(quiz).categories }} {{ t('categories') }}</span><span><Circle :size="5" fill="currentColor" />{{ templateStats(quiz).questions }} {{ t('questions') }}</span></div><div class="card-divider"></div><div class="card-actions"><button class="button card-play" :disabled="!quiz.valid || busy || hasActiveGame" :title="hasActiveGame ? t('error_active_game_exists') : undefined" @click="prepare(quiz)"><Play :size="16" fill="currentColor" />{{ t('start') }}</button><button class="icon-button" :aria-label="`${t('edit')}: ${quiz.title}`" @click="editQuiz(quiz)"><PencilLine :size="17" /></button><button class="icon-button delete-button" :aria-label="`${t('delete')}: ${quiz.title}`" @click="confirmation = { kind: 'delete', id: quiz.id }"><Trash2 :size="17" /></button></div></div></article>
          <button class="new-quiz-card" @click="editQuiz()"><span class="new-quiz-icon"><Plus :size="28" :stroke-width="1.5" /></span><h3>{{ t('newCardTitle') }}</h3><p>{{ t('newCardText') }}</p><span class="new-quiz-link">{{ t('create') }}<ArrowRight :size="16" /></span></button></div>
        </section><footer class="page-footer"><span>© {{ new Date().getFullYear() }} {{ t('app') }}</span><span>{{ t('footer') }}<span class="footer-star">✦</span></span></footer>
      </main>

      <main v-else-if="game?.finished" class="results-page"><span class="result-trophy"><Trophy :size="44" :stroke-width="1.3" /></span><span class="eyebrow">{{ t('finishEyebrow') }}</span><h1>{{ t('finishTitle') }}</h1><p class="muted">{{ t('finishText') }}</p><div class="results-list"><div v-for="team in ranked" :key="team.id" class="result-row"><span class="rank-number">{{ String(team.rank).padStart(2, '0') }}</span><div class="result-team"><div><strong>{{ team.name }}</strong><span>{{ team.score }} {{ t('points') }}</span></div><div class="result-track"><span class="result-zero" :style="{ left: `${team.zero}%` }"></span><span class="result-bar" :style="{ width: `${team.width}%`, left: `${team.left}%`, background: team.color }"></span></div></div></div></div><button class="button primary" @click="game = null; view = 'library'"><ArrowLeft :size="17" />{{ t('finishBack') }}</button></main>

      <main v-else-if="game" class="game-page">
        <div class="board-heading">
          <div><span class="eyebrow">{{ t('boardEyebrow') }}</span><h1>{{ game.quiz.title }}</h1><p>{{ t('boardHint') }}</p></div>
          <div class="board-controls">
            <span class="progress-pill">{{ t('progress', { done: doneCount, total: game.done.flat().length }) }}</span>
            <div class="button-group">
              <button class="icon-button" :aria-label="t('moderatorSheet')" :disabled="busy" @click="showModeratorQr"><BookOpen :size="19" /></button>
              <button class="icon-button delete-button" :aria-label="t('abort')" :disabled="busy" @click="requestAbort"><X :size="20" /></button>
            </div>
          </div>
        </div>
        <div class="board-scroll">
          <div class="question-board" :style="{ '--columns': game.quiz.categories.length, '--levels': points.length }">
            <div v-for="(category, c) in game.quiz.categories" :key="c" class="board-column">
              <div class="category-heading"><span>{{ String(c + 1).padStart(2, '0') }}</span><h2>{{ category.title }}</h2></div>
              <div v-for="(point, level) in points" :key="point" class="tile-wrap">
                <button :class="['question-tile', { done: game.done[c][level], 'tile-correct': outcome(c, level) === 'correct', 'tile-unanswered': outcome(c, level) === 'unanswered' }]"
                  :disabled="game.done[c][level] || busy"
                  :aria-label="`${category.title}, ${point} ${t('points')}${game.done[c][level] ? ', ' + t('completed') : ''}`"
                  @click="act('open', { category: c, level })">
                  <template v-if="game.done[c][level]">
                    <Check v-if="outcome(c, level) === 'correct'" :size="26" :aria-label="t('completedCorrect')" />
                    <CircleSlash v-else-if="outcome(c, level) === 'unanswered'" :size="25" :aria-label="t('completedUnanswered')" />
                    <Circle v-else :size="24" :aria-label="t('completed')" />
                  </template>
                  <template v-else><span>{{ point }}</span><small>{{ t('points') }}</small></template>
                </button>
                <button v-if="game.done[c][level]" class="icon-button tile-answer-button" :disabled="busy"
                  :aria-label="`${t('viewAnswer')}: ${category.title}, ${point} ${t('points')}`"
                  @click="showAnswer(c, level)"><Eye :size="16" /></button>
              </div>
            </div>
          </div>
        </div>
        <section class="score-section"><div class="score-heading"><span class="eyebrow">{{ t('teamsLabel') }}</span><p><QrCode :size="15" />{{ t('teamHint') }}</p></div><div class="score-grid"><button v-for="team in game.teams" :key="team.id" class="team-card" :style="{ '--team-color': team.color }" @click="showQr(team)"><span class="team-dot"></span><span class="team-card-name">{{ team.name }}</span><QrCode class="team-qr-icon" :size="18" /><strong>{{ team.score }}<small>{{ t('points') }}</small></strong></button></div></section>
      </main>
    </div>

    <QuizEditor v-if="editing" v-model="source" :label="t(editId ? 'editorTitle' : 'editorNew')"
      :busy="busy" :validity="validity" :error="error" @close="editing = false" @save="save" @validate="validate" />

    <Modal v-if="setup" :label="t('setupTitle')" @close="setup = null"><div class="modal-heading"><div><span class="eyebrow">{{ setup.title }}</span><h2>{{ t('setupTitle') }}</h2></div><button class="icon-button" :aria-label="t('close')" @click="setup = null"><X :size="20" /></button></div><p class="muted modal-intro">{{ t('setupText') }}</p><form @submit.prevent="start"><div class="team-inputs"><div v-for="(team, i) in teams" :key="i" class="team-input-row"><input v-model="team.color" class="color-input" type="color" :aria-label="`${t('teamColor')} ${i + 1}`" /><input v-model="team.name" :aria-label="`${t('teamName')} ${i + 1}`" :placeholder="t('teamNumber', { number: i + 1 })" /><button type="button" class="icon-button" :disabled="teams.length === 1" :aria-label="t('removeTeam')" @click="teams.splice(i, 1)"><X :size="18" /></button></div></div><button type="button" class="add-team" :disabled="teams.length >= 5" @click="teams.push({ name: t('teamNumber', { number: teams.length + 1 }), color: colors[teams.length] })"><Plus :size="17" />{{ t('addTeam') }}</button><div v-if="error" class="error-banner" role="alert">{{ error }}</div><div class="modal-actions"><button type="button" class="button ghost" @click="setup = null">{{ t('back') }}</button><button class="button primary" :disabled="busy"><Play :size="17" fill="currentColor" />{{ t('letsPlay') }}</button></div></form></Modal>

    <Modal v-if="game?.active && view === 'game'" :label="t('question')" :dismissible="false" wide>
      <div class="question-modal">
        <div class="question-topline"><span class="eyebrow">{{ game.quiz.categories[game.active.category].title }}</span><span class="question-value">{{ points[game.active.level] }} {{ t('points') }}</span></div>
        <div class="question-copy">
          <span class="question-label">{{ t(game.phase === 'revealed' ? 'answer' : 'question') }}</span><h2>{{ activeQuestion?.question }}</h2>
          <div v-if="activeQuestion?.hint_link" class="question-hint"><a :href="activeQuestion.hint_link" class="proof-link" target="_blank" rel="noopener noreferrer">{{ t('hint') }}<ExternalLink :size="16" /></a></div>
          <template v-if="game.phase === 'revealed'">
            <div class="answer-box">{{ activeQuestion?.answer }}</div>
            <a v-if="activeQuestion?.link" :href="activeQuestion.link" class="proof-link" target="_blank" rel="noopener noreferrer">{{ t('proof') }}<ExternalLink :size="16" /></a>
          </template>
          <div v-else-if="game.phase === 'buzzed' && winner" class="winner-panel" :style="{ '--team-color': winner.color }">
            <span class="winner-dot"></span>
            <div class="winner-headline"><h3>{{ t('buzzed', { team: winner.name }) }}</h3><button class="icon-button" :aria-label="t('moderatorSheet')" :disabled="busy" @click="showModeratorQr"><BookOpen :size="19" /></button></div>
            <p>{{ t('buzzedHint') }}</p>
            <div class="judgement-buttons">
              <button class="button correct-button" :disabled="busy" @click="act('correct')"><Check :size="20" />{{ t('correct') }}<small>+{{ points[game.active.level] }}</small></button>
              <button class="button wrong-button" :disabled="busy" @click="act('wrong')"><X :size="20" />{{ t('wrong') }}<small>−{{ points[game.active.level] }}</small></button>
            </div>
          </div>
          <div v-else class="buzzer-status"><span :class="['status-light', { paused: game.phase === 'judged' }]"></span>{{ t(game.phase === 'judged' ? 'judged' : 'waiting') }}</div>
          <section v-if="game.phase === 'open'" class="manual-team-selection" :aria-label="t('manualTeamLabel')">
            <p>{{ t('manualTeamLabel') }}</p>
            <div class="manual-team-buttons">
              <button v-for="team in game.teams" :key="team.id" class="button manual-team-button"
                :style="{ '--team-color': team.color }" :disabled="busy"
                :aria-label="t('selectTeam', { team: team.name })"
                @click="act('select_team', undefined, team.id)">
                <span class="team-dot"></span>{{ team.name }}
              </button>
            </div>
          </section>
        </div>
        <p v-if="pollError" class="poll-error" role="status">{{ t('pollError') }}</p>
        <div v-if="error" class="error-banner" role="alert">{{ error }}</div>
        <div class="question-actions">
          <button v-if="game.phase === 'revealed'" class="button primary" :disabled="busy" @click="act('next')">{{ t('next') }}<ArrowRight :size="17" /></button>
          <template v-else>
            <button class="button close-later-button" :disabled="busy" @click="act('close')">{{ t('closeLater') }}</button>
            <div class="button-group">
              <button class="button warning-button" :disabled="busy" @click="confirmDiscard"><TriangleAlert :size="17" />{{ t('discard') }}</button>
              <button class="button primary" :disabled="busy" @click="act('rebuzz')"><RotateCcw :size="17" />{{ t('rebuzz') }}</button>
            </div>
          </template>
        </div>
      </div>
    </Modal>

    <Modal v-if="qr" :label="qr.title" @close="qr = null">
      <div class="modal-heading"><div><span class="eyebrow">{{ qr.title }}</span><h2>{{ t(qr.kind === 'team' ? 'qrTitle' : 'moderatorSheet') }}</h2></div><button class="icon-button" :aria-label="t('close')" @click="qr = null"><X :size="20" /></button></div>
      <p class="muted modal-intro">{{ qr.text }}</p>
      <div class="qr-image"><img :src="qr.image" :alt="qr.title" width="320" height="320" /></div>
      <div class="qr-link-row"><a :href="qr.url" target="_blank" rel="noopener noreferrer" class="proof-link">{{ t(qr.kind === 'team' ? 'openBuzzer' : 'openCheatsheet') }}<ExternalLink :size="16" /></a></div>
      <div class="modal-actions qr-actions"><button class="button secondary" @click="copyLink"><Copy :size="16" />{{ t(copied ? 'copied' : 'copyLink') }}</button></div>
    </Modal>

    <Modal v-if="answerPreview" :label="t('answer')" @close="answerPreview = null">
      <div class="modal-heading"><div><span class="eyebrow">{{ answerPreview.category }} · {{ answerPreview.points }} {{ t('points') }}</span><h2>{{ t('answer') }}</h2></div><button class="icon-button" :aria-label="t('close')" @click="answerPreview = null"><X :size="20" /></button></div>
      <div class="answer-preview"><div class="answer-box">{{ answerPreview.answer }}</div><a v-if="answerPreview.link" :href="answerPreview.link" class="proof-link" target="_blank" rel="noopener noreferrer">{{ t('proof') }}<ExternalLink :size="16" /></a></div>
    </Modal>

    <Modal v-if="confirmation" :label="confirmationTitle" @close="confirmation = null">
      <div class="modal-heading"><h2><TriangleAlert v-if="confirmation.kind === 'discard'" class="warning-icon" :size="23" />{{ confirmationTitle }}</h2><button class="icon-button" :aria-label="t('close')" @click="confirmation = null"><X :size="20" /></button></div>
      <p class="muted modal-intro">{{ confirmationText }}</p>
      <div v-if="error" class="error-banner" role="alert">{{ error }}</div>
      <div class="modal-actions"><button class="button ghost" @click="confirmation = null">{{ t('cancel') }}</button><button class="button danger" :disabled="busy" @click="confirmAction">{{ t(confirmation.kind === 'discard' ? 'confirmDiscard' : confirmation.kind === 'delete' ? 'delete' : 'abort') }}</button></div>
    </Modal>
  </div>
</template>
