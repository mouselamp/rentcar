import type { ReactNode } from 'react';
import { PageHeader } from '@/components/page-header';
import AppLayout from '@/layouts/app-layout';

export default function Dashboard() {
    return <PageHeader title="Dashboard" />;
}

Dashboard.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
