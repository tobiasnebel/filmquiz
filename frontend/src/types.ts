export interface Question { question: string; answer: string; link?: string | null; hint_link?: string | null }
export interface GameResult { id: string; finished_at: string; quiz_title: string; teams: { name: string; score: number }[] }
export interface Quiz { title: string; categories: { title: string; questions: Question[] }[] }
export interface Template { id: string; title: string; source: string; valid: boolean; updated_at: string }
export interface TeamInput { name: string; color: string }
export interface Team extends TeamInput { id: string; token: string; score: number }
export interface Cell { category: number; level: number }
export interface Game {
  id: string; quiz: Quiz; teams: Team[]; done: boolean[][]; active: Cell | null;
  outcomes: ('correct' | 'unanswered' | null)[][];
  round_id: string; phase: 'closed' | 'open' | 'buzzed' | 'judged' | 'revealed';
  winner: string | null; finished: boolean; revision: number
}
export interface BuzzerState { round_id: string; phase: Game['phase']; team: Team | null; revision: number }
