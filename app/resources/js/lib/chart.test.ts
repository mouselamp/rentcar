import { expect, it } from 'vite-plus/test';
import { axisLabelIndexes } from './chart';

it('spaces labels backwards from the final tick', () => {
    expect(axisLabelIndexes(12, 12)).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    expect(axisLabelIndexes(12, 6)).toEqual([1, 3, 5, 7, 9, 11]);
    expect(axisLabelIndexes(7, 3)).toEqual([0, 3, 6]);
});

it('picks a readable axis maximum and step', async () => {
    const { niceScale } = await import('./chart');
    expect(niceScale(0)).toEqual({ max: 4, step: 1 });
    expect(niceScale(7)).toEqual({ max: 8, step: 2 });
    expect(niceScale(846)).toEqual({ max: 1000, step: 250 });
    expect(niceScale(1248)).toEqual({ max: 1500, step: 500 });
    expect(niceScale(37)).toEqual({ max: 40, step: 10 });
});

it('shortens large axis numbers from 10.000', async () => {
    const { compactNumber } = await import('./chart');
    expect(compactNumber(950)).toBe('950');
    expect(compactNumber(9_999)).toBe('9.999');
    expect(compactNumber(10_000)).toBe('10 rb');
    expect(compactNumber(25_500)).toBe('25,5 rb');
    expect(compactNumber(2_000_000)).toBe('2 jt');
});
