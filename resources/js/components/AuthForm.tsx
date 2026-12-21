import type { ComponentProps, ReactNode } from 'react';

export function AuthPage({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-[#FDFDFC] p-6 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <main className="flex w-full max-w-sm flex-col gap-5 rounded-lg border border-[#19140035] p-6 dark:border-[#3E3E3A]">
                <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                {children}
            </main>
        </div>
    );
}

export function Field({ label, error, ...input }: ComponentProps<'input'> & { label: string; error?: string }) {
    return (
        <label className="flex flex-col gap-1 text-sm font-medium">
            {label}
            <input
                {...input}
                aria-invalid={error ? true : undefined}
                className="rounded-md border border-[#19140035] bg-transparent px-3 py-2 text-base font-normal read-only:opacity-70 dark:border-[#3E3E3A]"
            />
            {error && (
                <span role="alert" className="font-normal text-red-700 dark:text-red-300">
                    {error}
                </span>
            )}
        </label>
    );
}

export function SubmitButton({ busy, children }: { busy: boolean; children: ReactNode }) {
    return (
        <button
            type="submit"
            disabled={busy}
            className="rounded-md bg-[#7c3aed] px-4 py-2 font-medium text-white disabled:opacity-50"
        >
            {children}
        </button>
    );
}
