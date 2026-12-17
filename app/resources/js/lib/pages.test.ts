import { expect, it } from 'vite-plus/test';
import { pageWindow } from './pages';

it('keeps the first, last, and neighboring pages visible', () => {
    expect(pageWindow(1, 1)).toEqual([1]);
    expect(pageWindow(3, 7)).toEqual([1, 2, 3, 4, 5, 6, 7]);
    expect(pageWindow(1, 9)).toEqual([1, 2, '…', 9]);
    expect(pageWindow(4, 9)).toEqual([1, 2, 3, 4, 5, '…', 9]);
    expect(pageWindow(5, 9)).toEqual([1, '…', 4, 5, 6, '…', 9]);
    expect(pageWindow(9, 9)).toEqual([1, '…', 8, 9]);
});
