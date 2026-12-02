interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-bg px-6 text-ink">
            <main className="flex items-center gap-4 text-muted">
                <span className="border-r border-line pr-4 text-2xl font-medium text-accent">{error.status}</span>
                <p className="text-sm">{error.message}</p>
            </main>
        </div>
    );
}
