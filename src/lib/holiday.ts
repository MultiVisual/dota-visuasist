/** Days left until New Year, shown from the 1st of December to the 7th of January. */
export function newYear(now: Date): { days: number } | null {
  const month = now.getMonth();
  if (month === 0 && now.getDate() <= 7) return { days: 0 };
  if (month !== 11) return null;
  return { days: 32 - now.getDate() };
}
