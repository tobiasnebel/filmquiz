import { parse } from 'yaml'
import source from './locales/de.yaml?raw'

const messages = parse(source) as Record<string, string>
export function t(key: string, values: Record<string, string | number> = {}): string {
  return Object.entries(values).reduce((text, [name, value]) =>
    text.replaceAll(`{${name}}`, String(value)), messages[key] ?? key)
}
