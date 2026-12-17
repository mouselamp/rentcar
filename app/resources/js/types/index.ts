export type SharedProps = {
    name: string;
    auth: { user: { id: number; username: string } | null };
    status: string | null;
};

export type Flash = { success?: string; error?: string };

export type Paginator<T> = {
    current_page: number;
    data: T[];
    first_page_url: string;
    from: number | null;
    last_page: number;
    last_page_url: string;
    links: { url: string | null; label: string; page: number | null; active: boolean }[];
    next_page_url: string | null;
    path: string;
    per_page: number;
    prev_page_url: string | null;
    to: number | null;
    total: number;
};

export type ListFilters = { q: string | null; sort: string; dir: 'asc' | 'desc'; per_page: number };
export type SelectOption = { value: number | string; label: string };
