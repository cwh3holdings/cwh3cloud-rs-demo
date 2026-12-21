import { Form, Head } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { AuthPage, Field, SubmitButton } from '../components/AuthForm';

/** Reads the link's email and token, which sit after the # so they never reach the server's request log. */
function readLink() {
    const values = new URLSearchParams(window.location.hash.slice(1));

    return { email: values.get('email') ?? '', token: values.get('token') ?? '' };
}

export default function SetPassword() {
    const [link, setLink] = useState(readLink);

    // Opening another link in the same tab changes only the hash, so the page doesn't load again.
    useEffect(() => {
        const update = () => setLink(readLink());
        window.addEventListener('hashchange', update);

        return () => window.removeEventListener('hashchange', update);
    }, []);

    return (
        <AuthPage title="Choose a password">
            <Head title="Choose a password" />

            {link.email && link.token ? (
                <Form
                    action="/set-password"
                    method="post"
                    resetOnError={['password', 'password_confirmation']}
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <input type="hidden" name="token" value={link.token} />
                            <Field
                                label="Email"
                                type="email"
                                name="email"
                                autoComplete="username"
                                value={link.email}
                                readOnly
                                error={errors.email ?? errors.token}
                            />
                            <Field
                                label="Password (at least 12 characters)"
                                type="password"
                                name="password"
                                autoComplete="new-password"
                                minLength={12}
                                required
                                autoFocus
                                error={errors.password}
                            />
                            <Field
                                label="Password again"
                                type="password"
                                name="password_confirmation"
                                autoComplete="new-password"
                                required
                                error={errors.password_confirmation}
                            />
                            <SubmitButton busy={processing}>Save and sign in</SubmitButton>
                        </>
                    )}
                </Form>
            ) : (
                <p>This link is incomplete. Copy the whole link that users:invite printed.</p>
            )}
        </AuthPage>
    );
}
