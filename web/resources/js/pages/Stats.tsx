import { useEffect, useState, type ReactNode } from 'react';

import { getJson } from '../lib/http';
import { layout } from '../layouts/AppLayout';

interface Process {
    name: string;
    pid: number;
    cpu_percent: number;
    memory_bytes: number;
    threads: number;
    uptime_secs: number;
    age_secs: number;
    up: boolean;
    metrics: Record<string, number | boolean | null>;
}

interface Overview {
    at: number;
    host: { cpus: number; load: number[]; memory_total: number; memory_available: number };
    processes: Process[];
    database: Record<string, number | boolean>;
}

const HISTORY = 60;
const labels: Record<string, string> = {
    web: 'Web server',
    queue: 'Queue worker',
    stream: 'Binance relay',
    transactions: 'Transaction watcher',
};

const bytes = (n: number) => {
    if (n >= 1024 ** 3) return `${(n / 1024 ** 3).toFixed(1)} GB`;
    if (n >= 1024 ** 2) return `${(n / 1024 ** 2).toFixed(1)} MB`;
    return `${(n / 1024).toFixed(0)} KB`;
};
const count = (n: number) => n.toLocaleString('en');
const duration = (secs: number) => {
    if (secs < 60) return `${secs}s`;
    if (secs < 3600) return `${Math.floor(secs / 60)}m ${secs % 60}s`;
    if (secs < 86400) return `${Math.floor(secs / 3600)}h ${Math.floor((secs % 3600) / 60)}m`;
    return `${Math.floor(secs / 86400)}d ${Math.floor((secs % 86400) / 3600)}h`;
};
const num = (value: unknown) => (typeof value === 'number' ? value : 0);

function Sparkline({ values, color = 'var(--color-accent)' }: { values: number[]; color?: string }) {
    if (values.length < 2) return <div className="h-8" />;
    const max = Math.max(...values, 0.0001);
    const step = 100 / (HISTORY - 1);
    const offset = (HISTORY - values.length) * step;
    const points = values
        .map((v, i) => `${(offset + i * step).toFixed(1)},${(30 - (v / max) * 28).toFixed(1)}`)
        .join(' ');

    return (
        <svg viewBox="0 0 100 32" preserveAspectRatio="none" className="h-8 w-full" role="img" aria-label="trend">
            <polyline points={points} fill="none" stroke={color} strokeWidth="1.5" vectorEffect="non-scaling-stroke" />
        </svg>
    );
}

function Tile({ label, value, hint, history }: { label: string; value: string; hint?: string; history?: number[] }) {
    return (
        <div className="rounded-lg border border-line bg-panel p-4">
            <p className="text-sm text-muted">{label}</p>
            <p className="mt-1 text-2xl font-semibold tabular-nums">{value}</p>
            {hint && <p className="text-xs text-muted">{hint}</p>}
            {history && <Sparkline values={history} />}
        </div>
    );
}

function Row({ label, value, tone }: { label: string; value: ReactNode; tone?: 'up' | 'down' }) {
    return (
        <div className="flex justify-between gap-4 py-1 text-sm">
            <dt className="text-muted">{label}</dt>
            <dd className={`tabular-nums ${tone === 'up' ? 'text-up' : tone === 'down' ? 'text-down' : ''}`}>
                {value}
            </dd>
        </div>
    );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="rounded-lg border border-line bg-panel p-4">
            <h2 className="mb-2 text-sm font-medium text-accent">{title}</h2>
            <dl className="divide-y divide-line">{children}</dl>
        </section>
    );
}

function ProcessDetails({ process }: { process: Process }) {
    const m = process.metrics;

    if (process.name === 'web') {
        return (
            <>
                <Row label="Requests" value={`${count(num(m.requests))} · ${num(m.requests_per_sec)}/s`} />
                <Row label="Average response" value={`${num(m.avg_ms).toFixed(1)} ms`} />
                <Row label="Slowest response" value={`${num(m.slowest_ms).toFixed(0)} ms`} />
                <Row label="In flight" value={count(num(m.in_flight))} />
                <Row
                    label="Errors (4xx / 5xx)"
                    value={`${count(num(m.client_errors))} / ${count(num(m.server_errors))}`}
                    tone={num(m.server_errors) > 0 ? 'down' : undefined}
                />
            </>
        );
    }
    if (process.name === 'stream') {
        const ago = m.last_message_ago_ms;
        return (
            <>
                <Row
                    label="Binance connection"
                    value={m.connected ? `up ${duration(num(m.connection_secs))}` : 'down'}
                    tone={m.connected ? 'up' : 'down'}
                />
                <Row label="Messages in" value={`${count(num(m.messages))} · ${num(m.messages_per_sec)}/s`} />
                <Row label="Data in" value={`${bytes(num(m.bytes))} · ${bytes(num(m.bytes_per_sec))}/s`} />
                <Row
                    label="Last message"
                    value={typeof ago === 'number' ? `${(ago / 1000).toFixed(1)} s ago` : 'none yet'}
                />
                <Row
                    label="Published to browsers"
                    value={`${count(num(m.broadcasts))} · ${num(m.broadcasts_per_sec)}/s`}
                />
                <Row label="Publish time (avg)" value={`${num(m.broadcast_avg_ms).toFixed(1)} ms`} />
                <Row
                    label="Publish failures"
                    value={count(num(m.broadcast_failures))}
                    tone={num(m.broadcast_failures) > 0 ? 'down' : undefined}
                />
                <Row label="Binance streams followed" value={count(num(m.followed_streams))} />
                <Row
                    label="Alerts watching / fired"
                    value={`${count(num(m.pending_alerts))} / ${count(num(m.alerts_fired))}`}
                />
                <Row label="Reconnects" value={count(num(m.reconnects))} />
            </>
        );
    }
    if (process.name === 'transactions') {
        const ago = m.last_poll_ago_secs;
        return (
            <>
                <Row label="Waiting to settle" value={count(num(m.unsettled))} />
                <Row label="Polls" value={count(num(m.polls))} />
                <Row
                    label="Last poll"
                    value={typeof ago === 'number' ? `${ago}s ago · took ${num(m.last_poll_ms)} ms` : 'none yet'}
                />
                <Row
                    label="Network lookups"
                    value={`${count(num(m.lookups))} · ${count(num(m.lookup_failures))} failed`}
                    tone={num(m.lookup_failures) > 0 ? 'down' : undefined}
                />
                <Row label="Updates sent to users" value={count(num(m.updates_sent))} />
            </>
        );
    }
    return <Row label="Reports" value="CPU and memory only" />;
}

export default function Stats() {
    const [data, setData] = useState<Overview>();
    const [failed, setFailed] = useState(false);
    const [cpu, setCpu] = useState<Record<string, number[]>>({});
    const [memory, setMemory] = useState<Record<string, number[]>>({});
    const [load, setLoad] = useState<number[]>([]);

    useEffect(() => {
        let stopped = false;
        const poll = async () => {
            try {
                const next = await getJson<Overview>('/stats/data');
                if (stopped) return;
                setData(next);
                setFailed(false);
                const push = (history: Record<string, number[]>, pick: (p: Process) => number) =>
                    Object.fromEntries(
                        next.processes.map((p) => [p.name, [...(history[p.name] ?? []), pick(p)].slice(-HISTORY)]),
                    );
                setCpu((history) => push(history, (p) => p.cpu_percent));
                setMemory((history) => push(history, (p) => p.memory_bytes));
                setLoad((history) => [...history, next.host.load[0] ?? 0].slice(-HISTORY));
            } catch {
                if (!stopped) setFailed(true);
            }
        };
        void poll();
        const timer = setInterval(() => void poll(), 3000);
        return () => {
            stopped = true;
            clearInterval(timer);
        };
    }, []);

    if (!data) {
        return <p className="py-20 text-center text-muted">{failed ? 'Could not load stats.' : 'Loading…'}</p>;
    }

    const { host, database: db, processes } = data;
    const used = host.memory_total - host.memory_available;
    const web = processes.find((p) => p.name === 'web');
    const stream = processes.find((p) => p.name === 'stream');
    const down = processes.filter((p) => !p.up).length;

    return (
        <div className="mx-auto flex max-w-6xl flex-col gap-4">
            <div className="flex items-baseline justify-between">
                <h1 className="text-xl font-semibold">Stats</h1>
                <p className={`text-sm ${failed || down > 0 ? 'text-down' : 'text-muted'}`}>
                    {failed
                        ? 'Connection lost, retrying…'
                        : down > 0
                          ? `${down} process${down > 1 ? 'es' : ''} not reporting`
                          : 'Live · updates every 3 seconds'}
                </p>
            </div>

            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                <Tile
                    label="Requests per second"
                    value={web ? String(web.metrics.requests_per_sec ?? 0) : '–'}
                    hint={web ? `avg ${num(web.metrics.avg_ms).toFixed(1)} ms` : undefined}
                />
                <Tile
                    label="Binance messages per second"
                    value={stream ? String(stream.metrics.messages_per_sec ?? 0) : '–'}
                    hint={stream?.metrics.connected ? 'connected' : 'disconnected'}
                />
                <Tile label="Open charts" value={count(num(db.open_charts))} hint="followed on Binance" />
                <Tile
                    label="Database connections"
                    value={`${num(db.connections)} / ${num(db.connections_max)}`}
                    hint={`${num(db.connections_active)} active`}
                />
            </div>

            <div className="grid gap-4 lg:grid-cols-2">
                {processes.map((process) => (
                    <section key={process.name} className="rounded-lg border border-line bg-panel p-4">
                        <div className="mb-3 flex items-center justify-between">
                            <h2 className="font-medium">{labels[process.name] ?? process.name}</h2>
                            <span
                                className={`rounded px-2 py-0.5 text-xs font-medium ${process.up ? 'bg-up/15 text-up' : 'bg-down/15 text-down'}`}
                            >
                                {process.up ? 'running' : `silent for ${duration(process.age_secs)}`}
                            </span>
                        </div>
                        <div className="grid grid-cols-2 gap-4">
                            <div>
                                <p className="text-xs text-muted">CPU (one core = 100%)</p>
                                <p className="text-lg tabular-nums">{process.cpu_percent.toFixed(1)}%</p>
                                <Sparkline values={cpu[process.name] ?? []} />
                            </div>
                            <div>
                                <p className="text-xs text-muted">Memory</p>
                                <p className="text-lg tabular-nums">{bytes(process.memory_bytes)}</p>
                                <Sparkline values={memory[process.name] ?? []} color="var(--color-up)" />
                            </div>
                        </div>
                        <dl className="mt-3 divide-y divide-line">
                            <Row label="Threads" value={process.threads} />
                            <Row label="Uptime" value={duration(process.uptime_secs)} />
                            <ProcessDetails process={process} />
                        </dl>
                    </section>
                ))}
            </div>

            <div className="grid gap-4 lg:grid-cols-3">
                <Section title="Database">
                    <Row
                        label="Status"
                        value={db.reachable ? 'reachable' : 'unreachable'}
                        tone={db.reachable ? 'up' : 'down'}
                    />
                    <Row label="Query round trip" value={`${num(db.latency_ms).toFixed(1)} ms`} />
                    <Row label="Size" value={bytes(num(db.size_bytes))} />
                    <Row label="Connections" value={`${num(db.connections)} of ${num(db.connections_max)}`} />
                    <Row label="Jobs waiting" value={count(num(db.jobs_waiting))} />
                </Section>
                <Section title="Application data">
                    <Row label="Users" value={count(num(db.users))} />
                    <Row
                        label="Alerts active / fired"
                        value={`${count(num(db.alerts_active))} / ${count(num(db.alerts_fired))}`}
                    />
                    <Row label="Transactions tracked" value={count(num(db.tx_tracked))} />
                    <Row label="Transactions settled" value={count(num(db.tx_settled))} />
                </Section>
                <section className="rounded-lg border border-line bg-panel p-4">
                    <h2 className="mb-2 text-sm font-medium text-accent">Host</h2>
                    <dl className="divide-y divide-line">
                        <Row label="CPU cores" value={host.cpus} />
                        <Row label="Load (1 / 5 / 15 min)" value={host.load.map((n) => n.toFixed(2)).join(' / ')} />
                        <Row label="Memory used" value={`${bytes(used)} of ${bytes(host.memory_total)}`} />
                    </dl>
                    <Sparkline values={load} />
                    <p className="mt-2 text-xs text-muted">
                        In a container this is the machine's total, not the container's limit.
                    </p>
                </section>
            </div>
        </div>
    );
}

Stats.layout = layout;
