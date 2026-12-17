const numberFormat = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 20 });
const decimalRupiah = new Intl.NumberFormat('id-ID', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const jakartaDateTime = new Intl.DateTimeFormat('en-GB', {
    timeZone: 'Asia/Jakarta',
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h23',
});

export function formatNumber(n: number): string {
    return numberFormat.format(n);
}

export function formatRupiah(value: number | string): string {
    const amount = typeof value === 'string' && value.trim() === '' ? Number.NaN : Number(value);
    if (!Number.isFinite(amount)) return '—';
    return 'Rp ' + (Number.isInteger(amount) ? formatNumber(amount) : decimalRupiah.format(amount));
}

export function formatDate(iso: string | null): string {
    if (!iso || !/^\d{4}-\d{2}-\d{2}$/.test(iso)) return '—';
    return `${iso.slice(8)}/${iso.slice(5, 7)}/${iso.slice(0, 4)}`;
}

export function formatDateTime(iso: string | null): string {
    if (!iso) return '—';
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return '—';

    const parts = Object.fromEntries(jakartaDateTime.formatToParts(date).map(({ type, value }) => [type, value]));
    return `${parts.day}/${parts.month}/${parts.year} ${parts.hour}.${parts.minute}`;
}

export function parseDate(text: string): string | null {
    const dateParts = /^(\d{2})\/(\d{2})\/(\d{4})$/.exec(text);
    if (!dateParts) return null;
    const [, day, month, year] = dateParts;
    const iso = `${year}-${month}-${day}`;
    const parsed = new Date(`${iso}T00:00:00Z`);
    if (year === '0000' || Number.isNaN(parsed.getTime())) return null;
    return parsed.toISOString().startsWith(iso) ? iso : null;
}
