import { expect, it } from 'vite-plus/test';
import { expiryState } from './expiry';

it('classifies deadlines using an inclusive 30-day warning window', () => {
    const today = '2026-12-16';
    expect(expiryState(null, today)).toBe('empty');
    expect(expiryState('2026-12-15', today)).toBe('expired');
    expect(expiryState('2026-12-16', today)).toBe('soon');
    expect(expiryState('2027-01-15', today)).toBe('soon');
    expect(expiryState('2027-01-16', today)).toBe('normal');
});
