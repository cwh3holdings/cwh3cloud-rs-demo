import { Form, Head } from '@inertiajs/react';
import { AuthPage, Field, SubmitButton } from '../components/AuthForm';

export default function Login() {
    return (
        <AuthPage title="Sign in to the demo">
            <Head title="Sign in" />

            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Email"
                            type="email"
                            name="email"
                            autoComplete="username"
                            required
                            autoFocus
                            error={errors.email}
                        />
                        <Field
                            label="Password"
                            type="password"
                            name="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <SubmitButton busy={processing}>Sign in</SubmitButton>
                    </>
                )}
            </Form>

            <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                No account, or forgot your password? Run <code>users:invite</code> with your email address on the Site's
                Commands page in the Console.
            </p>
        </AuthPage>
    );
}
