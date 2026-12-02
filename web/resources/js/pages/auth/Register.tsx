import { Form, Link } from '@inertiajs/react';

import Field from '../../components/Field';
import GuestLayout from '../../layouts/GuestLayout';

export default function Register() {
    return (
        <GuestLayout title="Create your account">
            <Form
                action="/register"
                method="post"
                resetOnSuccess={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Name" name="name" autoComplete="name" required autoFocus error={errors.name} />
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            required
                            error={errors.email}
                        />
                        <Field
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                        />
                        <Field
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded bg-accent px-4 py-2 text-sm font-semibold text-accent-ink transition hover:brightness-110 disabled:opacity-50"
                        >
                            Register
                        </button>
                        <p className="text-center text-sm text-muted">
                            Already registered?{' '}
                            <Link href="/login" className="font-medium text-accent hover:underline">
                                Log in
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </GuestLayout>
    );
}
