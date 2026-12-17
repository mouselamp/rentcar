import { describe, expect, it } from 'vite-plus/test';
import { formatDate, formatDateTime, formatNumber, formatRupiah, parseDate } from './format';

describe('Indonesian number and date formats', () => {
    it('formats numbers and rupiah', () => {
        expect(formatNumber(125000)).toBe('125.000');
        expect(formatRupiah(1250000)).toBe('Rp 1.250.000');
        expect(formatRupiah('1250000.50')).toBe('Rp 1.250.000,50');
    });

    it('formats dates and converts timestamps to Jakarta time', () => {
        expect(formatDate('2027-03-14')).toBe('14/03/2027');
        expect(formatDate(null)).toBe('—');
        expect(formatDateTime('2026-12-16T09:09:27Z')).toBe('16/12/2026 16.09');
        expect(formatDateTime('2026-12-31T18:00:00Z')).toBe('01/01/2027 01.00');
    });

    it('parses only valid, zero-padded dates', () => {
        expect(parseDate('14/03/2027')).toBe('2027-03-14');
        expect(parseDate('31/02/2027')).toBeNull();
        expect(parseDate('1/3/2027')).toBeNull();
    });
});
