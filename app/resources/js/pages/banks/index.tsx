import { Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Button } from '@/components/button';
import { Card } from '@/components/card';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { DataTable, type Column, type Sort } from '@/components/data-table';
import { Icon } from '@/components/icon';
import { PageHeader } from '@/components/page-header';
import { Pagination } from '@/components/pagination';
import { TextInput } from '@/components/text-input';
import AppLayout from '@/layouts/app-layout';
import type { ListFilters, Paginator } from '@/types';

interface BankRow {
    id: number;
    code: string;
    name: string;
    branch_name: string;
    description: string | null;
}

interface Props {
    banks: Paginator<BankRow>;
    filters: ListFilters;
}

function listUrl(filters: ListFilters, changes: Partial<ListFilters>) {
    const next = { ...filters, ...changes };
    const params: Record<string, string | number> = { sort: next.sort, dir: next.dir, per_page: next.per_page };
    if (next.q) params.q = next.q;
    return params;
}

export default function BanksIndex({ banks, filters }: Props) {
    const [search, setSearch] = useState(filters.q ?? '');
    const [loading, setLoading] = useState(false);
    const [target, setTarget] = useState<BankRow | null>(null);
    const [deleting, setDeleting] = useState(false);
    const filtersRef = useRef(filters);
    filtersRef.current = filters;

    useEffect(() => {
        const offStart = router.on('start', () => setLoading(true));
        const offFinish = router.on('finish', () => setLoading(false));
        return () => {
            offStart();
            offFinish();
        };
    }, []);

    useEffect(() => {
        if (search.trim() === (filtersRef.current.q ?? '')) return;
        const timer = window.setTimeout(() => {
            router.get('/banks', listUrl(filtersRef.current, { q: search.trim() || null }), {
                preserveState: true,
                preserveScroll: true,
                replace: true,
            });
        }, 300);
        return () => window.clearTimeout(timer);
    }, [search]);

    function visit(changes: Partial<ListFilters>) {
        router.get('/banks', listUrl(filters, changes), { preserveState: true, preserveScroll: true });
    }

    const offset = (banks.current_page - 1) * banks.per_page;
    const columns: Column<BankRow>[] = [
        { key: 'no', header: 'No', width: 56, mobileHidden: true, render: (_row, index) => offset + index + 1 },
        {
            key: 'code',
            header: 'Kode',
            sortable: true,
            width: 128,
            mobileSubtitle: true,
            render: (row) => <span className="font-medium">{row.code}</span>,
        },
        { key: 'name', header: 'Nama bank', sortable: true, mobileTitle: true },
        { key: 'branch_name', header: 'Nama cabang', sortable: true },
        { key: 'description', header: 'Deskripsi', wrap: true },
    ];

    const searching = Boolean(filters.q);
    const empty = searching
        ? {
              icon: 'search' as const,
              title: `Tidak ada hasil untuk “${filters.q}”`,
              description: 'Periksa ejaan kata kunci atau coba kode atau nama bank yang lain.',
              action: (
                  <Button size="sm" onClick={() => setSearch('')}>
                      Atur ulang pencarian
                  </Button>
              ),
          }
        : {
              icon: 'landmark' as const,
              title: 'Belum ada bank',
              description: 'Bank yang ditambahkan akan tampil di sini.',
              action: (
                  <Link href="/banks/create" className="contents">
                      <Button variant="primary" size="sm" icon="plus">
                          Tambah bank
                      </Button>
                  </Link>
              ),
          };

    function confirmDelete() {
        if (!target) return;
        setDeleting(true);
        router.delete(`/banks/${target.id}`, {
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
                title="Bank"
                breadcrumb={['Master', 'Bank']}
                actions={
                    <Link href="/banks/create" className="contents max-md:[&>button]:flex-1">
                        <Button variant="primary" icon="plus">
                            Tambah bank
                        </Button>
                    </Link>
                }
            />
            <Card flush clip>
                <div className="flex flex-wrap items-center gap-3 border-b border-border px-4 py-3">
                    <label className="sr-only" htmlFor="bank-search">
                        Cari bank
                    </label>
                    <div className="max-w-80 flex-[1_1_240px]">
                        <TextInput
                            id="bank-search"
                            size="sm"
                            icon="search"
                            placeholder="Cari kode atau nama…"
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
                    caption="Daftar bank"
                    columns={columns}
                    rows={banks.data}
                    rowKey={(row) => row.id}
                    rowLabel={(row) => row.code}
                    sort={{ key: filters.sort, dir: filters.dir }}
                    onSort={(next: Sort) => visit({ sort: next.key, dir: next.dir })}
                    actions={(row) => [
                        { label: 'Ubah', icon: 'pencil', onSelect: () => router.visit(`/banks/${row.id}/edit`) },
                        { label: 'Hapus', icon: 'trash-2', danger: true, onSelect: () => setTarget(row) },
                    ]}
                    loading={loading}
                    empty={empty}
                    mobile="cards"
                />
                <Pagination
                    total={banks.total}
                    page={banks.current_page}
                    perPage={banks.per_page}
                    onPageChange={(page) =>
                        router.get(
                            '/banks',
                            { ...listUrl(filters, {}), page },
                            { preserveState: true, preserveScroll: true },
                        )
                    }
                    onPerPageChange={(perPage) => visit({ per_page: perPage })}
                />
            </Card>
            <ConfirmDialog
                open={target !== null}
                title={`Hapus bank ${target?.code ?? ''}?`}
                message={
                    target
                        ? `${target.name} · ${target.branch_name} tidak akan tampil lagi di daftar. Kode ${target.code} tidak dipakai ulang.`
                        : undefined
                }
                loading={deleting}
                onConfirm={confirmDelete}
                onCancel={() => setTarget(null)}
            />
        </>
    );
}

BanksIndex.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
