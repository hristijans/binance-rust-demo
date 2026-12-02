import { Form, router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { getJson } from '../lib/http';
import { layout } from '../layouts/AppLayout';

type Chain = 'btc' | 'eth';
type Status = 'pending' | 'confirming' | 'final' | 'failed';

interface Output {
    address: string | null;
    amount: number;
}

interface Lookup {
    chain: Chain;
    hash: string;
    status: Status;
    confirmations: number;
    block_height: number | null;
    block_time: number | null;
    fee: number | null;
    amount: number;
    from: string[];
    to: Output[];
    explorer_url: string;
}

interface Tracked {
    id: number;
    chain: Chain;
    hash: string;
    status: Status;
    confirmations: number;
    block_height: number | null;
    amount: number;
    fee: number | null;
    seen: boolean;
    explorer_url: string | null;
}

const settled: Record<Chain, number> = { btc: 3, eth: 12 };
const unit: Record<Chain, string> = { btc: 'BTC', eth: 'ETH' };
const tones: Record<Status, string> = {
    pending: 'bg-accent/15 text-accent',
    confirming: 'bg-accent/15 text-accent',
    final: 'bg-up/15 text-up',
    failed: 'bg-down/15 text-down',
};

const short = (hash: string) => `${hash.slice(0, 10)}…${hash.slice(-8)}`;
const amount = (value: number) => value.toLocaleString('en', { maximumFractionDigits: 8 });

function Pill({ status }: { status: Status }) {
    return <span className={`rounded px-2 py-0.5 text-xs font-medium capitalize ${tones[status]}`}>{status}</span>;
}

function Progress({ chain, confirmations, status }: { chain: Chain; confirmations: number; status: Status }) {
    const share = Math.min(1, confirmations / settled[chain]);
    return (
        <div className="flex items-center gap-2 text-xs text-muted tabular-nums">
            <div className="h-1.5 w-24 overflow-hidden rounded bg-raised">
                <div
                    className={`h-full ${status === 'failed' ? 'bg-down' : status === 'final' ? 'bg-up' : 'bg-accent'}`}
                    style={{ width: `${share * 100}%` }}
                />
            </div>
            {Math.min(confirmations, settled[chain])}/{settled[chain]}
        </div>
    );
}

export default function Transactions({ tracked }: { tracked: Tracked[] }) {
    const [hash, setHash] = useState('');
    const [result, setResult] = useState<Lookup>();
    const [message, setMessage] = useState<string>();
    const [busy, setBusy] = useState(false);

    const check = async (event: FormEvent) => {
        event.preventDefault();
        const value = hash.trim().toLowerCase();
        setResult(undefined);
        setMessage(undefined);
        setBusy(true);
        try {
            setResult(await getJson<Lookup>(`/transactions/lookup?hash=${encodeURIComponent(value)}`));
        } catch (error) {
            const status = (error as Error).message;
            setMessage(
                status === '400'
                    ? 'That does not look like a transaction hash: Bitcoin hashes are 64 hex characters, Ethereum hashes start with 0x.'
                    : status === '404'
                      ? 'Neither network knows this transaction. It may be too new, or the hash may be wrong. You can still track it.'
                      : 'Could not reach the network. Try again in a moment.',
            );
        } finally {
            setBusy(false);
        }
    };

    const alreadyTracked = (h: string) => tracked.some((t) => t.hash === h.toLowerCase());
    const trackable = result?.hash ?? hash.trim().toLowerCase();

    return (
        <div className="mx-auto flex max-w-5xl flex-col gap-4">
            <section className="rounded-lg border border-line bg-panel p-5">
                <h1 className="text-lg font-semibold">Transaction checker</h1>
                <p className="mt-1 mb-4 text-sm text-muted">
                    Paste a Bitcoin or Ethereum transaction hash. The network is detected from its shape.
                </p>
                <form onSubmit={check} className="flex gap-2">
                    <input
                        value={hash}
                        onChange={(e) => setHash(e.target.value)}
                        placeholder="0x… or 64 hex characters"
                        aria-label="Transaction hash"
                        spellCheck={false}
                        className="min-w-0 flex-1 rounded border border-line bg-raised px-3 py-2 font-mono text-sm outline-none placeholder:text-muted/60 focus:border-accent"
                    />
                    <button
                        type="submit"
                        disabled={busy || !hash.trim()}
                        className="rounded bg-accent px-5 py-2 text-sm font-semibold text-accent-ink hover:brightness-110 disabled:opacity-50"
                    >
                        {busy ? 'Checking…' : 'Check'}
                    </button>
                </form>

                {message && <p className="mt-4 rounded bg-raised p-3 text-sm text-muted">{message}</p>}

                {result && (
                    <div className="mt-4 rounded border border-line bg-raised p-4">
                        <div className="flex flex-wrap items-center gap-3">
                            <span className="rounded bg-panel px-2 py-0.5 text-xs font-semibold">
                                {unit[result.chain]}
                            </span>
                            <Pill status={result.status} />
                            <Progress
                                chain={result.chain}
                                confirmations={result.confirmations}
                                status={result.status}
                            />
                            <a
                                href={result.explorer_url}
                                target="_blank"
                                rel="noreferrer"
                                className="ml-auto text-sm text-accent hover:underline"
                            >
                                View on explorer ↗
                            </a>
                        </div>
                        <p className="mt-3 font-mono text-xs break-all text-muted">{result.hash}</p>
                        <dl className="mt-4 grid gap-4 text-sm sm:grid-cols-4">
                            <div>
                                <dt className="text-muted">Amount</dt>
                                <dd className="tabular-nums">
                                    {amount(result.amount)} {unit[result.chain]}
                                </dd>
                            </div>
                            <div>
                                <dt className="text-muted">Fee</dt>
                                <dd className="tabular-nums">
                                    {result.fee === null
                                        ? 'Not final yet'
                                        : `${amount(result.fee)} ${unit[result.chain]}`}
                                </dd>
                            </div>
                            <div>
                                <dt className="text-muted">Block</dt>
                                <dd className="tabular-nums">{result.block_height ?? 'Not mined yet'}</dd>
                            </div>
                            <div>
                                <dt className="text-muted">Time</dt>
                                <dd>{result.block_time ? new Date(result.block_time * 1000).toLocaleString() : '—'}</dd>
                            </div>
                        </dl>
                        <div className="mt-4 grid gap-4 text-xs sm:grid-cols-2">
                            <div>
                                <p className="mb-1 text-sm text-muted">From</p>
                                {result.from.map((address) => (
                                    <p key={address} className="font-mono break-all">
                                        {address}
                                    </p>
                                ))}
                            </div>
                            <div>
                                <p className="mb-1 text-sm text-muted">To</p>
                                {result.to.map((output, index) => (
                                    <p key={index} className="font-mono break-all">
                                        {output.address ?? 'Contract creation'}{' '}
                                        <span className="text-muted">· {amount(output.amount)}</span>
                                    </p>
                                ))}
                            </div>
                        </div>
                    </div>
                )}

                {(result || message?.includes('You can still track')) && trackable && (
                    <div className="mt-4">
                        {alreadyTracked(trackable) ? (
                            <p className="text-sm text-up">You are tracking this transaction.</p>
                        ) : result?.status === 'final' || result?.status === 'failed' ? (
                            <p className="text-sm text-muted">
                                This transaction has already {result.status === 'final' ? 'settled' : 'failed'}, so
                                there is nothing to wait for.
                            </p>
                        ) : (
                            <Form action="/transactions" method="post" transform={() => ({ hash: trackable })}>
                                {({ processing, errors }) => (
                                    <>
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            className="rounded border border-accent px-4 py-2 text-sm font-medium text-accent hover:bg-accent/10 disabled:opacity-50"
                                        >
                                            Track until it settles
                                        </button>
                                        {errors.hash && <p className="mt-2 text-sm text-down">{errors.hash}</p>}
                                    </>
                                )}
                            </Form>
                        )}
                    </div>
                )}
            </section>

            <section className="rounded-lg border border-line bg-panel">
                <h2 className="border-b border-line px-5 py-3 text-sm font-medium">
                    Tracked transactions ({tracked.length})
                </h2>
                {tracked.length === 0 && (
                    <p className="px-5 py-10 text-center text-sm text-muted">
                        Nothing tracked yet. You are notified here as soon as a transaction confirms.
                    </p>
                )}
                <ul>
                    {tracked.map((tx) => (
                        <li
                            key={tx.id}
                            className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-line px-5 py-3 text-sm last:border-0"
                        >
                            <span className="w-10 rounded bg-raised px-2 py-0.5 text-center text-xs font-semibold">
                                {unit[tx.chain]}
                            </span>
                            {tx.explorer_url ? (
                                <a
                                    href={tx.explorer_url}
                                    target="_blank"
                                    rel="noreferrer"
                                    className="font-mono text-xs text-ink hover:text-accent"
                                >
                                    {short(tx.hash)}
                                </a>
                            ) : (
                                <span className="font-mono text-xs">{short(tx.hash)}</span>
                            )}
                            {tx.seen ? (
                                <Pill status={tx.status} />
                            ) : (
                                <span className="rounded bg-raised px-2 py-0.5 text-xs text-muted">Not seen yet</span>
                            )}
                            <Progress chain={tx.chain} confirmations={tx.confirmations} status={tx.status} />
                            <span className="ml-auto flex items-center gap-4 tabular-nums">
                                {tx.seen && (
                                    <span className="text-muted">
                                        {amount(tx.amount)} {unit[tx.chain]}
                                    </span>
                                )}
                                <button
                                    type="button"
                                    onClick={() => router.delete(`/transactions/${tx.id}`, { preserveScroll: true })}
                                    className="text-muted hover:text-down"
                                    aria-label={`Stop tracking ${short(tx.hash)}`}
                                >
                                    ✕
                                </button>
                            </span>
                        </li>
                    ))}
                </ul>
            </section>
        </div>
    );
}

Transactions.layout = layout;
