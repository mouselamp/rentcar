import { Link } from '@inertiajs/react';
import { Logo } from '@/components/logo';

const titles: Partial<Record<number, string>> = {
    403: 'Akses ditolak',
    404: 'Halaman tidak ditemukan',
    500: 'Terjadi kesalahan',
    503: 'Layanan sedang tidak tersedia',
};

interface ErrorProps {
    error: { status: number; message: string };
}

export default function ErrorPage({ error }: ErrorProps) {
    return (
        <main className="grid min-h-dvh place-items-center px-4 py-8">
            <div className="max-w-md text-center">
                <Logo size="lg" />
                <p className="mt-8 text-[56px]/none font-semibold tabular-nums text-primary-ink">{error.status}</p>
                <h1 className="mt-4 text-title">{titles[error.status] ?? error.message}</h1>
                <Link
                    href="/"
                    className="mt-6 inline-flex h-control-touch items-center justify-center rounded-md bg-primary px-3.5 text-body-strong text-on-primary hover:bg-primary-hover lg:h-control-md"
                >
                    Kembali ke Dashboard
                </Link>
            </div>
        </main>
    );
}
