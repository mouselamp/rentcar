export function pageWindow(current: number, last: number): (number | '…')[] {
    if (last <= 7) return Array.from({ length: last }, (_, index) => index + 1);

    const pages: (number | '…')[] = [1];
    const start = Math.max(2, current - 1);
    const end = Math.min(last - 1, current + 1);

    if (start === 3) pages.push(2);
    if (start > 3) pages.push('…');
    for (let page = start; page <= end; page++) pages.push(page);
    if (end === last - 2) pages.push(last - 1);
    if (end < last - 2) pages.push('…');
    pages.push(last);

    return pages;
}
