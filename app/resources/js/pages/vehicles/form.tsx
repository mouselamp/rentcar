import { Form, Link } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { Alert } from '@/components/alert';
import { Badge } from '@/components/badge';
import { Button } from '@/components/button';
import { Card } from '@/components/card';
import { Combobox, type ComboboxOption } from '@/components/combobox';
import { DateInput } from '@/components/date-input';
import { Field } from '@/components/field';
import { FormSection } from '@/components/form-section';
import { NumberInput } from '@/components/number-input';
import { PageHeader } from '@/components/page-header';
import { Switch } from '@/components/switch';
import { TextInput } from '@/components/text-input';
import { Textarea } from '@/components/textarea';
import { Toast } from '@/components/toast';
import AppLayout from '@/layouts/app-layout';

interface Vehicle {
    id: number;
    code: string;
    plate: string;
    ownership: string;
    manufacture_id: number;
    variant_id: number;
    vehicle_type_id: number | null;
    color: string | null;
    chassis_number: string | null;
    engine_number: string | null;
    fuel_capacity: number | null;
    manufacture_date: string | null;
    operate_start: string | null;
    gps_number: string | null;
    is_active: boolean;
    inactive_reason: string | null;
    registration_number: string;
    registration_name: string;
    registration_expired: string;
    registration_address: string | null;
    ownership_number: string | null;
    kir_expired: string | null;
    insurance_status: boolean;
    insurance_id: number | null;
    insurance_type_id: number | null;
    polis_number: string | null;
    start_date: string | null;
    end_date: string | null;
    premi: string | number | null;
    last_km: number | null;
    last_km_date: string | null;
}

interface Options {
    ownership: ComboboxOption[];
    manufactures: ComboboxOption[];
    variants: (ComboboxOption & { manufacture_id: number })[];
    types: ComboboxOption[];
    insurances: ComboboxOption[];
    insuranceTypes: ComboboxOption[];
}

type Errors = Record<string, string | undefined>;

export default function VehicleForm({
    vehicle,
    options,
    errors: initialErrors,
}: {
    vehicle: Vehicle | null;
    options: Options;
    errors?: Errors;
}) {
    const editing = vehicle !== null;
    const [brand, setBrand] = useState<number | string | null>(vehicle?.manufacture_id ?? null);
    const [variant, setVariant] = useState<number | string | null>(vehicle?.variant_id ?? null);
    const [active, setActive] = useState(vehicle?.is_active ?? true);
    const [insured, setInsured] = useState(vehicle?.insurance_status ?? false);
    const [failed, setFailed] = useState(false);

    const variants = options.variants.filter((option) => option.manufacture_id === brand);

    return (
        <>
            <PageHeader
                title={editing ? 'Ubah kendaraan' : 'Tambah kendaraan'}
                breadcrumb={['Master', { label: 'Kendaraan', href: '/vehicles' }, editing ? 'Ubah' : 'Tambah']}
                badge={editing ? <Badge>{vehicle.code}</Badge> : undefined}
            />
            <div className="max-w-[960px]">
                <Form
                    key={vehicle?.id ?? 'new'}
                    method={editing ? 'put' : 'post'}
                    action={editing ? `/vehicles/${vehicle.id}` : '/vehicles'}
                    noValidate
                    onStart={() => setFailed(false)}
                    onError={() => setFailed(true)}
                >
                    {({ errors, processing }) => {
                        const all: Errors = { ...initialErrors, ...errors };
                        const count = Object.values(all).filter(Boolean).length;
                        const error = (name: string) => all[name];
                        const invalid = (name: string) => Boolean(all[name]);
                        const describe = (name: string, id: string) => (all[name] ? `${id}-error` : undefined);
                        return (
                            <Card
                                flush
                                footer={
                                    <>
                                        <Link href="/vehicles" className="contents">
                                            <Button>Batal</Button>
                                        </Link>
                                        <Button type="submit" variant="primary" loading={processing}>
                                            {editing ? 'Simpan perubahan' : 'Simpan'}
                                        </Button>
                                    </>
                                }
                            >
                                {count > 0 && (
                                    <div className="px-4 pt-4 md:px-6 md:pt-5">
                                        <Alert tone="danger" title={`Ada ${count} isian yang perlu diperbaiki`}>
                                            Kendaraan belum disimpan. Periksa isian yang ditandai merah.
                                        </Alert>
                                    </div>
                                )}
                                <div className="divide-y divide-border">
                                    <FormSection bare title="Identitas" description="Data utama kendaraan.">
                                        <Field label="Plat" htmlFor="v-plate" required error={error('plate')}>
                                            <TextInput
                                                id="v-plate"
                                                name="plate"
                                                defaultValue={vehicle?.plate ?? ''}
                                                placeholder="Contoh: B 1234 XYZ"
                                                maxLength={20}
                                                invalid={invalid('plate')}
                                                aria-describedby={describe('plate', 'v-plate')}
                                            />
                                        </Field>
                                        <Field label="Kepemilikan" htmlFor="v-own" required error={error('ownership')}>
                                            <Combobox
                                                id="v-own"
                                                name="ownership"
                                                options={options.ownership}
                                                defaultValue={vehicle?.ownership ?? null}
                                                placeholder="Pilih kepemilikan…"
                                                invalid={invalid('ownership')}
                                                aria-describedby={describe('ownership', 'v-own')}
                                            />
                                        </Field>
                                        <Field label="Merek" htmlFor="v-brand" required error={error('manufacture_id')}>
                                            <Combobox
                                                id="v-brand"
                                                name="manufacture_id"
                                                options={options.manufactures}
                                                value={brand}
                                                onValueChange={(next) => {
                                                    setBrand(next);
                                                    setVariant(null);
                                                }}
                                                placeholder="Pilih merek…"
                                                searchPlaceholder="Cari merek…"
                                                invalid={invalid('manufacture_id')}
                                                aria-describedby={describe('manufacture_id', 'v-brand')}
                                            />
                                        </Field>
                                        <Field
                                            label="Varian"
                                            htmlFor="v-variant"
                                            required
                                            hint="Pilihan varian mengikuti merek."
                                            error={error('variant_id')}
                                        >
                                            <Combobox
                                                id="v-variant"
                                                name="variant_id"
                                                options={variants}
                                                value={variant}
                                                onValueChange={setVariant}
                                                disabled={brand === null}
                                                placeholder={brand === null ? 'Pilih merek dulu' : 'Pilih varian…'}
                                                invalid={invalid('variant_id')}
                                                aria-describedby={describe('variant_id', 'v-variant')}
                                            />
                                        </Field>
                                        <Field label="Tipe" htmlFor="v-type" error={error('vehicle_type_id')}>
                                            <Combobox
                                                id="v-type"
                                                name="vehicle_type_id"
                                                options={options.types}
                                                defaultValue={vehicle?.vehicle_type_id ?? null}
                                                placeholder="Pilih tipe…"
                                                invalid={invalid('vehicle_type_id')}
                                                aria-describedby={describe('vehicle_type_id', 'v-type')}
                                            />
                                        </Field>
                                        <Field label="Warna" htmlFor="v-color" error={error('color')}>
                                            <TextInput
                                                id="v-color"
                                                name="color"
                                                defaultValue={vehicle?.color ?? ''}
                                                placeholder="Contoh: Putih"
                                                maxLength={255}
                                                invalid={invalid('color')}
                                            />
                                        </Field>
                                        <Field label="No. rangka" htmlFor="v-chassis" error={error('chassis_number')}>
                                            <TextInput
                                                id="v-chassis"
                                                name="chassis_number"
                                                defaultValue={vehicle?.chassis_number ?? ''}
                                                maxLength={255}
                                                invalid={invalid('chassis_number')}
                                            />
                                        </Field>
                                        <Field label="No. mesin" htmlFor="v-engine" error={error('engine_number')}>
                                            <TextInput
                                                id="v-engine"
                                                name="engine_number"
                                                defaultValue={vehicle?.engine_number ?? ''}
                                                maxLength={255}
                                                invalid={invalid('engine_number')}
                                            />
                                        </Field>
                                        <Field label="Kapasitas BBM" htmlFor="v-fuel" error={error('fuel_capacity')}>
                                            <NumberInput
                                                id="v-fuel"
                                                name="fuel_capacity"
                                                defaultValue={vehicle?.fuel_capacity}
                                                suffix="liter"
                                                invalid={invalid('fuel_capacity')}
                                            />
                                        </Field>
                                        <Field label="Tgl produksi" htmlFor="v-made" error={error('manufacture_date')}>
                                            <DateInput
                                                id="v-made"
                                                name="manufacture_date"
                                                defaultValue={vehicle?.manufacture_date}
                                                invalid={invalid('manufacture_date')}
                                            />
                                        </Field>
                                        <Field label="Mulai operasi" htmlFor="v-start" error={error('operate_start')}>
                                            <DateInput
                                                id="v-start"
                                                name="operate_start"
                                                defaultValue={vehicle?.operate_start}
                                                invalid={invalid('operate_start')}
                                            />
                                        </Field>
                                        <Field label="No. GPS" htmlFor="v-gps" error={error('gps_number')}>
                                            <TextInput
                                                id="v-gps"
                                                name="gps_number"
                                                defaultValue={vehicle?.gps_number ?? ''}
                                                maxLength={255}
                                                invalid={invalid('gps_number')}
                                            />
                                        </Field>
                                    </FormSection>

                                    <FormSection bare title="Status">
                                        <Field label="Status" htmlFor="v-active" span={active ? 2 : 1}>
                                            <Switch
                                                id="v-active"
                                                name="is_active"
                                                checked={active}
                                                onChange={setActive}
                                                label={(on) => (on ? 'Aktif' : 'Non-Aktif')}
                                            />
                                        </Field>
                                        {!active && (
                                            <Field
                                                label="Alasan non-aktif"
                                                htmlFor="v-reason"
                                                required
                                                span={2}
                                                error={error('inactive_reason')}
                                            >
                                                <Textarea
                                                    id="v-reason"
                                                    name="inactive_reason"
                                                    defaultValue={vehicle?.inactive_reason ?? ''}
                                                    placeholder="Contoh: Perbaikan mesin"
                                                    maxLength={1000}
                                                    invalid={invalid('inactive_reason')}
                                                    aria-describedby={describe('inactive_reason', 'v-reason')}
                                                />
                                            </Field>
                                        )}
                                    </FormSection>

                                    <FormSection bare title="STNK & KIR">
                                        <Field
                                            label="No. STNK"
                                            htmlFor="v-stnk"
                                            required
                                            error={error('registration_number')}
                                        >
                                            <TextInput
                                                id="v-stnk"
                                                name="registration_number"
                                                defaultValue={vehicle?.registration_number ?? ''}
                                                maxLength={255}
                                                invalid={invalid('registration_number')}
                                                aria-describedby={describe('registration_number', 'v-stnk')}
                                            />
                                        </Field>
                                        <Field
                                            label="Nama STNK"
                                            htmlFor="v-stnk-name"
                                            required
                                            error={error('registration_name')}
                                        >
                                            <TextInput
                                                id="v-stnk-name"
                                                name="registration_name"
                                                defaultValue={vehicle?.registration_name ?? ''}
                                                maxLength={255}
                                                invalid={invalid('registration_name')}
                                                aria-describedby={describe('registration_name', 'v-stnk-name')}
                                            />
                                        </Field>
                                        <Field
                                            label="STNK expired"
                                            htmlFor="v-stnk-exp"
                                            required
                                            error={error('registration_expired')}
                                        >
                                            <DateInput
                                                id="v-stnk-exp"
                                                name="registration_expired"
                                                defaultValue={vehicle?.registration_expired}
                                                invalid={invalid('registration_expired')}
                                                aria-describedby={describe('registration_expired', 'v-stnk-exp')}
                                            />
                                        </Field>
                                        <Field label="No. BPKB" htmlFor="v-bpkb" error={error('ownership_number')}>
                                            <TextInput
                                                id="v-bpkb"
                                                name="ownership_number"
                                                defaultValue={vehicle?.ownership_number ?? ''}
                                                maxLength={255}
                                                invalid={invalid('ownership_number')}
                                            />
                                        </Field>
                                        <Field label="KIR expired" htmlFor="v-kir" error={error('kir_expired')}>
                                            <DateInput
                                                id="v-kir"
                                                name="kir_expired"
                                                defaultValue={vehicle?.kir_expired}
                                                invalid={invalid('kir_expired')}
                                            />
                                        </Field>
                                        <Field
                                            label="Alamat STNK"
                                            htmlFor="v-stnk-addr"
                                            span={2}
                                            error={error('registration_address')}
                                        >
                                            <Textarea
                                                id="v-stnk-addr"
                                                name="registration_address"
                                                rows={2}
                                                defaultValue={vehicle?.registration_address ?? ''}
                                                maxLength={1000}
                                                invalid={invalid('registration_address')}
                                            />
                                        </Field>
                                    </FormSection>

                                    <FormSection
                                        bare
                                        title="Asuransi"
                                        description="Bila status asuransi aktif, semua field asuransi wajib diisi."
                                    >
                                        <Field label="Status asuransi" htmlFor="v-ins" span={2}>
                                            <Switch
                                                id="v-ins"
                                                name="insurance_status"
                                                checked={insured}
                                                onChange={setInsured}
                                                label={(on) =>
                                                    on ? 'Aktif — field asuransi wajib diisi' : 'Tidak ada asuransi'
                                                }
                                            />
                                        </Field>
                                        <Field
                                            label="Perusahaan asuransi"
                                            htmlFor="v-insurer"
                                            required={insured}
                                            error={error('insurance_id')}
                                        >
                                            <Combobox
                                                id="v-insurer"
                                                disabled={!insured}
                                                name="insurance_id"
                                                options={options.insurances}
                                                defaultValue={vehicle?.insurance_id ?? null}
                                                placeholder="Pilih asuransi…"
                                                invalid={invalid('insurance_id')}
                                                aria-describedby={describe('insurance_id', 'v-insurer')}
                                            />
                                        </Field>
                                        <Field
                                            label="Jenis asuransi"
                                            htmlFor="v-ins-type"
                                            required={insured}
                                            error={error('insurance_type_id')}
                                        >
                                            <Combobox
                                                id="v-ins-type"
                                                disabled={!insured}
                                                name="insurance_type_id"
                                                options={options.insuranceTypes}
                                                defaultValue={vehicle?.insurance_type_id ?? null}
                                                placeholder="Pilih jenis…"
                                                invalid={invalid('insurance_type_id')}
                                                aria-describedby={describe('insurance_type_id', 'v-ins-type')}
                                            />
                                        </Field>
                                        <Field
                                            label="No. polis"
                                            htmlFor="v-policy"
                                            required={insured}
                                            error={error('polis_number')}
                                        >
                                            <TextInput
                                                id="v-policy"
                                                disabled={!insured}
                                                name="polis_number"
                                                defaultValue={vehicle?.polis_number ?? ''}
                                                maxLength={255}
                                                invalid={invalid('polis_number')}
                                                aria-describedby={describe('polis_number', 'v-policy')}
                                            />
                                        </Field>
                                        <Field
                                            label="Premi"
                                            htmlFor="v-premi"
                                            required={insured}
                                            error={error('premi')}
                                        >
                                            <NumberInput
                                                id="v-premi"
                                                disabled={!insured}
                                                name="premi"
                                                defaultValue={vehicle?.premi}
                                                decimals={2}
                                                prefix="Rp"
                                                placeholder="0"
                                                invalid={invalid('premi')}
                                                aria-describedby={describe('premi', 'v-premi')}
                                            />
                                        </Field>
                                        <Field
                                            label="Mulai"
                                            htmlFor="v-ins-start"
                                            required={insured}
                                            error={error('start_date')}
                                        >
                                            <DateInput
                                                id="v-ins-start"
                                                disabled={!insured}
                                                name="start_date"
                                                defaultValue={vehicle?.start_date}
                                                invalid={invalid('start_date')}
                                                aria-describedby={describe('start_date', 'v-ins-start')}
                                            />
                                        </Field>
                                        <Field
                                            label="Berakhir"
                                            htmlFor="v-ins-end"
                                            required={insured}
                                            error={error('end_date')}
                                        >
                                            <DateInput
                                                id="v-ins-end"
                                                disabled={!insured}
                                                name="end_date"
                                                defaultValue={vehicle?.end_date}
                                                invalid={invalid('end_date')}
                                                aria-describedby={describe('end_date', 'v-ins-end')}
                                            />
                                        </Field>
                                    </FormSection>

                                    <FormSection bare title="Kilometer">
                                        <Field label="KM terakhir" htmlFor="v-km" error={error('last_km')}>
                                            <NumberInput
                                                id="v-km"
                                                name="last_km"
                                                defaultValue={vehicle?.last_km}
                                                suffix="km"
                                                placeholder="0"
                                                invalid={invalid('last_km')}
                                            />
                                        </Field>
                                        <Field
                                            label="Tanggal update KM"
                                            htmlFor="v-km-date"
                                            error={error('last_km_date')}
                                        >
                                            <DateInput
                                                id="v-km-date"
                                                name="last_km_date"
                                                defaultValue={vehicle?.last_km_date}
                                                invalid={invalid('last_km_date')}
                                            />
                                        </Field>
                                    </FormSection>
                                </div>
                            </Card>
                        );
                    }}
                </Form>
            </div>
            {failed && (
                <div className="pointer-events-none fixed right-4 bottom-4 left-4 z-40 md:right-6 md:bottom-6 md:left-auto md:w-[360px]">
                    <Toast
                        tone="danger"
                        title="Gagal menyimpan kendaraan."
                        message="Periksa isian yang ditandai merah."
                        onClose={() => setFailed(false)}
                    />
                </div>
            )}
        </>
    );
}

VehicleForm.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
