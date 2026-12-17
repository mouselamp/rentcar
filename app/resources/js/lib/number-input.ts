/** Raw number text ("1500000" or "1500000.5") for what the user typed, with "." as grouping and "," as decimal mark. */
export function rawNumber(text: string, decimals: number): string {
    const [whole, ...rest] = text.replace(/\./g, '').split(',');
    const digits = whole.replace(/\D/g, '').replace(/^0+(?=\d)/, '');
    if (decimals > 0 && rest.length > 0) {
        return `${digits || '0'}.${rest.join('').replace(/\D/g, '').slice(0, decimals)}`;
    }
    return digits;
}

/** The raw number text as shown in the field: dots between thousands and a decimal comma. */
export function displayNumber(raw: string): string {
    if (raw === '') return '';
    const [whole, fraction] = raw.split('.');
    return whole.replace(/\B(?=(\d{3})+(?!\d))/g, '.') + (fraction === undefined ? '' : `,${fraction}`);
}
