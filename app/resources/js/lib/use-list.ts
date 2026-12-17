import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type { ListFilters } from '@/types';

export function listParams(filters: ListFilters, changes: Partial<ListFilters> = {}) {
    const next = { ...filters, ...changes };
    const params: Record<string, string | number> = { sort: next.sort, dir: next.dir, per_page: next.per_page };
    if (next.q) params.q = next.q;
    return params;
}

/** Search (debounced), sorting, paging and the loading flag shared by every list page. */
export function useList(path: string, filters: ListFilters) {
    const [search, setSearch] = useState(filters.q ?? '');
    const [loading, setLoading] = useState(false);
    const latest = useRef(filters);
    latest.current = filters;

    useEffect(() => {
        const offStart = router.on('start', () => setLoading(true));
        const offFinish = router.on('finish', () => setLoading(false));
        return () => {
            offStart();
            offFinish();
        };
    }, []);

    useEffect(() => {
        if (search.trim() === (latest.current.q ?? '')) return;
        const timer = window.setTimeout(() => {
            router.get(path, listParams(latest.current, { q: search.trim() || null }), {
                preserveState: true,
                preserveScroll: true,
                replace: true,
            });
        }, 300);
        return () => window.clearTimeout(timer);
    }, [path, search]);

    return {
        search,
        setSearch,
        loading,
        visit: (changes: Partial<ListFilters>) => {
            router.get(path, listParams(filters, changes), { preserveState: true, preserveScroll: true });
        },
        goToPage: (page: number) => {
            router.get(path, { ...listParams(filters), page }, { preserveState: true, preserveScroll: true });
        },
    };
}
