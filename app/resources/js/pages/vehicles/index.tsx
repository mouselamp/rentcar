import { Link, router } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { StatusBadge } from '@/components/badge';
import { Button } from '@/components/button';
import { Card } from '@/components/card';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { DataTable, type Column, type Sort } from '@/components/data-table';
import { Icon } from '@/components/icon';
import { PageHeader } from '@/components/page-header';
import { Pagination } from '@/components/pagination';
import { TextInput } from '@/components/text-input';
import AppLayout from '@/layouts/app-layout';
import { ownershipLabel } from '@/lib/labels';
import { useList } from '@/lib/use-list';
import type { ListFilters, Paginator } from '@/types';

interface VehicleRow {
    id: number;
    code: string;
    plate: string;
    brand: string;
    variant: string;
    vehicle_type: string | null;
    ownership: string;
    is_active: boolean;
}

interface Props {
    vehicles: Paginator<VehicleRow>;
    filters: ListFilters;
}

export default function VehiclesIndex({ vehicles, filters }: Props) {
    const { search, setSearch, loading, visit, goToPage } = useList('/vehicles', filters, vehicles);
    const [target, setTarget] = useState<VehicleRow | null>(null);
    const [deleting, setDeleting] = useState(false);

    const offset = (vehicles.current_page - 1) * vehicles.per_page;
    const columns: Column<VehicleRow>[] = [
        { key: 'no', header: 'No', width: 56, mobileHidden: true, render: (_row, index) => offset + index + 1 },
        {
            key: 'code',
            header: 'Kode',
            sortable: true,
            mobileSubtitle: true,
            render: (row) => <span className="font-medium">{row.code}</span>,
        },
        { key: 'plate', header: 'Plat', sortable: true, mobileTitle: true },
        { key: 'brand', header: 'Merek', sortable: true },
        { key: 'variant', header: 'Varian' },
        { key: 'vehicle_type', header: 'Tipe' },
        { key: 'ownership', header: 'Kepemilikan', render: (row) => ownershipLabel(row.ownership) },
        { key: 'is_active', header: 'Status', render: (row) => <StatusBadge active={row.is_active} /> },
    ];

    const searching = Boolean(filters.q);
    const empty = searching
        ? {
              icon: 'search' as const,
              title: `Tidak ada hasil untuk “${filters.q}”`,
              description: 'Periksa ejaan kata kunci atau coba plat atau kode kendaraan yang lain.',
              action: (
                  <Button size="sm" onClick={() => setSearch('')}>
                      Atur ulang pencarian
                  </Button>
              ),
          }
        : {
              icon: 'car' as const,
              title: 'Belum ada kendaraan',
              description: 'Kendaraan yang ditambahkan akan tampil di sini.',
              action: (
                  <Link href="/vehicles/create" className="contents">
                      <Button variant="primary" size="sm" icon="plus">
                          Tambah kendaraan
                      </Button>
                  </Link>
              ),
          };

    function confirmDelete() {
        if (!target) return;
        setDeleting(true);
        router.delete(`/vehicles/${target.id}`, {
            preserveScroll: true,
            onFinish: () => {
                setDeleting(false);
                setTarget(null);
            },
        });
    }

    return (
        <>
            <PageHeader
                title="Kendaraan"
                breadcrumb={['Master', 'Kendaraan']}
                actions={
                    <Link href="/vehicles/create" className="contents max-md:[&>button]:flex-1">
                        <Button variant="primary" icon="plus">
                            Tambah kendaraan
                        </Button>
                    </Link>
                }
            />
            <Card flush clip>
                <div className="flex flex-wrap items-center gap-3 border-b border-border px-4 py-3">
                    <label className="sr-only" htmlFor="vehicle-search">
                        Cari kendaraan
                    </label>
                    <div className="max-w-80 flex-[1_1_240px]">
                        <TextInput
                            id="vehicle-search"
                            size="sm"
                            icon="search"
                            placeholder="Cari plat atau kode…"
                            value={search}
                            maxLength={100}
                            onChange={(event) => setSearch(event.target.value)}
                            trailing={
                                search ? (
                                    <button
                                        type="button"
                                        aria-label="Hapus pencarian"
                                        className="rounded-sm text-ink-subtle hover:text-ink"
                                        onClick={() => setSearch('')}
                                    >
                                        <Icon name="x" size={14} />
                                    </button>
                                ) : undefined
                            }
                        />
                    </div>
                </div>
                <DataTable
                    caption="Daftar kendaraan"
                    columns={columns}
                    rows={vehicles.data}
                    rowKey={(row) => row.id}
                    rowLabel={(row) => row.plate}
                    sort={{ key: filters.sort, dir: filters.dir }}
                    onSort={(next: Sort) => visit({ sort: next.key, dir: next.dir })}
                    actions={(row) => [
                        { label: 'Ubah', icon: 'pencil', onSelect: () => router.visit(`/vehicles/${row.id}/edit`) },
                        { label: 'Hapus', icon: 'trash-2', danger: true, onSelect: () => setTarget(row) },
                    ]}
                    loading={loading}
                    loadingRows={10}
                    empty={empty}
                    mobile="cards"
                />
                <Pagination
                    total={vehicles.total}
                    page={vehicles.current_page}
                    perPage={vehicles.per_page}
                    onPageChange={goToPage}
                    onPerPageChange={(perPage) => visit({ per_page: perPage })}
                />
            </Card>
            <ConfirmDialog
                open={target !== null}
                title={`Hapus kendaraan ${target?.code ?? ''}?`}
                message={
                    target
                        ? `${target.plate} · ${target.brand} ${target.variant} tidak akan tampil lagi di daftar. Kode ${target.code} tidak dipakai ulang.`
                        : undefined
                }
                loading={deleting}
                onConfirm={confirmDelete}
                onCancel={() => setTarget(null)}
            />
        </>
    );
}

VehiclesIndex.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
