import { Form, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Alert } from '@/components/alert';
import { Badge } from '@/components/badge';
import { Button } from '@/components/button';
import { Card } from '@/components/card';
import { Field } from '@/components/field';
import { FormSection } from '@/components/form-section';
import { PageHeader } from '@/components/page-header';
import { TextInput } from '@/components/text-input';
import { Textarea } from '@/components/textarea';
import AppLayout from '@/layouts/app-layout';

interface Bank {
    id: number;
    code: string;
    name: string;
    branch_name: string;
    description: string | null;
}

type FieldName = 'name' | 'branch_name' | 'description';
type FormErrors = Partial<Record<FieldName, string>>;

export default function BankForm({ bank, errors: initialErrors }: { bank: Bank | null; errors?: FormErrors }) {
    const editing = bank !== null;

    return (
        <>
            <PageHeader
                title={editing ? 'Ubah bank' : 'Tambah bank'}
                breadcrumb={['Master', { label: 'Bank', href: '/banks' }, editing ? 'Ubah' : 'Tambah']}
                badge={editing ? <Badge>{bank.code}</Badge> : undefined}
            />
            <div className="max-w-[880px]">
                <Form
                    key={bank?.id ?? 'new'}
                    method={editing ? 'put' : 'post'}
                    action={editing ? `/banks/${bank.id}` : '/banks'}
                    noValidate
                >
                    {({ errors, processing }) => {
                        const error = (name: FieldName) => errors[name] ?? initialErrors?.[name];
                        const invalid = (['name', 'branch_name', 'description'] as const).some((name) => error(name));
                        const describe = (name: FieldName, id: string) => (error(name) ? `${id}-error` : undefined);
                        return (
                            <Card
                                flush
                                footer={
                                    <>
                                        <Link href="/banks" className="contents">
                                            <Button>Batal</Button>
                                        </Link>
                                        <Button type="submit" variant="primary" loading={processing}>
                                            {editing ? 'Simpan perubahan' : 'Simpan'}
                                        </Button>
                                    </>
                                }
                            >
                                {invalid && (
                                    <div className="px-4 pt-4 md:px-6 md:pt-5">
                                        <Alert tone="danger" title="Bank belum bisa disimpan">
                                            Periksa isian yang ditandai merah.
                                        </Alert>
                                    </div>
                                )}
                                <FormSection
                                    bare
                                    title="Data bank"
                                    description={
                                        editing ? undefined : 'Kode bank (BNK + 6 digit) dibuat otomatis saat disimpan.'
                                    }
                                >
                                    {editing && (
                                        <Field
                                            label="Kode"
                                            htmlFor="bank-code"
                                            hint="Kode dibuat otomatis dan tidak bisa diubah."
                                            span={2}
                                        >
                                            <div className="lg:max-w-[50%]">
                                                <TextInput id="bank-code" value={bank.code} readOnly />
                                            </div>
                                        </Field>
                                    )}
                                    <Field label="Nama" htmlFor="bank-name" required error={error('name')}>
                                        <TextInput
                                            id="bank-name"
                                            name="name"
                                            defaultValue={bank?.name ?? ''}
                                            placeholder="Contoh: Bank Nusantara Sejahtera"
                                            maxLength={255}
                                            invalid={Boolean(error('name'))}
                                            aria-describedby={describe('name', 'bank-name')}
                                        />
                                    </Field>
                                    <Field
                                        label="Nama cabang"
                                        htmlFor="bank-branch"
                                        required
                                        error={error('branch_name')}
                                    >
                                        <TextInput
                                            id="bank-branch"
                                            name="branch_name"
                                            defaultValue={bank?.branch_name ?? ''}
                                            placeholder="Contoh: KCP Sudirman"
                                            maxLength={255}
                                            invalid={Boolean(error('branch_name'))}
                                            aria-describedby={describe('branch_name', 'bank-branch')}
                                        />
                                    </Field>
                                    <Field label="Deskripsi" htmlFor="bank-desc" span={2} error={error('description')}>
                                        <Textarea
                                            id="bank-desc"
                                            name="description"
                                            defaultValue={bank?.description ?? ''}
                                            placeholder="Catatan tambahan (opsional)"
                                            maxLength={1000}
                                            invalid={Boolean(error('description'))}
                                            aria-describedby={describe('description', 'bank-desc')}
                                        />
                                    </Field>
                                </FormSection>
                            </Card>
                        );
                    }}
                </Form>
            </div>
        </>
    );
}

BankForm.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
