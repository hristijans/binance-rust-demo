import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    error?: string;
}

export default function Field({ label, error, id, name, ...input }: Props) {
    const fieldId = id ?? name;

    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor={fieldId} className="text-sm text-muted">
                {label}
            </label>
            <input
                id={fieldId}
                name={name}
                className="rounded border border-line bg-raised px-3 py-2 text-sm text-ink transition outline-none placeholder:text-muted/60 focus:border-accent"
                {...input}
            />
            {error && <p className="text-sm text-down">{error}</p>}
        </div>
    );
}
