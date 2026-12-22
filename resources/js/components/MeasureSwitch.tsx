import { router } from '@inertiajs/react';
import { useEffect } from 'react';

import type { UsageMeasure } from '@/types/concept';

const STORAGE_KEY = 'hexcode:usage-measure';

/** The current page's address with its measure set, leaving out the default. */
export function withMeasure(href: string, measure: UsageMeasure) {
    const url = new URL(href, window.location.origin);
    if (measure === 'gewicht') {
        url.searchParams.set('maat', measure);
    } else {
        url.searchParams.delete('maat');
    }
    return `${url.pathname}${url.search}`;
}

/** Switches a usage page between tokens counted and their weight; the choice is kept for the next visit. */
export default function MeasureSwitch({ measure }: { measure: UsageMeasure }) {
    useEffect(() => {
        const stored = localStorage.getItem(STORAGE_KEY);
        if (stored === 'gewicht' && measure === 'aantal' && !window.location.search.includes('maat=')) {
            router.visit(withMeasure(window.location.href, 'gewicht'), { replace: true, preserveScroll: true });
            return;
        }
        // Loads the page in the other measure ahead, so switching shows it at once.
        router.prefetch(
            withMeasure(window.location.href, measure === 'aantal' ? 'gewicht' : 'aantal'),
            { preserveScroll: true },
            { cacheFor: '5m' },
        );
    }, [measure]);

    const choose = (chosen: UsageMeasure) => {
        localStorage.setItem(STORAGE_KEY, chosen);
        if (chosen !== measure) {
            router.visit(withMeasure(window.location.href, chosen), { preserveScroll: true });
        }
    };

    return (
        <div
            className="flex h-10 items-center gap-0.5 rounded-[10px] border border-line bg-panel p-0.5 text-sm"
            role="group"
            aria-label="Meten in"
        >
            {(
                [
                    ['aantal', 'Aantal'],
                    ['gewicht', 'Gewicht'],
                ] as const
            ).map(([key, label]) => (
                <button
                    key={key}
                    type="button"
                    aria-pressed={measure === key}
                    onClick={() => choose(key)}
                    className={`h-full cursor-pointer rounded-lg px-3.5 ${measure === key ? 'bg-card font-semibold text-ink' : 'text-muted hover:text-ink'}`}
                >
                    {label}
                </button>
            ))}
        </div>
    );
}
