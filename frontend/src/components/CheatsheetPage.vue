<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { BookOpen, ExternalLink, Eye, LoaderCircle, Moon, Sun } from '@lucide/vue'
import { api, ApiError } from '../api'
import { t } from '../i18n'

const props = defineProps<{ token?: string; theme: string }>()
const emit = defineEmits<{ toggleTheme: [] }>()
interface Sheet {
  title: string
  categories: { title: string; questions: { points: number; question: string; answer: string; link: string | null }[] }[]
}
const loading = ref(true)
const busy = ref(false)
const missing = ref(false)
const error = ref('')
const title = ref('')
const sheet = ref<Sheet | null>(null)

function failed(cause: unknown) {
  if (cause instanceof ApiError && [400, 404].includes(cause.status)) { missing.value = true; sheet.value = null }
  else error.value = t(cause instanceof ApiError ? `error_${cause.code}` : 'error_server_error')
}
async function load() {
  loading.value = true; error.value = ''
  try {
    if (!props.token) { missing.value = true; return }
    title.value = (await api<{ title: string }>(`/moderator/${props.token}`)).title
  } catch (cause) { failed(cause) } finally { loading.value = false }
}
async function reveal() {
  busy.value = true; error.value = ''
  try { sheet.value = await api<Sheet>(`/moderator/${props.token}/answers`) }
  catch (cause) { failed(cause) } finally { busy.value = false }
}
onMounted(load)
</script>

<template>
  <main class="cheatsheet-page">
    <button class="icon-button theme-floating" :aria-label="t('theme')" @click="emit('toggleTheme')"><Sun v-if="theme === 'dark'" /><Moon v-else /></button>
    <div v-if="loading" class="cheatsheet-gate"><LoaderCircle class="spin" :size="26" /><span>{{ t('loading') }}</span></div>
    <p v-else-if="missing" class="cheatsheet-missing">{{ t('cheatsheetMissing') }}</p>
    <template v-else>
      <header class="cheatsheet-heading"><BookOpen :size="30" /><span class="eyebrow">{{ t('cheatsheetEyebrow') }}</span><h1>{{ title }}</h1></header>
      <div v-if="!sheet" class="cheatsheet-gate"><p class="muted">{{ t('cheatsheetIntro') }}</p><button class="button primary" :disabled="busy || !title" @click="reveal"><Eye :size="18" />{{ t('revealCheatsheet') }}</button></div>
      <div v-else class="cheatsheet-categories"><section v-for="(category, c) in sheet.categories" :key="c" class="cheatsheet-category"><h2>{{ category.title }}</h2><article v-for="(question, q) in category.questions" :key="q" class="cheatsheet-question"><span class="question-value">{{ question.points }} {{ t('points') }}</span><h3>{{ question.question }}</h3><p class="cheatsheet-answer">{{ question.answer }}</p><a v-if="question.link" :href="question.link" target="_blank" rel="noopener noreferrer" class="proof-link">{{ t('proof') }}<ExternalLink :size="15" /></a></article></section></div>
      <div v-if="error" class="error-banner" role="alert">{{ error }}<button @click="sheet ? reveal() : load()">{{ t('retry') }}</button></div>
    </template>
  </main>
</template>
