import { Head } from '@inertiajs/react';

export default function ComingSoon() {
    return (
        <>
            <Head title="Coming soon" />

            <main className="flex min-h-screen flex-col items-center justify-center gap-3 bg-[#FDFDFC] p-6 text-center text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <h1 className="text-4xl font-semibold tracking-tight sm:text-5xl">Coming soon</h1>
                <p className="text-[#706f6c] dark:text-[#A1A09A]">Something new is on its way. Check back shortly.</p>
            </main>
        </>
    );
}
