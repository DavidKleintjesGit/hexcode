import { useEffect, useRef, useState } from 'react';

import Icon from '@/components/Icon';

export interface SortKey {
    value: string;
    label: string;
    hint: string;
}

const levelNames = ['Eerst op', 'Dan op', 'Daarna op'];

/**
 * Chooses up to three sort keys in order: a button that names the chosen order and opens a panel with one
 * row of keys per level. A key chosen on a level is left out of the levels below it.
 */
export default function Sorter({
    keys,
    value,
    onChange,
}: {
    keys: SortKey[];
    value: string[];
    onChange: (value: string[]) => void;
}) {
    const [open, setOpen] = useState(false);
    const rootRef = useRef<HTMLDivElement>(null);
    const labelOf = (key: string) => keys.find((sortKey) => sortKey.value === key)?.label ?? key;

    useEffect(() => {
        if (!open) {
            return;
        }
        const close = (event: PointerEvent) => {
            if (!rootRef.current?.contains(event.target as Node)) {
                setOpen(false);
            }
        };
        const escape = (event: KeyboardEvent) => event.key === 'Escape' && setOpen(false);
        window.addEventListener('pointerdown', close);
        window.addEventListener('keydown', escape);
        return () => {
            window.removeEventListener('pointerdown', close);
            window.removeEventListener('keydown', escape);
        };
    }, [open]);

    const choose = (level: number, key: string | null) => {
        const kept = value.slice(0, level);
        const rest = value.slice(level + 1).filter((other) => other !== key);
        onChange(
            key === null ? kept : [...kept, key, ...rest].filter((item, index, all) => all.indexOf(item) === index),
        );
    };

    return (
        <div ref={rootRef} className="relative min-w-0 flex-1 basis-[calc(50%-6px)] sm:flex-none sm:basis-auto">
            <button
                type="button"
                aria-label="Volgorde"
                aria-expanded={open}
                onClick={() => setOpen((shown) => !shown)}
                className={`flex h-10 w-full items-center gap-2 rounded-[10px] border bg-panel px-3 text-sm font-medium sm:min-w-[190px] ${open ? 'border-accent text-ink' : 'border-line text-ink'}`}
            >
                <Icon name="star" size={15} className="shrink-0 text-accent-ink" />
                <span className="min-w-0 flex-1 truncate text-left">
                    {value.length ? value.map(labelOf).join(' › ') : 'Standaard volgorde'}
                </span>
                <span
                    aria-hidden="true"
                    className={`text-[10px] text-muted transition-transform ${open ? 'rotate-180' : ''}`}
                >
                    ▼
                </span>
            </button>
            {open && (
                <div
                    role="dialog"
                    aria-label="Sorteren"
                    className="absolute top-12 right-0 z-30 flex w-[min(360px,calc(100vw-2rem))] flex-col gap-3 rounded-[14px] border border-line bg-panel p-3.5 shadow-[0_18px_40px_-12px_rgb(0_0_0/0.55)]"
                >
                    {levelNames.map((levelName, level) => {
                        if (level > value.length) {
                            return null;
                        }
                        const taken = value.slice(0, level);
                        return (
                            <div key={levelName} className="flex flex-col gap-1.5">
                                <span className="text-[11.5px] font-semibold tracking-wide text-muted uppercase">
                                    {levelName}
                                </span>
                                <div className="flex flex-wrap gap-1.5">
                                    {keys
                                        .filter((sortKey) => !taken.includes(sortKey.value))
                                        .map((sortKey) => (
                                            <button
                                                key={sortKey.value}
                                                type="button"
                                                title={sortKey.hint}
                                                aria-pressed={value[level] === sortKey.value}
                                                onClick={() => choose(level, sortKey.value)}
                                                className="h-8 rounded-lg border border-line px-2.5 text-[13px] font-medium text-muted hover:border-accent-line hover:text-ink aria-pressed:border-accent aria-pressed:bg-soft aria-pressed:text-accent-ink"
                                            >
                                                {sortKey.label}
                                            </button>
                                        ))}
                                    <button
                                        type="button"
                                        aria-pressed={value[level] === undefined}
                                        onClick={() => choose(level, null)}
                                        className="h-8 rounded-lg border border-dashed border-line px-2.5 text-[13px] text-muted hover:text-ink aria-pressed:border-accent aria-pressed:text-accent-ink"
                                    >
                                        {level === 0 ? 'Standaard' : 'Niets'}
                                    </button>
                                </div>
                            </div>
                        );
                    })}
                </div>
            )}
        </div>
    );
}
