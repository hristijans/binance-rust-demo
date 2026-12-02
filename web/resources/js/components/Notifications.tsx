import { router, usePage } from '@inertiajs/react';
import { useEcho } from '@laravel/echo-react';
import { useCallback, useEffect, useState } from 'react';

import { formatPrice } from '../hooks/market';

interface AlertPayload {
    symbol: string;
    direction: 'above' | 'below';
    target_price: number;
    price: number;
}

interface TransactionPayload {
    chain: 'btc' | 'eth';
    hash: string;
    status: 'pending' | 'confirming' | 'final' | 'failed';
    confirmations: number;
}

interface Toast {
    id: number;
    tone: 'accent' | 'up' | 'down';
    title: string;
    body: string;
}

const settled = { btc: 3, eth: 12 };

/** Pushes from the server, shown as toasts: price alerts and transaction progress. */
export default function Notifications({ userId }: { userId: number }) {
    const [toasts, setToasts] = useState<Toast[]>([]);
    const { component } = usePage();

    const show = useCallback((toast: Omit<Toast, 'id'>) => {
        const id = Date.now() + Math.random();
        setToasts((current) => [...current.slice(-3), { ...toast, id }]);
        setTimeout(() => setToasts((current) => current.filter((t) => t.id !== id)), 9000);
    }, []);

    // Pages that list these records refetch them when something changes.
    const refresh = useCallback(() => {
        if (component === 'Alerts') router.reload({ only: ['active', 'triggered'] });
        if (component === 'Transactions') router.reload({ only: ['tracked'] });
    }, [component]);

    useEcho<AlertPayload>(`users.${userId}`, 'AlertTriggered', (alert) => {
        show({
            tone: 'accent',
            title: `${alert.symbol} price alert`,
            body: `Crossed ${alert.direction} ${formatPrice(alert.target_price)}. Now ${formatPrice(alert.price)}.`,
        });
        refresh();
    });

    useEcho<TransactionPayload>(`users.${userId}`, 'TransactionUpdated', (tx) => {
        const name = `${tx.chain.toUpperCase()} ${tx.hash.slice(0, 8)}…${tx.hash.slice(-6)}`;
        show(
            tx.status === 'failed'
                ? { tone: 'down', title: 'Transaction failed', body: `${name} was reverted.` }
                : tx.status === 'final'
                  ? { tone: 'up', title: 'Transaction settled', body: `${name} has ${tx.confirmations} confirmations.` }
                  : {
                        tone: 'accent',
                        title: 'Transaction update',
                        body: `${name}: ${tx.confirmations}/${settled[tx.chain]} confirmations.`,
                    },
        );
        refresh();
    });

    useEffect(() => () => setToasts([]), []);

    return (
        <div className="pointer-events-none fixed right-4 bottom-4 z-50 flex w-80 flex-col gap-2">
            {toasts.map((toast) => (
                <div
                    key={toast.id}
                    role="status"
                    className={`pointer-events-auto rounded-lg border bg-raised p-3 text-sm shadow-xl ${
                        toast.tone === 'up'
                            ? 'border-up/60'
                            : toast.tone === 'down'
                              ? 'border-down/60'
                              : 'border-accent/60'
                    }`}
                >
                    <p className="font-medium text-ink">{toast.title}</p>
                    <p className="mt-0.5 text-muted">{toast.body}</p>
                </div>
            ))}
        </div>
    );
}
