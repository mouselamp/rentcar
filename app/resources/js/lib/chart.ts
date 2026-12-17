export function axisLabelIndexes(count: number, maxLabels: number): number[] {
    if (count <= 0 || maxLabels <= 0) return [];
    const step = Math.ceil(count / maxLabels);
    const indexes = [];
    for (let index = count - 1; index >= 0; index -= step) indexes.push(index);
    return indexes.reverse();
}

const niceSteps = [1, 2, 2.5, 5, 10];

/** An axis maximum that is a whole number of readable steps, using at most four of them. */
export function niceScale(largest: number): { max: number; step: number } {
    if (!(largest > 0)) return { max: 4, step: 1 };
    const raw = largest / 4;
    const magnitude = 10 ** Math.floor(Math.log10(raw));
    const step = niceSteps.map((factor) => factor * magnitude).find((candidate) => candidate >= raw) ?? 10 * magnitude;
    return { max: Math.ceil(largest / step) * step, step };
}

const decimal = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 });

/** Axis numbers: plain up to 9.999, then "10 rb" (thousand) and "2 jt" (million). */
export function compactNumber(value: number): string {
    if (Math.abs(value) >= 1_000_000) return `${decimal.format(value / 1_000_000)} jt`;
    if (Math.abs(value) >= 10_000) return `${decimal.format(value / 1_000)} rb`;
    return new Intl.NumberFormat('id-ID').format(value);
}
