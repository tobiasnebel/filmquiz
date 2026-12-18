import type { Quiz, Question } from './types'

export const blankQuestion = (): Question => ({ question: '', answer: '', link: null, hint_link: null })

// Only known, representable fields are accepted here. Unsupported JSON stays
// untouched in the source editor instead of silently losing information.
export function readQuizDraft(source: string): Quiz | null {
  try {
    const root: unknown = JSON.parse(source)
    const object = (value: unknown): value is Record<string, unknown> =>
      !!value && typeof value === 'object' && !Array.isArray(value)
    const keys = (value: Record<string, unknown>, allowed: string[]) => Object.keys(value).every(key => allowed.includes(key))
    const text = (value: unknown) => value === undefined || typeof value === 'string'
    if (!object(root) || !keys(root, ['title', 'categories']) || !text(root.title)
      || (root.categories !== undefined && !Array.isArray(root.categories))) return null
    const categories = (root.categories ?? []) as unknown[]
    const result: Quiz = { title: String(root.title ?? ''), categories: [] }
    for (const value of categories) {
      if (!object(value) || !keys(value, ['title', 'questions']) || !text(value.title)
        || (value.questions !== undefined && !Array.isArray(value.questions))) return null
      const questions = (value.questions ?? []) as unknown[]
      const category: Quiz['categories'][number] = { title: String(value.title ?? ''), questions: [] }
      for (const question of questions) {
        if (!object(question) || !keys(question, ['question', 'answer', 'link', 'hint_link'])
          || !text(question.question) || !text(question.answer)
          || !(question.link === null || text(question.link))
          || !(question.hint_link === null || text(question.hint_link))) return null
        category.questions.push({ question: String(question.question ?? ''), answer: String(question.answer ?? ''),
          link: question.link as string | null | undefined ?? null,
          hint_link: question.hint_link as string | null | undefined ?? null })
      }
      result.categories.push(category)
    }
    if (!result.categories.length) result.categories.push({ title: '', questions: [] })
    const levels = Math.max(1, ...result.categories.map(category => category.questions.length))
    for (const category of result.categories) {
      while (category.questions.length < levels) category.questions.push(blankQuestion())
    }
    return result
  } catch { return null }
}
