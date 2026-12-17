import { describe, expect, it } from 'vite-plus/test';
import { displayNumber, rawNumber } from './number-input';

describe('rawNumber', () => {
    it('strips thousands separators and non-digits', () => {
        expect(rawNumber('1.500.000', 0)).toBe('1500000');
        expect(rawNumber('12ab34', 0)).toBe('1234');
    });

    it('drops leading zeros but keeps a single zero', () => {
        expect(rawNumber('007', 0)).toBe('7');
        expect(rawNumber('0', 0)).toBe('0');
    });

    it('reads the decimal comma only when decimals are allowed', () => {
        expect(rawNumber('1.500.000,5', 2)).toBe('1500000.5');
        expect(rawNumber('1.500.000,567', 2)).toBe('1500000.56');
        expect(rawNumber(',5', 2)).toBe('0.5');
        expect(rawNumber('12,5', 0)).toBe('12');
    });

    it('returns an empty string for empty input', () => {
        expect(rawNumber('', 0)).toBe('');
        expect(rawNumber('abc', 0)).toBe('');
    });
});

describe('displayNumber', () => {
    it('groups thousands with dots and uses a decimal comma', () => {
        expect(displayNumber('1500000')).toBe('1.500.000');
        expect(displayNumber('1500000.50')).toBe('1.500.000,50');
        expect(displayNumber('999')).toBe('999');
        expect(displayNumber('')).toBe('');
    });
});
