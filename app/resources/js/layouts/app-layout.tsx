import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { AppShell } from '@/components/app-shell';
import { ToastViewport } from '@/components/toast';
import type { SharedProps } from '@/types';

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const path = page.url.split(/[?#]/, 1)[0];
    return (
        <AppShell path={path} user={page.props.auth.user}>
            {children}
            <ToastViewport />
        </AppShell>
    );
}
