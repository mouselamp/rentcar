import { Form } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { Alert } from './alert';
import { Button } from './button';
import { Field } from './field';
import { Icon } from './icon';
import { Logo } from './logo';
import { TextInput } from './text-input';

export type LoginErrors = Partial<Record<'username' | 'password', string>>;

interface LoginCardProps {
    status?: string | null;
    defaultUsername?: string;
    initialErrors?: LoginErrors;
    footer?: ReactNode;
}

export function LoginCard({ status, defaultUsername, initialErrors, footer }: LoginCardProps) {
    const [visible, setVisible] = useState(false);
    return (
        <section className="w-full max-w-[400px] min-w-0 rounded-xl border border-border bg-surface p-6 shadow-sm md:p-8">
            <Logo size="lg" className="mb-6" />
            <h1 className="text-[24px]/8 font-semibold tracking-[-0.01em]">Masuk ke Rentcar</h1>
            <p className="mt-1 mb-5 text-ink-muted">Gunakan username dan password akun Anda.</p>
            {status && <Alert className="mb-4">{status}</Alert>}
            <Form action="/login" method="post" resetOnError={['password']} noValidate>
                {({ errors, processing }) => {
                    const usernameMessage = errors.username ?? initialErrors?.username;
                    const passwordError = errors.password ?? initialErrors?.password;
                    const usernameError = usernameMessage === 'Username wajib diisi.' ? usernameMessage : undefined;
                    const authError = usernameError ? undefined : usernameMessage;
                    return (
                        <div className="flex flex-col gap-4">
                            {authError && <Alert tone="danger">{authError}</Alert>}
                            <Field label="Username" htmlFor="login-username" error={usernameError}>
                                <TextInput
                                    name="username"
                                    id="login-username"
                                    icon="user"
                                    autoComplete="username"
                                    autoCapitalize="none"
                                    spellCheck={false}
                                    defaultValue={defaultUsername}
                                    invalid={Boolean(usernameMessage)}
                                    aria-describedby={usernameError ? 'login-username-error' : undefined}
                                    required
                                />
                            </Field>
                            <Field label="Password" htmlFor="login-password" error={passwordError}>
                                <TextInput
                                    name="password"
                                    id="login-password"
                                    icon="lock"
                                    type={visible ? 'text' : 'password'}
                                    autoComplete="current-password"
                                    invalid={Boolean(passwordError)}
                                    aria-describedby={passwordError ? 'login-password-error' : undefined}
                                    required
                                    trailing={
                                        <button
                                            type="button"
                                            className="-mr-1.5 inline-flex size-10 shrink-0 items-center justify-center rounded-sm text-ink-muted hover:bg-surface-muted hover:text-ink lg:size-[26px]"
                                            aria-label={visible ? 'Sembunyikan password' : 'Tampilkan password'}
                                            aria-pressed={visible}
                                            onClick={() => setVisible(!visible)}
                                        >
                                            <Icon name={visible ? 'eye-off' : 'eye'} />
                                        </button>
                                    }
                                />
                            </Field>
                            <Button variant="primary" type="submit" loading={processing} className="mt-2" block>
                                Masuk
                            </Button>
                        </div>
                    );
                }}
            </Form>
            {footer && <p className="mt-5 text-caption font-normal text-ink-subtle">{footer}</p>}
        </section>
    );
}
