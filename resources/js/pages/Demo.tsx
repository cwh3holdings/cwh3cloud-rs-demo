import { Head, router, usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

interface Props {
    signed_in_as: string | null;
    build: { commit: string | null; built_at: string | null } | null;
    environment: string;
    debug: boolean;
    app_url: string;
    host: string | null;
    visits: number;
    last_visit_at: string | null;
    heartbeats: number;
    last_heartbeat_at: string | null;
    jobs_succeeded: number;
    last_job_at: string | null;
    jobs_waiting: number;
    jobs_failed: number;
    storage: { lines: number; last_line: string | null };
    bucket: {
        is_set_up: boolean;
        bucket: string | null;
        lines: number;
        last_line: string | null;
        problem: string | null;
    };
}

interface Shared {
    name: string;
    status: string | null;
    [key: string]: unknown;
}

function when(value: string | null): string {
    return value ? new Date(value).toLocaleString() : 'Not yet';
}

function Card({ title, children, actions }: { title: string; children: ReactNode; actions?: ReactNode }) {
    return (
        <section className="flex flex-col gap-3 rounded-lg border border-[#19140035] p-5 dark:border-[#3E3E3A]">
            <h2 className="text-lg font-medium">{title}</h2>
            <div className="flex flex-col gap-1 text-sm text-[#706f6c] dark:text-[#A1A09A]">{children}</div>
            {actions && <div className="mt-auto flex flex-wrap gap-2 pt-2">{actions}</div>}
        </section>
    );
}

function Button({ url, children, danger }: { url: string; children: ReactNode; danger?: boolean }) {
    const [busy, setBusy] = useState(false);

    return (
        <button
            type="button"
            disabled={busy}
            onClick={() =>
                router.post(
                    url,
                    {},
                    { preserveScroll: true, onStart: () => setBusy(true), onFinish: () => setBusy(false) },
                )
            }
            className={`rounded-md border px-3 py-1.5 text-sm font-medium disabled:opacity-50 ${
                danger
                    ? 'border-red-600 text-red-700 dark:border-red-400 dark:text-red-300'
                    : 'border-[#19140035] dark:border-[#3E3E3A]'
            }`}
        >
            {children}
        </button>
    );
}

export default function Demo(props: Props) {
    const { name, status } = usePage<Shared>().props;
    const commit = props.build?.commit?.slice(0, 12);

    return (
        <>
            <Head title="CWH3 Cloud demo" />

            <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <main className="mx-auto flex max-w-5xl flex-col gap-6 p-6">
                    <header className="flex flex-col gap-1">
                        <h1 className="text-3xl font-semibold tracking-tight">{name}</h1>
                        <p className="text-[#706f6c] dark:text-[#A1A09A]">
                            A Laravel Rust app that tries each part of CWH3 Cloud. Press a button, then look at the Site
                            in the Console.
                        </p>
                        {props.signed_in_as && (
                            <div className="flex flex-wrap items-center gap-3 pt-2 text-sm">
                                <span>Signed in as {props.signed_in_as}</span>
                                <Button url="/logout">Sign out</Button>
                            </div>
                        )}
                    </header>

                    {status && (
                        <p
                            role="status"
                            className="rounded-md bg-[#dbf5e7] px-4 py-2 text-sm text-[#14532d] dark:bg-[#14532d] dark:text-[#dbf5e7]"
                        >
                            {status}
                        </p>
                    )}

                    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        <Card title="Deployments">
                            <p>Commit: {commit ?? 'No build.json, so this is running locally'}</p>
                            <p>Built: {when(props.build?.built_at ?? null)}</p>
                            <p>Deploy a new commit or Revert, then reload to see this change.</p>
                        </Card>

                        <Card title="Environment and Domains">
                            <p>Environment: {props.environment}</p>
                            <p>Debug pages: {props.debug ? 'on' : 'off'}</p>
                            <p>APP_URL: {props.app_url}</p>
                            <p>This request's host: {props.host ?? 'unknown'}</p>
                        </Card>

                        <Card title="Database" actions={<Button url="/demo/visits">Add a row</Button>}>
                            <p>Rows added: {props.visits}</p>
                            <p>Last added: {when(props.last_visit_at)}</p>
                        </Card>

                        <Card
                            title="Queue"
                            actions={
                                <>
                                    <Button url="/demo/jobs">Queue a job</Button>
                                    <Button url="/demo/jobs/failing" danger>
                                        Queue a failing job
                                    </Button>
                                </>
                            }
                        >
                            <p>Jobs finished: {props.jobs_succeeded}</p>
                            <p>Last finished: {when(props.last_job_at)}</p>
                            <p>Waiting: {props.jobs_waiting}</p>
                            <p>Failed: {props.jobs_failed}</p>
                        </Card>

                        <Card title="Scheduler">
                            <p>Runs recorded: {props.heartbeats}</p>
                            <p>Last run: {when(props.last_heartbeat_at)}</p>
                            <p>Runs every minute once the scheduler is on. Rows older than a week are pruned daily.</p>
                        </Card>

                        <Card
                            title="Storage Service (S3)"
                            actions={
                                props.bucket.is_set_up ? (
                                    <Button url="/demo/bucket-notes">Write a line</Button>
                                ) : undefined
                            }
                        >
                            {props.bucket.is_set_up ? (
                                <>
                                    <p>Bucket: {props.bucket.bucket ?? 'unknown'}</p>
                                    {props.bucket.problem ? (
                                        <p className="text-red-700 dark:text-red-300">{props.bucket.problem}</p>
                                    ) : (
                                        <>
                                            <p>Lines in the file: {props.bucket.lines}</p>
                                            <p>Last line: {props.bucket.last_line ?? 'None yet'}</p>
                                        </>
                                    )}
                                    <p>
                                        This file lives in the Site's own S3 bucket, so it survives the Shared Server
                                        being rebuilt.
                                    </p>
                                </>
                            ) : (
                                <>
                                    <p>Not set up.</p>
                                    <p>Set up Storage on the Site's Storage page in the Console, then reload.</p>
                                </>
                            )}
                        </Card>

                        <Card title="Local folder" actions={<Button url="/demo/storage-notes">Write a line</Button>}>
                            <p>Lines in the file: {props.storage.lines}</p>
                            <p>Last line: {props.storage.last_line ?? 'None yet'}</p>
                            <p>
                                A file in the Site's folder on the Shared Server. It stays between Deployments, but is
                                lost if the server is rebuilt. This isn't the Storage Service.
                            </p>
                        </Card>

                        <Card
                            title="Logs and requests"
                            actions={
                                <>
                                    <Button url="/demo/log-entries">Write log lines</Button>
                                    <Button url="/demo/failures" danger>
                                        Fail a request
                                    </Button>
                                </>
                            }
                        >
                            <p>Write an info, a warn and an error line, or answer one request with a 500.</p>
                            <p>Then look at the Site's Logs page.</p>
                        </Card>
                    </div>
                </main>
            </div>
        </>
    );
}
