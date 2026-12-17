import { Form } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { StatusBadge } from '@/components/badge';
import { Button } from '@/components/button';
import { Card } from '@/components/card';
import { Field } from '@/components/field';
import { PageHeader } from '@/components/page-header';
import { TextInput } from '@/components/text-input';
import AppLayout from '@/layouts/app-layout';
import { formatDateTime, formatNumber } from '@/lib/format';

interface Profile {
    username: string;
    email: string | null;
    is_active: boolean;
    count_login: number;
    last_login: string | null;
}

const passwordFields = [
    { name: 'current_password', label: 'Password lama', autocomplete: 'current-password' },
    { name: 'password', label: 'Password baru', autocomplete: 'new-password' },
    { name: 'password_confirmation', label: 'Konfirmasi password', autocomplete: 'new-password' },
] as const;

type PasswordErrors = Partial<Record<(typeof passwordFields)[number]['name'], string>>;

export default function EditProfile({ profile, errors: initialErrors }: { profile: Profile; errors?: PasswordErrors }) {
    const details = [
        { label: 'Username', value: profile.username },
        { label: 'Email', value: profile.email ?? '—' },
        { label: 'Status', value: <StatusBadge active={profile.is_active} /> },
        { label: 'Jumlah login', value: formatNumber(profile.count_login) },
        { label: 'Login terakhir', value: formatDateTime(profile.last_login) },
    ];

    return (
        <>
            <PageHeader title="Profil" breadcrumb={[{ label: 'Dashboard', href: '/' }, 'Profil']} />
            <div className="grid max-w-[1000px] grid-cols-1 items-start gap-5 lg:grid-cols-2">
                <Card title="Info akun">
                    <dl className="divide-y divide-border">
                        {details.map(({ label, value }) => (
                            <div
                                key={label}
                                className="grid grid-cols-2 items-center gap-3 py-2.5 first:pt-0 last:pb-0"
                            >
                                <dt className="text-ink-muted">{label}</dt>
                                <dd className="min-w-0 break-words text-body-strong">{value}</dd>
                            </div>
                        ))}
                    </dl>
                </Card>
                <Card title="Ganti password">
                    <Form method="put" action="/profile/password" resetOnSuccess resetOnError noValidate>
                        {({ errors, processing }) => (
                            <div className="flex flex-col gap-4">
                                {passwordFields.map(({ name, label, autocomplete }) => {
                                    const error = errors[name] ?? initialErrors?.[name];
                                    const id = `profile-${name}`;
                                    return (
                                        <Field key={name} label={label} htmlFor={id} required error={error}>
                                            <TextInput
                                                id={id}
                                                name={name}
                                                type="password"
                                                autoComplete={autocomplete}
                                                aria-describedby={error ? `${id}-error` : undefined}
                                                invalid={Boolean(error)}
                                                required
                                            />
                                        </Field>
                                    );
                                })}
                                <div className="flex justify-end">
                                    <Button
                                        type="submit"
                                        variant="primary"
                                        loading={processing}
                                        className="w-full md:w-auto"
                                    >
                                        Simpan password
                                    </Button>
                                </div>
                            </div>
                        )}
                    </Form>
                </Card>
            </div>
        </>
    );
}

EditProfile.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
