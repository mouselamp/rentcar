import { LoginCard, type LoginErrors } from '@/components/login-card';
import type { SharedProps } from '@/types';

interface LoginProps extends Pick<SharedProps, 'status'> {
    username?: string | null;
    errors?: LoginErrors;
}

export default function Login({ status, username, errors }: LoginProps) {
    return (
        <main className="flex min-h-dvh items-center justify-center px-4 py-6">
            <LoginCard status={status} defaultUsername={username ?? undefined} initialErrors={errors} />
        </main>
    );
}
