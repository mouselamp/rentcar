import { Link, usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { ExpiryBadge } from '@/components/badge';
import { BarList } from '@/components/bar-list';
import { Card } from '@/components/card';
import { ChartCard } from '@/components/chart-card';
import { ColumnChart } from '@/components/column-chart';
import { DataTable } from '@/components/data-table';
import { PageHeader } from '@/components/page-header';
import { SegmentedControl } from '@/components/segmented-control';
import { StatTile } from '@/components/stat-tile';
import AppLayout from '@/layouts/app-layout';
import { formatDate, formatNumber } from '@/lib/format';
import type { SharedProps } from '@/types';

type DocCounts = { stnk: number; kir: number; insurance: number };
type Slice = { label: string; count: number };
type Document = 'stnk' | 'kir' | 'insurance';

interface DashboardProps {
    today: string;
    kpi: {
        vehicles: { active: number; total: number };
        inactive: number;
        documents: { dueSoon: number; overdue: number };
        bookings: { last30: number; previous30: number };
        idle30: number;
    };
    bookingsByMonth: { month: string; count: number }[];
    composition: { type: Slice[]; brand: Slice[]; owner: Slice[] };
    expirySchedule: { overdue: DocCounts; months: ({ month: string } & DocCounts)[] };
    nearestExpiring: { vehicleId: number; plate: string; document: Document; date: string }[];
}

const monthNames = ['Jan', 'Feb', 'Mar', 'Apr', 'Mei', 'Jun', 'Jul', 'Agu', 'Sep', 'Okt', 'Nov', 'Des'];
const documentNames: Record<Document, string> = { stnk: 'STNK', kir: 'KIR', insurance: 'Asuransi' };
const groups = [
    { value: 'type', label: 'Tipe' },
    { value: 'brand', label: 'Merek' },
    { value: 'owner', label: 'Kepemilikan' },
] as const;
type Group = (typeof groups)[number]['value'];

const percent = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1, signDisplay: 'always' });
const longDate = new Intl.DateTimeFormat('id-ID', { weekday: 'long', timeZone: 'UTC' });

const monthLabel = (month: string) => monthNames[Number(month.slice(5)) - 1];
const monthYear = (month: string) => `${monthLabel(month)} ${month.slice(0, 4)}`;

function daysLeft(date: string, today: string) {
    const days = Math.round((Date.parse(`${date}T00:00:00Z`) - Date.parse(`${today}T00:00:00Z`)) / 86_400_000);
    return days === 0 ? 'hari ini' : `${formatNumber(days)} hari lagi`;
}

export default function Dashboard({
    today,
    kpi,
    bookingsByMonth,
    composition,
    expirySchedule,
    nearestExpiring,
}: DashboardProps) {
    const { auth } = usePage<SharedProps>().props;
    const [group, setGroup] = useState<Group>('type');

    const { vehicles, documents, bookings } = kpi;
    const change =
        bookings.previous30 > 0 ? ((bookings.last30 - bookings.previous30) / bookings.previous30) * 100 : null;

    const monthCategories = bookingsByMonth.map((item) => monthLabel(item.month));
    const monthNotes = bookingsByMonth.map((_, index) =>
        index === bookingsByMonth.length - 1 ? `s.d. ${formatDate(today)}, berjalan` : undefined,
    );
    const current = bookingsByMonth[bookingsByMonth.length - 1];
    const first = bookingsByMonth[0];

    const slices = composition[group];
    const compositionItems = slices.map((slice) => ({
        label: slice.label,
        value: slice.count,
        other: slice.label === 'Lainnya',
    }));
    const fleetTotal = slices.reduce((sum, slice) => sum + slice.count, 0);

    const scheduleCategories = ['Lewat', ...expirySchedule.months.map((item) => monthLabel(item.month))];
    const scheduleRows: ({ label: string; note: string } & DocCounts)[] = [
        { label: 'Lewat', note: 'sudah expired', ...expirySchedule.overdue },
        ...expirySchedule.months.map((item, index) => ({
            label: monthLabel(item.month),
            note: index === 0 ? `${formatDate(today)}–akhir bulan ${item.month.slice(0, 4)}` : item.month.slice(0, 4),
            stnk: item.stnk,
            kir: item.kir,
            insurance: item.insurance,
        })),
    ];
    const scheduleTotals = scheduleRows.map((row) => row.stnk + row.kir + row.insurance);
    const busiest = scheduleTotals.indexOf(Math.max(...scheduleTotals.slice(1)), 1);
    const scheduleSeries = (['stnk', 'kir', 'insurance'] as const).map((key) => ({
        name: documentNames[key],
        values: scheduleRows.map((row) => row[key]),
    }));

    return (
        <div className="rc-stack">
            <PageHeader
                title="Dashboard"
                description={`Selamat datang, ${auth.user?.username}. Data per ${longDate.format(new Date(`${today}T00:00:00Z`))}, ${formatDate(today)}.`}
                className="mb-0!"
            />
            <div className="rc-grid-kpi">
                <StatTile
                    label="Kendaraan aktif"
                    icon="car"
                    value={vehicles.active}
                    unit={`/ ${formatNumber(vehicles.total)}`}
                    note={`${formatNumber(kpi.inactive)} non-aktif`}
                    meter={{
                        value: vehicles.active,
                        max: vehicles.total,
                        label: `${formatNumber(vehicles.active)} dari ${formatNumber(vehicles.total)} kendaraan aktif`,
                    }}
                />
                <StatTile
                    label="Dokumen expired ≤ 30 hari"
                    icon="file-text"
                    value={documents.dueSoon}
                    unit="dokumen"
                    status={
                        documents.overdue > 0
                            ? {
                                  tone: 'danger',
                                  icon: 'triangle-alert',
                                  text: `${formatNumber(documents.overdue)} sudah lewat`,
                              }
                            : { tone: 'success', icon: 'circle-check', text: 'Tidak ada yang sudah lewat' }
                    }
                    note="STNK, KIR, dan asuransi"
                />
                <StatTile
                    label="Booking 30 hari terakhir"
                    icon="calendar"
                    value={bookings.last30}
                    delta={
                        change === null
                            ? undefined
                            : {
                                  text: `${percent.format(change)}%`,
                                  direction: change >= 0 ? 'up' : 'down',
                                  good: change >= 0,
                                  period: 'vs 30 hari sebelumnya',
                              }
                    }
                    note={change === null ? 'Belum ada pembanding 30 hari sebelumnya' : undefined}
                    trend={bookingsByMonth.map((item) => item.count)}
                    trendLabel="Tren booking 12 bulan"
                />
                <StatTile
                    label="Tanpa booking 30 hari"
                    icon="inbox"
                    value={kpi.idle30}
                    unit="kendaraan"
                    note={`dari ${formatNumber(vehicles.active)} kendaraan aktif`}
                />
            </div>

            <div className="rc-grid-2-1">
                <ChartCard
                    title="Booking per bulan"
                    description={`${monthYear(first.month)} – ${monthYear(current.month)} · jumlah booking yang tidak dihapus`}
                    footnote={`* ${monthLabel(current.month)} masih berjalan (s.d. ${formatDate(today)}).`}
                    table={{
                        caption: 'Booking per bulan',
                        columns: [
                            { key: 'month', header: 'Bulan' },
                            { key: 'count', header: 'Booking', align: 'right' },
                        ],
                        rows: bookingsByMonth.map((item, index) => ({
                            month: `${monthYear(item.month)}${monthNotes[index] ? ` (${monthNotes[index]})` : ''}`,
                            count: formatNumber(item.count),
                        })),
                    }}
                >
                    <ColumnChart
                        categories={monthCategories}
                        series={[{ name: 'booking', values: bookingsByMonth.map((item) => item.count) }]}
                        notes={monthNotes}
                        mutedIndexes={[bookingsByMonth.length - 1]}
                        unit="booking"
                        ariaLabel="Booking per bulan"
                    />
                </ChartCard>
                <ChartCard
                    title="Komposisi armada"
                    description={`${formatNumber(fleetTotal)} kendaraan`}
                    toolbar={
                        <SegmentedControl
                            size="sm"
                            aria-label="Kelompokkan menurut"
                            options={[...groups]}
                            value={group}
                            onChange={setGroup}
                        />
                    }
                    table={{
                        caption: 'Komposisi armada',
                        columns: [
                            { key: 'label', header: 'Kelompok' },
                            { key: 'count', header: 'Kendaraan', align: 'right' },
                        ],
                        rows: slices.map((slice) => ({ label: slice.label, count: formatNumber(slice.count) })),
                    }}
                >
                    <BarList items={compositionItems} unit="kendaraan" ariaLabel="Komposisi armada" />
                </ChartCard>
            </div>

            <div className="rc-grid-3-2">
                <ChartCard
                    title="Jadwal dokumen expired"
                    description="Yang sudah lewat, lalu 6 bulan ke depan"
                    legend={scheduleSeries.map((item) => ({ name: item.name }))}
                    table={{
                        caption: 'Jadwal dokumen expired',
                        columns: [
                            { key: 'label', header: 'Bulan' },
                            { key: 'stnk', header: 'STNK', align: 'right' },
                            { key: 'kir', header: 'KIR', align: 'right' },
                            { key: 'insurance', header: 'Asuransi', align: 'right' },
                            { key: 'total', header: 'Total', align: 'right' },
                        ],
                        rows: scheduleRows.map((row, index) => ({
                            label: `${row.label} (${row.note})`,
                            stnk: row.stnk,
                            kir: row.kir,
                            insurance: row.insurance,
                            total: scheduleTotals[index],
                        })),
                    }}
                >
                    <ColumnChart
                        categories={scheduleCategories}
                        series={scheduleSeries}
                        notes={scheduleRows.map((row) => row.note)}
                        mutedIndexes={[0]}
                        labelIndexes={[...new Set([0, busiest])]}
                        dividerAfter={0}
                        unit="dokumen"
                        ariaLabel="Jadwal dokumen expired"
                    />
                </ChartCard>
                <Card title="Paling dekat expired" flush clip footer={undefined}>
                    <DataTable
                        caption="Lima dokumen paling dekat expired"
                        mobile="cards"
                        rowKey={(row) => `${row.vehicleId}-${row.document}`}
                        rows={nearestExpiring}
                        empty={{ icon: 'circle-check', title: 'Tidak ada dokumen yang akan expired' }}
                        columns={[
                            {
                                key: 'plate',
                                header: 'Kendaraan',
                                mobileTitle: true,
                                render: (row) => (
                                    <span>
                                        <span className="font-medium">{row.plate}</span>
                                        <span className="block text-caption font-normal text-ink-subtle">
                                            {documentNames[row.document]}
                                        </span>
                                    </span>
                                ),
                            },
                            {
                                key: 'date',
                                header: 'Expired',
                                align: 'right',
                                render: (row) => (
                                    <span className="inline-flex flex-col items-end">
                                        <ExpiryBadge date={row.date} today={today} soonDays={30} />
                                        <span className="text-caption font-normal text-ink-subtle">
                                            {daysLeft(row.date, today)}
                                        </span>
                                    </span>
                                ),
                            },
                        ]}
                    />
                    <div className="border-t border-border px-4 py-3">
                        <Link href="/reports/vehicle-status" className="text-label text-primary-ink hover:underline">
                            Lihat Laporan Status Armada
                        </Link>
                    </div>
                </Card>
            </div>
        </div>
    );
}

Dashboard.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
