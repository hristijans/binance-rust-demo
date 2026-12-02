import { Form, Link } from '@inertiajs/react';

import Field from '../../components/Field';
import GuestLayout from '../../layouts/GuestLayout';

export default function Login() {
    return (
        <GuestLayout title="Log in">
            <Form action="/login" method="post" resetOnSuccess={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            required
                            autoFocus
                            error={errors.email}
                        />
                        <Field
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <label className="flex items-center gap-2 text-sm text-muted">
                            <input type="checkbox" name="remember" value="true" /> Remember me
                        </label>
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded bg-accent px-4 py-2 text-sm font-semibold text-accent-ink transition hover:brightness-110 disabled:opacity-50"
                        >
                            Log in
                        </button>
                        <p className="text-center text-sm text-muted">
                            No account?{' '}
                            <Link href="/register" className="font-medium text-accent hover:underline">
                                Register
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </GuestLayout>
    );
}
