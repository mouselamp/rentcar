import { router } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';
import { Badge, ExpiryBadge, StatusBadge } from '@/components/badge';
import { Button, ButtonLink } from '@/components/button';
import { Card } from '@/components/card';
import { Combobox, type ComboboxOption } from '@/components/combobox';
import { DataTable, type Column } from '@/components/data-table';
import { DateInput } from '@/components/date-input';
import { Field } from '@/components/field';
import { FilterBar } from '@/components/filter-bar';
import { PageHeader } from '@/components/page-header';
import { Pagination } from '@/components/pagination';
import AppLayout from '@/layouts/app-layout';
import { formatDate, formatNumber } from '@/lib/format';
import type { Paginator } from '@/types';

interface Row {
    id: number;
    plate: string;
    vehicle_type: string | null;
    brand: string;
    variant: string;
    is_active: boolean;
    inactive_reason: string | null;
    registration_number: string;
    registration_expired: string;
    kir_expired: string | null;
    polis_number: string | null;
    insurer: string | null;
    end_date: string | null;
    last_km: number | null;
    last_km_date: string | null;
    booking_count: number;
}

interface Filters {
    status: 'active' | 'inactive' | null;
    vehicle_type_id: number | null;
    manufacture_id: number | null;
    warning_days: 30 | 60 | 90 | null;
    period_start: string | null;
    period_end: string | null;
}

interface Props {
    rows: Paginator<Row>;
    filters: Filters;
    options: { types: ComboboxOption[]; manufactures: ComboboxOption[] };
    today: string;
}

const PATH = '/reports/vehicle-status';
const ISO = /^\d{4}-\d{2}-\d{2}$/;
const statusOptions: ComboboxOption[] = [
    { value: 'all', label: 'Semua' },
    { value: 'active', label: 'Aktif' },
    { value: 'inactive', label: 'Non-Aktif' },
];
const warningOptions: ComboboxOption[] = [
    { value: '', label: 'Tanpa peringatan' },
    { value: 30, label: 'Dalam 30 hari' },
    { value: 60, label: 'Dalam 60 hari' },
    { value: 90, label: 'Dalam 90 hari' },
];

type Draft = {
    status: string;
    type: number | string;
    brand: number | string;
    warning: number | string;
    start: string;
    end: string;
};

function draftOf(filters: Filters): Draft {
    return {
        status: filters.status ?? 'all',
        type: filters.vehicle_type_id ?? '',
        brand: filters.manufacture_id ?? '',
        warning: filters.warning_days ?? '',
        start: filters.period_start ?? '',
        end: filters.period_end ?? '',
    };
}

function paramsOf(draft: Draft): Record<string, string | number> {
    const params: Record<string, string | number> = {};
    if (draft.status !== 'all') params.status = draft.status;
    if (draft.type !== '') params.vehicle_type_id = draft.type;
    if (draft.brand !== '') params.manufacture_id = draft.brand;
    if (draft.warning !== '') params.warning_days = draft.warning;
    if (ISO.test(draft.start) && ISO.test(draft.end)) {
        params.period_start = draft.start;
        params.period_end = draft.end;
    }
    return params;
}

function withAll(options: ComboboxOption[], label: string): ComboboxOption[] {
    return [{ value: '', label }, ...options];
}

export default function VehicleStatusReport({ rows, filters, options, today }: Props) {
    const [draft, setDraft] = useState(() => draftOf(filters));
    const [version, setVersion] = useState(0);
    const [loading, setLoading] = useState(false);
    const change = (patch: Partial<Draft>) => setDraft((current) => ({ ...current, ...patch }));

    useEffect(() => {
        // An out-of-range page (for example a stale bookmark) has no rows although the report is not empty.
        if (rows.data.length === 0 && rows.total > 0) {
            router.get(
                PATH,
                { ...paramsOf(draftOf(filters)), page: rows.last_page },
                { preserveState: true, preserveScroll: true, replace: true },
            );
        }
    }, [filters, rows.data.length, rows.total, rows.last_page]);

    useEffect(() => {
        const offStart = router.on('start', () => setLoading(true));
        const offFinish = router.on('finish', () => setLoading(false));
        return () => {
            offStart();
            offFinish();
        };
    }, []);

    function visit(params: Record<string, string | number>) {
        router.get(PATH, params, { preserveState: true, preserveScroll: true });
    }

    function reset() {
        setDraft(
            draftOf({
                ...filters,
                status: null,
                vehicle_type_id: null,
                manufacture_id: null,
                warning_days: null,
                period_start: null,
                period_end: null,
            }),
        );
        setVersion((value) => value + 1);
        visit({});
    }

    const applied = paramsOf(draftOf(filters));
    const query = new URLSearchParams(Object.entries(applied).map(([key, value]) => [key, String(value)])).toString();
    const exportHref = (format: 'pdf' | 'xlsx') => `${PATH}/${format}${query ? `?${query}` : ''}`;

    const label = (list: ComboboxOption[], value: number | null) =>
        list.find((option) => option.value === value)?.label;
    const periodReady = Boolean(filters.period_start && filters.period_end);
    const summary = [
        filters.status === 'active' ? 'Aktif' : filters.status === 'inactive' ? 'Non-Aktif' : 'Semua status',
        label(options.types, filters.vehicle_type_id),
        label(options.manufactures, filters.manufacture_id),
        filters.warning_days ? `Peringatan ${filters.warning_days} hari` : null,
        periodReady ? `${formatDate(filters.period_start).slice(0, 5)}–${formatDate(filters.period_end)}` : null,
    ]
        .filter(Boolean)
        .join(' · ');
    const activeCount = [
        filters.status,
        filters.vehicle_type_id,
        filters.manufacture_id,
        filters.warning_days,
        periodReady,
    ].filter(Boolean).length;

    const soonDays = filters.warning_days ?? 30;
    const expiry = (key: 'registration_expired' | 'kir_expired' | 'end_date') => (row: Row) => (
        <ExpiryBadge date={row[key]} today={today} soonDays={soonDays} />
    );
    const offset = (rows.current_page - 1) * rows.per_page;
    const columns: Column<Row>[] = [
        { key: 'no', header: 'No', render: (_row, index) => offset + index + 1 },
        {
            key: 'plate',
            header: 'Plat',
            sticky: true,
            render: (row) => <span className="font-medium">{row.plate}</span>,
        },
        { key: 'vehicle_type', header: 'Tipe' },
        {
            key: 'brand',
            header: 'Merek/Varian',
            render: (row) => (
                <span>
                    {row.brand}
                    <span className="block text-caption font-normal text-ink-subtle">{row.variant}</span>
                </span>
            ),
        },
        {
            key: 'is_active',
            header: 'Status',
            group: 'Status',
            render: (row) => <StatusBadge active={row.is_active} />,
        },
        { key: 'inactive_reason', header: 'Alasan', group: 'Status' },
        { key: 'registration_number', header: 'Nomor', group: 'STNK' },
        { key: 'registration_expired', header: 'Expired', group: 'STNK', render: expiry('registration_expired') },
        { key: 'kir_expired', header: 'Expired', group: 'KIR', render: expiry('kir_expired') },
        { key: 'polis_number', header: 'No. polis', group: 'Asuransi' },
        { key: 'insurer', header: 'Provider', group: 'Asuransi' },
        { key: 'end_date', header: 'Expired', group: 'Asuransi', render: expiry('end_date') },
        {
            key: 'last_km',
            header: 'KM',
            group: 'Kilometer',
            align: 'right',
            render: (row) => (row.last_km === null ? null : formatNumber(row.last_km)),
        },
        { key: 'last_km_date', header: 'Update', group: 'Kilometer', render: (row) => formatDate(row.last_km_date) },
        { key: 'booking_count', header: 'Pemakaian', align: 'right', render: (row) => formatNumber(row.booking_count) },
    ];

    return (
        <>
            <PageHeader
                title="Laporan Status Armada"
                breadcrumb={['Laporan', 'Status Armada']}
                badge={<Badge tone="info">{formatNumber(rows.total)} kendaraan</Badge>}
                actions={
                    <>
                        <ButtonLink href={exportHref('pdf')} icon="file-down">
                            Ekspor PDF
                        </ButtonLink>
                        <ButtonLink href={exportHref('xlsx')} icon="file-spreadsheet">
                            Ekspor XLSX
                        </ButtonLink>
                    </>
                }
            />
            <FilterBar
                key={version}
                summary={summary}
                activeCount={activeCount}
                loading={loading}
                onApply={() => visit(paramsOf(draft))}
                onReset={reset}
            >
                <Field label="Status" htmlFor="f-status">
                    <Combobox
                        id="f-status"
                        options={statusOptions}
                        value={draft.status}
                        onValueChange={(value) => change({ status: String(value ?? 'all') })}
                    />
                </Field>
                <Field label="Tipe kendaraan" htmlFor="f-type">
                    <Combobox
                        id="f-type"
                        options={withAll(options.types, 'Semua tipe')}
                        value={draft.type}
                        onValueChange={(value) => change({ type: value ?? '' })}
                        placeholder="Semua tipe"
                    />
                </Field>
                <Field label="Merek" htmlFor="f-brand">
                    <Combobox
                        id="f-brand"
                        options={withAll(options.manufactures, 'Semua merek')}
                        value={draft.brand}
                        onValueChange={(value) => change({ brand: value ?? '' })}
                        placeholder="Semua merek"
                    />
                </Field>
                <Field label="Peringatan" htmlFor="f-warn">
                    <Combobox
                        id="f-warn"
                        options={warningOptions}
                        value={draft.warning}
                        onValueChange={(value) => change({ warning: value ?? '' })}
                        placeholder="Tanpa peringatan"
                    />
                </Field>
                <Field label="Periode mulai" htmlFor="f-from">
                    <DateInput
                        key={`start-${version}`}
                        id="f-from"
                        defaultValue={draft.start}
                        onValueChange={(value) => change({ start: value })}
                    />
                </Field>
                <Field label="Periode akhir" htmlFor="f-to">
                    <DateInput
                        key={`end-${version}`}
                        id="f-to"
                        defaultValue={draft.end}
                        onValueChange={(value) => change({ end: value })}
                    />
                </Field>
            </FilterBar>
            <Card flush clip>
                <DataTable
                    caption="Status armada"
                    columns={columns}
                    rows={rows.data}
                    rowKey={(row) => row.id}
                    loading={loading}
                    loadingRows={10}
                    empty={{
                        icon: 'search',
                        title: 'Tidak ada kendaraan yang cocok',
                        description: 'Ubah atau atur ulang filter untuk melihat kendaraan lain.',
                        action: (
                            <Button size="sm" onClick={reset}>
                                Atur ulang filter
                            </Button>
                        ),
                    }}
                />
                <Pagination
                    total={rows.total}
                    page={rows.current_page}
                    perPage={rows.per_page}
                    perPageOptions={[25]}
                    onPageChange={(page) => visit({ ...applied, page })}
                />
            </Card>
        </>
    );
}

VehicleStatusReport.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
