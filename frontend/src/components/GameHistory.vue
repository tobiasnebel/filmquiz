<script setup lang="ts">
import { History, RotateCcw } from '@lucide/vue'
import type { GameResult } from '../types'
import { rankTeams } from '../ranking'
import { t } from '../i18n'

defineProps<{ entries: GameResult[] | null; busy: boolean }>()
defineEmits<{ refresh: [] }>()
const date = new Intl.DateTimeFormat('de-DE', { dateStyle: 'medium', timeStyle: 'short' })
</script>

<template>
  <main class="history-page">
    <div class="section-heading">
      <div><h1>{{ t('history') }}</h1><p>{{ t('historyText') }}</p></div>
      <button class="button secondary" :disabled="busy" @click="$emit('refresh')"><RotateCcw :size="16" />{{ t('refresh') }}</button>
    </div>
    <p v-if="busy" class="history-empty" role="status">{{ t('loading') }}</p>
    <p v-else-if="entries === null" class="history-empty">{{ t('historyUnavailable') }}</p>
    <div v-else-if="!entries.length" class="history-empty"><History :size="32" /><p>{{ t('historyEmpty') }}</p></div>
    <div v-else class="history-list">
      <article v-for="entry in entries" :key="entry.id" class="history-card">
        <header><h2>{{ entry.quiz_title }}</h2><time :datetime="entry.finished_at">{{ date.format(new Date(entry.finished_at)) }}</time></header>
        <ol class="results-list">
          <li v-for="(team, index) in rankTeams(entry.teams)" :key="index" class="result-row">
            <span class="rank-number" :aria-label="`${t('rank')} ${team.rank}`">{{ String(team.rank).padStart(2, '0') }}</span>
            <div class="result-team"><div><strong>{{ team.name }}</strong><span>{{ team.score }} {{ t('points') }}</span></div>
              <div class="result-track" aria-hidden="true"><span class="result-zero" :style="{ left: `${team.zero}%` }"></span><span class="result-bar" :style="{ width: `${team.width}%`, left: `${team.left}%` }"></span></div>
            </div>
          </li>
        </ol>
      </article>
    </div>
  </main>
</template>
