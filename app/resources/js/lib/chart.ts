export function axisLabelIndexes(count: number, maxLabels: number): number[] {
    if (count <= 0 || maxLabels <= 0) return [];
    const step = Math.ceil(count / maxLabels);
    const indexes = [];
    for (let index = count - 1; index >= 0; index -= step) indexes.push(index);
    return indexes.reverse();
}
