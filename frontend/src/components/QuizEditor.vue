<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { Check, Code, List, Plus, Trash2, TriangleAlert, X } from '@lucide/vue'
import Modal from './Modal.vue'
import { blankQuestion, readQuizDraft } from '../quizDraft'
import type { Quiz, Question } from '../types'
import { t } from '../i18n'

const props = defineProps<{ modelValue: string; label: string; busy: boolean; validity: boolean | null; error: string }>()
const emit = defineEmits<{ 'update:modelValue': [value: string]; close: []; save: []; validate: [] }>()
const id = useId()
const draft = computed(() => readQuizDraft(props.modelValue))
const mode = ref<'form' | 'json'>(draft.value ? 'form' : 'json')
const levels = computed(() => draft.value?.categories[0]?.questions.length ?? 4)
const pending = ref<{ kind: 'levels'; levels: number } | { kind: 'category'; index: number } | null>(null)

function update(change: (quiz: Quiz) => void) {
  if (!draft.value) return
  const quiz = structuredClone(draft.value)
  change(quiz)
  emit('update:modelValue', JSON.stringify(quiz, null, 2))
}
function switchMode(next: 'form' | 'json') {
  if (next === 'form') {
    if (!draft.value) return
    emit('update:modelValue', JSON.stringify(draft.value, null, 2))
  }
  mode.value = next
}
function input(event: Event) { return (event.target as HTMLInputElement | HTMLTextAreaElement).value }
function question(c: number, q: number, key: keyof Question, event: Event) {
  const value = input(event)
  update(quiz => {
    const item = quiz.categories[c].questions[q]
    if (key === 'link' || key === 'hint_link') item[key] = value || null
    else item[key] = value
  })
}
function hasContent(questions: Question[]) { return questions.some(item => item.question || item.answer || item.link || item.hint_link) }
function applyLevels(count: number) {
  update(quiz => {
    for (const category of quiz.categories) {
      category.questions = category.questions.slice(0, count)
      while (category.questions.length < count) category.questions.push(blankQuestion())
    }
  })
}
function changeLevels(event: Event) {
  const count = Number(input(event))
  ;(event.target as HTMLSelectElement).value = String(levels.value)
  if (count < levels.value && draft.value?.categories.some(category => hasContent(category.questions.slice(count)))) {
    pending.value = { kind: 'levels', levels: count }
  } else applyLevels(count)
}
function removeCategory(index: number) {
  const category = draft.value?.categories[index]
  if (!category || !draft.value || draft.value.categories.length < 2) return
  if (category.title || hasContent(category.questions)) pending.value = { kind: 'category', index }
  else update(quiz => { quiz.categories.splice(index, 1) })
}
function confirmRemoval() {
  const change = pending.value
  if (change?.kind === 'levels') applyLevels(change.levels)
  if (change?.kind === 'category') update(quiz => { quiz.categories.splice(change.index, 1) })
  pending.value = null
}
function format() {
  try { emit('update:modelValue', JSON.stringify(JSON.parse(props.modelValue), null, 2)) }
  catch { emit('validate') }
}
</script>

<template>
  <Modal :label="label" wide @close="emit('close')">
    <div class="modal-heading"><div><span class="eyebrow">{{ t('library') }}</span><h2>{{ label }}</h2></div><button class="icon-button" :aria-label="t('close')" @click="emit('close')"><X :size="20" /></button></div>
    <p class="muted modal-intro">{{ t('editorText') }}<br />{{ t('editorLevels') }}</p>
    <div class="editor-mode-row">
      <div class="editor-mode-tabs" role="tablist" :aria-label="t('editorView')">
        <button role="tab" :aria-selected="mode === 'form'" :disabled="!draft" @click="switchMode('form')"><List :size="16" />{{ t('formEditor') }}</button>
        <button role="tab" :aria-selected="mode === 'json'" @click="switchMode('json')"><Code :size="16" />{{ t('sourceEditor') }}</button>
      </div>
      <span v-if="validity !== null" :class="['validation', { invalid: !validity }]"><Check v-if="validity" :size="15" /><X v-else :size="15" />{{ t(validity ? 'valid' : 'invalid') }}</span>
    </div>
    <template v-if="mode === 'json'">
      <p v-if="!draft" class="editor-source-hint"><TriangleAlert :size="16" />{{ t('formUnavailable') }}</p>
      <label class="editor-source-label" :for="`${id}-json`">{{ t('jsonLabel') }}</label>
      <textarea :id="`${id}-json`" :value="modelValue" class="json-editor" spellcheck="false" autocomplete="off" @input="emit('update:modelValue', input($event))"></textarea>
    </template>
    <div v-else-if="draft" class="visual-editor">
      <div class="quiz-form-settings">
        <label :for="`${id}-title`">{{ t('quizTitle') }}<input :id="`${id}-title`" :value="draft.title" @input="event => update(quiz => { quiz.title = input(event) })" /></label>
        <label :for="`${id}-levels`">{{ t('difficultyLevels') }}<select :id="`${id}-levels`" :value="levels" @change="changeLevels"><option v-if="levels > 6" :value="levels" disabled>{{ levels }}</option><option v-for="n in 6" :key="n" :value="n">{{ n }} · {{ n === 1 ? '100' : `100–${n * 100}` }} {{ t('points') }}</option></select></label>
      </div>
      <section v-for="(category, c) in draft.categories" :key="c" class="category-editor">
        <div class="category-editor-heading">
          <label :for="`${id}-category-${c}`">{{ t('categoryNumber', { number: c + 1 }) }}<input :id="`${id}-category-${c}`" :value="category.title" @input="event => update(quiz => { quiz.categories[c].title = input(event) })" /></label>
          <button class="icon-button delete-button" :disabled="draft.categories.length <= 1" :aria-label="t('removeCategory', { number: c + 1 })" @click="removeCategory(c)"><Trash2 :size="18" /></button>
        </div>
        <details v-for="(item, q) in category.questions" :key="q" class="question-editor" :open="c === 0 && q === 0">
          <summary><span class="question-value">{{ (q + 1) * 100 }} {{ t('points') }}</span><span>{{ item.question || t('newQuestion') }}</span><Check v-if="item.question.trim() && item.answer.trim()" :size="15" class="question-filled" /></summary>
          <div class="question-editor-fields">
            <label :for="`${id}-question-${c}-${q}`">{{ t('questionText') }}<textarea :id="`${id}-question-${c}-${q}`" :value="item.question" rows="3" @input="question(c, q, 'question', $event)"></textarea></label>
            <label :for="`${id}-answer-${c}-${q}`">{{ t('answerText') }}<textarea :id="`${id}-answer-${c}-${q}`" :value="item.answer" rows="2" @input="question(c, q, 'answer', $event)"></textarea></label>
            <label :for="`${id}-link-${c}-${q}`">{{ t('proofLinkOptional') }}<input :id="`${id}-link-${c}-${q}`" :value="item.link ?? ''" type="url" placeholder="https://…" @input="question(c, q, 'link', $event)" /></label>
            <label :for="`${id}-hint-${c}-${q}`">{{ t('hintLinkOptional') }}<input :id="`${id}-hint-${c}-${q}`" :value="item.hint_link ?? ''" type="url" placeholder="https://…" @input="question(c, q, 'hint_link', $event)" /></label>
          </div>
        </details>
      </section>
      <button class="add-team" :disabled="draft.categories.length >= 6" @click="update(quiz => { quiz.categories.push({ title: '', questions: Array.from({ length: levels }, blankQuestion) }) })"><Plus :size="17" />{{ t('addCategory') }}</button>
    </div>
    <div v-if="error" class="error-banner" role="alert">{{ error }}</div>
    <div class="modal-actions"><div class="button-group"><button v-if="mode === 'json'" class="button ghost" @click="format">{{ t('format') }}</button><button class="button secondary" :disabled="busy" @click="emit('validate')">{{ t('validate') }}</button></div><button class="button primary" :disabled="busy" @click="emit('save')"><Check :size="17" />{{ t('save') }}</button></div>
  </Modal>
  <Modal v-if="pending" :label="t('removeEditorContentTitle')" @close="pending = null">
    <div class="modal-heading"><h2>{{ t('removeEditorContentTitle') }}</h2></div>
    <p class="muted modal-intro">{{ t(pending.kind === 'levels' ? 'removeLevelsText' : 'removeCategoryText') }}</p>
    <div class="modal-actions"><button class="button ghost" @click="pending = null">{{ t('cancel') }}</button><button class="button danger" @click="confirmRemoval">{{ t('removeContent') }}</button></div>
  </Modal>
</template>
