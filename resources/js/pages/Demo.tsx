import { Head, router, usePage, usePoll } from '@inertiajs/react';
import Echo from 'laravel-echo';
import Pusher from 'pusher-js';
import { useEffect, useState, type ReactNode } from 'react';

interface Scheduler {
    state: 'running' | 'stopped' | 'never_run';
    runs: number;
    last_run_at: string | null;
    seconds_since_last_run: number | null;
}

interface Queue {
    state: 'running' | 'waiting' | 'stopped' | 'idle';
    waiting: number;
    failed: number;
    finished: number;
    last_finished_at: string | null;
    seconds_waiting: number | null;
}

interface Cdn {
    is_set_up: boolean;
    base_url: string | null;
    picture_url: string | null;
    problem: string | null;
}

interface Email {
    is_set_up: boolean;
    from: string;
    sent: number;
    last_sent_at: string | null;
    refused_by_sandbox: boolean;
}

interface Realtime {
    is_set_up: boolean;
    key: string | null;
    endpoint: string | null;
}

interface Props {
    signed_in_as: string | null;
    build: { commit: string | null; built_at: string | null } | null;
    environment: string;
    debug: boolean;
    app_url: string;
    host: string | null;
    visits: number;
    last_visit_at: string | null;
    scheduler: Scheduler;
    queue: Queue;
    storage: { lines: number; last_line: string | null };
    bucket: {
        is_set_up: boolean;
        bucket: string | null;
        lines: number;
        last_line: string | null;
        problem: string | null;
    };
    cdn: Cdn;
    email: Email;
    realtime: Realtime;
}

/** For the regular checks: one that fails, such as during a Deployment, is made good by the next. */
const IGNORE_FAILURES = { onHttpException: () => false, onNetworkError: () => false };

interface Shared {
    name: string;
    status: string | null;
    [key: string]: unknown;
}

function when(value: string | null): string {
    return value ? new Date(value).toLocaleString() : 'Not yet';
}

function duration(seconds: number): string {
    const [size, unit] =
        seconds < 60
            ? [1, 'second']
            : seconds < 3600
              ? [60, 'minute']
              : seconds < 86400
                ? [3600, 'hour']
                : [86400, 'day'];
    const count = Math.floor(seconds / size);

    return `${count} ${unit}${count === 1 ? '' : 's'}`;
}

function StateLabel({ tone, children }: { tone: 'good' | 'bad' | 'neutral'; children: ReactNode }) {
    const colors = {
        good: 'bg-[#dbf5e7] text-[#14532d] dark:bg-[#14532d] dark:text-[#dbf5e7]',
        bad: 'bg-red-100 text-red-800 dark:bg-red-950 dark:text-red-200',
        neutral: 'bg-gray-100 text-gray-800 dark:bg-gray-800 dark:text-gray-200',
    }[tone];

    return (
        <p role="status" className={`self-start rounded-md px-2 py-1 font-medium ${colors}`}>
            {children}
        </p>
    );
}

function QueueCard({ queue }: { queue: Queue }) {
    const { tone, label, hint } = {
        running: {
            tone: 'good' as const,
            label: 'Running',
            hint: 'A worker ran a job in the last 2 minutes.',
        },
        waiting: {
            tone: 'neutral' as const,
            label: 'Waiting for a worker',
            hint: 'If nothing picks the job up, this card says so within about 2 minutes.',
        },
        stopped: {
            tone: 'bad' as const,
            label: 'Not running',
            hint: "Nothing is picking up jobs. Check that the Queue is on for this Site in the Console. This page only sees the jobs, so it can't tell whether it was turned off or is failing.",
        },
        idle: {
            tone: 'neutral' as const,
            label: 'No jobs to run',
            hint: "With nothing waiting, this page can't tell whether the Queue is on. Queue a job to find out.",
        },
    }[queue.state];

    return (
        <Card
            title="Queue"
            actions={[
                { label: 'Queue a job', url: '/demo/jobs' },
                { label: 'Queue a failing job', url: '/demo/jobs/failing', danger: true },
            ]}
            updates={['queue']}
        >
            <StateLabel tone={tone}>{label}</StateLabel>
            <p>
                Waiting: {queue.waiting}
                {queue.seconds_waiting !== null && ` (the oldest for ${duration(queue.seconds_waiting)})`}
            </p>
            <p>Jobs finished: {queue.finished}</p>
            <p>Last finished: {when(queue.last_finished_at)}</p>
            <p>Failed: {queue.failed}</p>
            <p>{hint}</p>
        </Card>
    );
}

function SchedulerCard({ scheduler }: { scheduler: Scheduler }) {
    const running = scheduler.state === 'running';
    const headline = { running: 'Running', stopped: 'Not running', never_run: 'No runs recorded yet' }[scheduler.state];

    return (
        <Card title="Scheduler">
            <StateLabel tone={running ? 'good' : 'bad'}>{headline}</StateLabel>
            <p>
                Last run: {when(scheduler.last_run_at)}
                {scheduler.seconds_since_last_run !== null && ` (${duration(scheduler.seconds_since_last_run)} ago)`}
            </p>
            <p>Runs recorded: {scheduler.runs}</p>
            {running ? (
                <p>It runs every minute. If the runs stop, this card says so within about 3 minutes.</p>
            ) : (
                <p>
                    It should run every minute. Check that the Scheduler is on for this Site in the Console. This page
                    only sees the runs, so it can't tell whether it was turned off or is failing.
                </p>
            )}
        </Card>
    );
}

function CdnPicture({ url }: { url: string }) {
    const [failed, setFailed] = useState(false);

    return (
        <>
            {failed ? (
                <p className="text-red-700 dark:text-red-300">
                    The picture is in the bucket, but your browser couldn't load it from the CDN.
                </p>
            ) : (
                <img
                    src={url}
                    alt="Says that the CDN served it, and when it was published"
                    width={320}
                    height={120}
                    className="my-1 h-auto max-w-full rounded-md"
                    onError={() => setFailed(true)}
                />
            )}
            <a href={url} target="_blank" rel="noreferrer" className="break-all underline">
                {url}
            </a>
        </>
    );
}

function CdnCard({ cdn }: { cdn: Cdn }) {
    return (
        <Card
            title="CDN Service (CloudFront)"
            actions={cdn.is_set_up ? [{ label: 'Publish a new picture', url: '/demo/cdn-pictures' }] : []}
            updates={['cdn']}
        >
            {cdn.is_set_up ? (
                <>
                    <p>Address: {cdn.base_url}</p>
                    {cdn.problem ? (
                        <p className="text-red-700 dark:text-red-300">{cdn.problem}</p>
                    ) : cdn.picture_url ? (
                        <CdnPicture key={cdn.picture_url} url={cdn.picture_url} />
                    ) : (
                        <p>No picture yet. Publish one to see it load from the CDN.</p>
                    )}
                    <p>
                        The CDN serves only the bucket's public/ folder. It keeps each file for a day, so every picture
                        gets a new name.
                    </p>
                </>
            ) : (
                <>
                    <p>Not set up.</p>
                    <p>
                        Set up the CDN on the Site's CDN page in the Console, and this card changes by itself. It needs
                        Storage to be set up first.
                    </p>
                </>
            )}
        </Card>
    );
}

function EmailCard({ email, to }: { email: Email; to: string | null }) {
    return (
        <Card
            title="Email Service (SES)"
            actions={email.is_set_up ? [{ label: 'Email me', url: '/demo/emails' }] : []}
            updates={['email']}
        >
            {email.is_set_up ? (
                <>
                    {email.refused_by_sandbox && (
                        <div
                            role="alert"
                            className="mb-1 flex flex-col gap-1 rounded-md bg-amber-100 p-3 text-amber-900 dark:bg-amber-950 dark:text-amber-200"
                        >
                            <p className="font-medium">Amazon SES is still in its sandbox</p>
                            <p>
                                It refused the last email. Until AWS moves the account out of the sandbox, email only
                                reaches addresses verified in SES.{' '}
                                <a
                                    href="https://docs.aws.amazon.com/ses/latest/dg/request-production-access.html"
                                    target="_blank"
                                    rel="noreferrer"
                                    className="underline"
                                >
                                    How to ask AWS
                                </a>
                            </p>
                        </div>
                    )}
                    <p>From: {email.from}</p>
                    <p>To: {to ?? 'the person signed in'}</p>
                    <p>Emails sent: {email.sent}</p>
                    <p>Last sent: {when(email.last_sent_at)}</p>
                    <p>
                        It only emails the address you signed in with. The Site's Email page in the Console says whether
                        Amazon SES is in its sandbox.
                    </p>
                </>
            ) : (
                <>
                    <p>Not set up.</p>
                    <p>Set up Email on the Site's Email page in the Console, and this card changes by itself.</p>
                </>
            )}
        </Card>
    );
}

type LiveState = 'connecting' | 'connected' | 'lost' | 'refused';

/** Keeps a WebSocket to the server's Reverb open, and counts the updates that arrive on it. */
function useLiveUpdates(appKey: string, endpoint: string) {
    const [state, setState] = useState<LiveState>('connecting');
    const [received, setReceived] = useState(0);
    const [lastSentAt, setLastSentAt] = useState<string | null>(null);

    useEffect(() => {
        const server = new URL(endpoint);
        const isSecure = server.protocol === 'https:';
        const port = Number(server.port) || (isSecure ? 443 : 80);
        const echo = new Echo({
            broadcaster: 'reverb',
            Pusher,
            key: appKey,
            wsHost: server.hostname,
            wsPort: port,
            wssPort: port,
            forceTLS: isSecure,
            enabledTransports: ['ws', 'wss'],
        });

        echo.private('demo-updates')
            .listen('.DemoUpdateSent', (update: { sent_at: string }) => {
                setReceived((count) => count + 1);
                setLastSentAt(update.sent_at);
            })
            .subscribed(() => setState('connected'))
            .error(() => setState('refused'));
        // Being connected isn't enough: updates only arrive once the app lets the page listen.
        const stopWatching = echo.connector.onConnectionChange((status) => {
            if (status !== 'connected') {
                setState(status === 'connecting' ? 'connecting' : 'lost');
            }
        });

        return () => {
            stopWatching();
            echo.disconnect();
        };
    }, [appKey, endpoint]);

    return { state, received, lastSentAt };
}

function LiveUpdates({ appKey, endpoint }: { appKey: string; endpoint: string }) {
    const { state, received, lastSentAt } = useLiveUpdates(appKey, endpoint);
    const { tone, label, hint } = {
        connecting: {
            tone: 'neutral' as const,
            label: 'Connecting',
            hint: 'If this takes more than a few seconds, check that Realtime is on for this Site in the Console.',
        },
        connected: {
            tone: 'good' as const,
            label: 'Connected',
            hint: 'Open this page in a second window and send an update. It shows up in both without a reload.',
        },
        lost: {
            tone: 'bad' as const,
            label: 'Not connected',
            hint: 'The page keeps trying. If it stays like this, check that Realtime is on for this Site in the Console.',
        },
        refused: {
            tone: 'bad' as const,
            label: "Can't listen",
            hint: "The app didn't let this page listen for updates. Reload the page, and sign in again if it asks.",
        },
    }[state];

    return (
        <>
            <StateLabel tone={tone}>{label}</StateLabel>
            <p>Updates received: {received}</p>
            <p>Last sent: {when(lastSentAt)}</p>
            <p>{hint}</p>
        </>
    );
}

function RealtimeCard({ realtime }: { realtime: Realtime }) {
    return (
        <Card
            title="Realtime Service (Reverb)"
            actions={realtime.is_set_up ? [{ label: 'Send a live update', url: '/demo/live-updates' }] : []}
        >
            {realtime.key && realtime.endpoint ? (
                <LiveUpdates appKey={realtime.key} endpoint={realtime.endpoint} />
            ) : (
                <>
                    <p>Not set up.</p>
                    <p>Turn on Realtime on the Site's Realtime page in the Console, and this card changes by itself.</p>
                </>
            )}
        </Card>
    );
}

interface Action {
    label: string;
    url: string;
    danger?: boolean;
    /** Shows the whole page the server answers with, for the buttons that are about that page. */
    opensPage?: boolean;
}

/** `updates` names the props that the card's buttons change, so pressing one leaves the other cards alone. */
function Card({
    title,
    children,
    actions = [],
    updates = [],
}: {
    title: string;
    children: ReactNode;
    actions?: Action[];
    updates?: string[];
}) {
    const [notice, setNotice] = useState<string | null>(null);

    return (
        <section className="flex flex-col gap-3 rounded-lg border border-[#19140035] p-5 dark:border-[#3E3E3A]">
            <h2 className="text-lg font-medium">{title}</h2>
            <div className="flex flex-col gap-1 text-sm text-[#706f6c] dark:text-[#A1A09A]">{children}</div>
            {actions.length > 0 && (
                <div className="mt-auto flex flex-col gap-3 pt-2">
                    <div className="flex flex-wrap gap-2">
                        {actions.map((action) => (
                            <Button key={action.url} action={action} updates={updates} onNotice={setNotice} />
                        ))}
                    </div>
                    <p role="status" className="min-h-10 text-sm">
                        {notice}
                    </p>
                </div>
            )}
        </section>
    );
}

function Button({
    action,
    updates = [],
    onNotice,
}: {
    action: Action;
    updates?: string[];
    onNotice?: (notice: string) => void;
}) {
    const [busy, setBusy] = useState(false);
    const press = () => {
        const failed = () => {
            onNotice?.("The Site didn't answer. Try again in a moment.");
            return false;
        };

        router.post(
            action.url,
            {},
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
                // A regular check that runs at the same moment can use up the message.
                onSuccess: (page) => onNotice?.((page.props as unknown as Shared).status ?? 'Done.'),
                ...(!action.opensPage && {
                    async: true,
                    showProgress: false,
                    only: [...updates, 'status'],
                    onHttpException: failed,
                    onNetworkError: failed,
                }),
            },
        );
    };

    return (
        <button
            type="button"
            disabled={busy}
            onClick={press}
            className={`rounded-md border px-3 py-1.5 text-sm font-medium disabled:opacity-50 ${
                action.danger
                    ? 'border-red-600 text-red-700 dark:border-red-400 dark:text-red-300'
                    : 'border-[#19140035] dark:border-[#3E3E3A]'
            }`}
        >
            {action.label}
        </button>
    );
}

export default function Demo(props: Props) {
    const { name, status } = usePage<Shared>().props;
    // Each card shows what its own buttons said, so this is only for what brought the person here, such as signing in.
    const [greeting] = useState(status);
    const hasWaitingJobs = props.queue.waiting > 0;
    // Keeps every card up to date, but doesn't read the S3 bucket each time once it is set up.
    usePoll(15_000, () => ({
        except: ['status', ...(props.bucket.is_set_up ? ['bucket'] : []), ...(props.cdn.is_set_up ? ['cdn'] : [])],
        ...IGNORE_FAILURES,
    }));
    // While jobs wait or run, check often enough to show them finish.
    const { start, stop } = usePoll(2_000, { only: ['queue'], ...IGNORE_FAILURES }, { autoStart: false });
    useEffect(() => {
        if (hasWaitingJobs) {
            start();
        } else {
            stop();
        }
    }, [hasWaitingJobs, start, stop]);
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
                                <Button action={{ label: 'Sign out', url: '/logout', opensPage: true }} />
                            </div>
                        )}
                    </header>

                    {greeting && (
                        <p
                            role="status"
                            className="rounded-md bg-[#dbf5e7] px-4 py-2 text-sm text-[#14532d] dark:bg-[#14532d] dark:text-[#dbf5e7]"
                        >
                            {greeting}
                        </p>
                    )}

                    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        <Card title="Deployments">
                            <p>Commit: {commit ?? 'No build.json, so this is running locally'}</p>
                            <p>Built: {when(props.build?.built_at ?? null)}</p>
                            <p>Deploy a new commit or Revert, and this changes by itself within about 15 seconds.</p>
                        </Card>

                        <Card title="Environment and Domains">
                            <p>Environment: {props.environment}</p>
                            <p>Debug pages: {props.debug ? 'on' : 'off'}</p>
                            <p>APP_URL: {props.app_url}</p>
                            <p>This request's host: {props.host ?? 'unknown'}</p>
                        </Card>

                        <Card
                            title="Database"
                            actions={[{ label: 'Add a row', url: '/demo/visits' }]}
                            updates={['visits', 'last_visit_at']}
                        >
                            <p>Rows added: {props.visits}</p>
                            <p>Last added: {when(props.last_visit_at)}</p>
                        </Card>

                        <QueueCard queue={props.queue} />

                        <SchedulerCard scheduler={props.scheduler} />

                        <Card
                            title="Storage Service (S3)"
                            actions={
                                props.bucket.is_set_up ? [{ label: 'Write a line', url: '/demo/bucket-notes' }] : []
                            }
                            updates={['bucket']}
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
                                    <p>
                                        Set up Storage on the Site's Storage page in the Console, and this card changes
                                        by itself.
                                    </p>
                                </>
                            )}
                        </Card>

                        <CdnCard cdn={props.cdn} />

                        <EmailCard email={props.email} to={props.signed_in_as} />

                        <RealtimeCard realtime={props.realtime} />

                        <Card
                            title="Local folder"
                            actions={[{ label: 'Write a line', url: '/demo/storage-notes' }]}
                            updates={['storage']}
                        >
                            <p>Lines in the file: {props.storage.lines}</p>
                            <p>Last line: {props.storage.last_line ?? 'None yet'}</p>
                            <p>
                                A file in the Site's folder on the Shared Server. It stays between Deployments, but is
                                lost if the server is rebuilt. This isn't the Storage Service.
                            </p>
                        </Card>

                        <Card
                            title="Logs and requests"
                            actions={[
                                { label: 'Write log lines', url: '/demo/log-entries' },
                                { label: 'Fail a request', url: '/demo/failures', danger: true, opensPage: true },
                            ]}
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
