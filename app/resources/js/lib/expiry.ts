export type ExpiryState = 'empty' | 'expired' | 'soon' | 'normal';

const dayInMilliseconds = 86_400_000;

export function expiryState(date: string | null, today: string, soonDays = 30): ExpiryState {
    if (!date) return 'empty';
    const difference = Date.parse(date + 'T00:00:00Z') - Date.parse(today + 'T00:00:00Z');
    if (Number.isNaN(difference)) return 'empty';
    if (difference < 0) return 'expired';
    return difference <= soonDays * dayInMilliseconds ? 'soon' : 'normal';
}
