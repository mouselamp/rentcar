import { expect, it } from 'vite-plus/test';
import { axisLabelIndexes } from './chart';

it('spaces labels backwards from the final tick', () => {
    expect(axisLabelIndexes(12, 12)).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    expect(axisLabelIndexes(12, 6)).toEqual([1, 3, 5, 7, 9, 11]);
    expect(axisLabelIndexes(7, 3)).toEqual([0, 3, 6]);
});
