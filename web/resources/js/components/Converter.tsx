import { useEffect, useState } from 'react';

import { getJson } from '../lib/http';

interface Conversion {
    rate: number;
    result: number;
    path: string[];
}

const number = (value: number) => value.toLocaleString('en', { maximumFractionDigits: value >= 1 ? 4 : 10 });

export default function Converter({ homeCurrency }: { homeCurrency: string }) {
    const [assets, setAssets] = useState<string[]>([]);
    const [amount, setAmount] = useState('1');
    const [from, setFrom] = useState('BTC');
    const [to, setTo] = useState(homeCurrency);
    const [conversion, setConversion] = useState<Conversion>();
    const [error, setError] = useState<string>();

    useEffect(() => {
        getJson<string[]>('/convert/assets')
            .then(setAssets)
            .catch(() => setAssets([]));
    }, []);

    useEffect(() => {
        setTo(homeCurrency);
    }, [homeCurrency]);

    useEffect(() => {
        const value = Number(amount);
        if (!from || !to || !Number.isFinite(value) || value < 0) return;

        const abort = new AbortController();
        const timer = setTimeout(() => {
            const query = new URLSearchParams({
                from: from.toUpperCase(),
                to: to.toUpperCase(),
                amount: String(value),
            });
            getJson<Conversion>(`/convert?${query}`, abort.signal)
                .then((result) => {
                    setConversion(result);
                    setError(undefined);
                })
                .catch((e: Error) => {
                    if (e.name === 'AbortError') return;
                    setConversion(undefined);
                    setError(e.message === '404' ? `No route between ${from} and ${to}.` : 'Could not fetch prices.');
                });
        }, 300);

        return () => {
            clearTimeout(timer);
            abort.abort();
        };
    }, [amount, from, to]);

    const input =
        'w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm uppercase outline-none focus:border-zinc-900';

    return (
        <section className="rounded-lg border border-line bg-panel p-4">
            <h2 className="mb-3 text-sm font-medium">Converter</h2>
            <datalist id="assets">
                {assets.map((asset) => (
                    <option key={asset} value={asset} />
                ))}
            </datalist>
            <div className="flex flex-col gap-3">
                <input
                    aria-label="Amount"
                    className={`${input} normal-case`}
                    inputMode="decimal"
                    value={amount}
                    onChange={(e) => setAmount(e.target.value)}
                />
                <div className="flex items-center gap-2">
                    <input
                        aria-label="From"
                        list="assets"
                        className={input}
                        value={from}
                        onChange={(e) => setFrom(e.target.value.toUpperCase())}
                    />
                    <button
                        type="button"
                        aria-label="Swap"
                        className="rounded border border-line px-2 py-2 text-sm text-muted hover:text-accent"
                        onClick={() => {
                            setFrom(to);
                            setTo(from);
                        }}
                    >
                        ⇄
                    </button>
                    <input
                        aria-label="To"
                        list="assets"
                        className={input}
                        value={to}
                        onChange={(e) => setTo(e.target.value.toUpperCase())}
                    />
                </div>
            </div>
            <div className="mt-3 min-h-16 rounded bg-raised p-3 text-sm">
                {error && <p className="text-down">{error}</p>}
                {conversion && !error && (
                    <>
                        <p className="text-lg font-semibold tabular-nums text-ink">
                            {number(conversion.result)} <span className="text-muted">{to}</span>
                        </p>
                        <p className="mt-1 text-xs text-muted tabular-nums">
                            1 {from} = {number(conversion.rate)} {to}
                            {conversion.path.length > 2 && ` · via ${conversion.path.slice(1, -1).join(' → ')}`}
                        </p>
                    </>
                )}
            </div>
        </section>
    );
}
