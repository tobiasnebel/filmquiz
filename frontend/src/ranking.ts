export function rankTeams<T extends { score: number }>(teams: T[]) {
  const sorted = [...teams].sort((a, b) => b.score - a.score)
  const minimum = Math.min(0, ...sorted.map(team => team.score))
  const maximum = Math.max(0, ...sorted.map(team => team.score))
  const range = Math.max(1, maximum - minimum)
  const zero = -minimum / range * 100
  return sorted.map(team => ({ ...team, rank: sorted.findIndex(other => other.score === team.score) + 1,
    width: Math.abs(team.score) / range * 100,
    left: team.score >= 0 ? zero : (team.score - minimum) / range * 100, zero }))
}
