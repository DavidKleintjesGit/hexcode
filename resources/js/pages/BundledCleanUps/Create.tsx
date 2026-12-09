import { Link, router } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import Icon from '@/components/Icon';
import MagicLines from '@/components/MagicLines';
import RuneOption from '@/components/RuneOption';
import Sigil from '@/components/Sigil';
import AppLayout from '@/layouts/AppLayout';
import { toast } from '@/toast';
import type { Dismissal } from '@/types/concept';

const warningClasses: Record<string, string> = {
    green: 'bg-green-soft text-green',
    gold: 'bg-gold-soft text-gold',
    red: 'bg-red/15 text-red',
};

/** The clean-up of several tickets at once: what was found per ticket, and one prompt for one Claude session. */
export default function Create({ dismissals }: { dismissals: Dismissal[] }) {
    const [chosen, setChosen] = useState<Record<string, string[]>>(() =>
        Object.fromEntries(
            dismissals.map((dismissal) => [
                dismissal.key,
                dismissal.items.filter((item) => item.chosen).map((item) => item.item),
            ]),
        ),
    );
    const [weaving, setWeaving] = useState(false);
    const [casting, setCasting] = useState(false);
    const [sent, setSent] = useState(false);
    const keys = dismissals.map((dismissal) => dismissal.key).join(', ');
    const chosenCount = Object.values(chosen).flat().length;

    const lines = useMemo(() => {
        const parts = dismissals.flatMap((dismissal) => {
            const picked = dismissal.items.filter((item) => chosen[dismissal.key]?.includes(item.item));
            if (!picked.length) {
                return [];
            }
            return [
                { key: `${dismissal.key}-heading`, text: dismissal.heading },
                ...picked.map((item) => ({ key: `${dismissal.key}-${item.item}`, text: `- ${item.instruction}` })),
                { key: `${dismissal.key}-gap`, text: '' },
                ...dismissal.context.map((text, index) => ({ key: `${dismissal.key}-context-${index}`, text })),
                { key: `${dismissal.key}-end`, text: '' },
            ];
        });
        if (!parts.length) {
            return [{ key: 'none', text: 'Kies wat er weg mag.' }];
        }
        return [...parts, { key: 'closing', text: dismissals[0].closing }];
    }, [chosen, dismissals]);

    const cast = () => {
        setCasting(true);
        router.post(
            '/gebundelde-opruimingen',
            { cards: dismissals.map((dismissal) => ({ card: dismissal.key, items: chosen[dismissal.key] ?? [] })) },
            {
                preserveScroll: true,
                preserveState: true,
                onSuccess: () => {
                    setSent(true);
                    toast(`De opruimopdracht voor ${keys} staat klaar in Claude: druk daar op Enter om te starten`);
                },
                onError: () => toast('Claude kon niet gestart worden'),
                onFinish: () => window.setTimeout(() => setCasting(false), 1200),
            },
        );
    };

    return (
        <AppLayout title={`${dismissals.length} tickets opruimen`}>
            <div className="relative flex min-h-[calc(100vh-160px)] items-center justify-center py-6 md:min-h-[calc(100vh-56px)]">
                <div
                    aria-hidden="true"
                    className="pointer-events-none absolute top-[40%] left-1/2 size-[900px] -translate-x-1/2 -translate-y-1/2 rounded-full"
                    style={{
                        background:
                            'radial-gradient(circle, color-mix(in srgb, var(--red) 14%, transparent), transparent 60%)',
                    }}
                />
                <section
                    aria-label={`Opruimen voor ${keys}`}
                    className="relative flex w-full max-w-[700px] flex-col gap-5 rounded-[20px] border border-line bg-panel px-5 py-7 shadow-[0_0_40px_-12px_var(--red)] sm:px-9 sm:py-8"
                >
                    <div className="flex flex-col items-center gap-1.5 text-center">
                        <Sigil colour="var(--red)" casting={casting} />
                        <span className="font-mono text-[13px] text-red">{keys}</span>
                        <h1 className="font-serif text-3xl leading-tight font-semibold">
                            {dismissals.length} tickets opruimen
                        </h1>
                        <p className="text-[14.5px] text-muted">Eén opdracht voor Claude, voor alles wat je kiest.</p>
                    </div>

                    {dismissals.map((dismissal) => (
                        <div key={dismissal.key} className="flex flex-col">
                            <h2 className="mb-1 flex min-w-0 items-baseline gap-2 text-[13px]">
                                <span className="shrink-0 font-mono font-semibold whitespace-nowrap text-accent-ink">
                                    {dismissal.key}
                                </span>
                                <span className="min-w-0 truncate text-muted">{dismissal.title}</span>
                            </h2>
                            {dismissal.items.length === 0 && (
                                <p className="text-[13.5px] text-muted">{dismissal.nothingFound}</p>
                            )}
                            {dismissal.items.map((item) => (
                                <RuneOption
                                    key={item.item}
                                    danger
                                    checked={chosen[dismissal.key]?.includes(item.item) ?? false}
                                    onChange={(checked) =>
                                        setChosen((current) => {
                                            const items = current[dismissal.key] ?? [];
                                            return {
                                                ...current,
                                                [dismissal.key]: checked
                                                    ? [...items, item.item]
                                                    : items.filter((value) => value !== item.item),
                                            };
                                        })
                                    }
                                >
                                    <span>
                                        {item.label}{' '}
                                        <code className="font-mono text-[12.5px] break-all">{item.name}</code>
                                    </span>
                                    {item.warning && (
                                        <span
                                            className={`mt-1 self-start rounded-md px-[7px] py-0.5 text-[12.5px] font-semibold ${warningClasses[item.tone] ?? warningClasses.gold}`}
                                        >
                                            {item.tone === 'green' ? '✓' : item.tone === 'red' ? '⛔' : '⚠'}{' '}
                                            {item.warning}
                                        </span>
                                    )}
                                </RuneOption>
                            ))}
                        </div>
                    ))}

                    <div className="flex flex-col gap-2 rounded-[14px] bg-work px-4 py-3.5">
                        <span className="flex items-center justify-between text-[12.5px] text-muted">
                            Opdracht voor Claude
                            {weaving && <span className="text-gold">✦ wordt opgebouwd…</span>}
                        </span>
                        <MagicLines lines={lines} onWeave={setWeaving} />
                    </div>

                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <Link href="/" className="text-[13.5px] text-muted hover:text-ink">
                            ← Terug naar het bord
                        </Link>
                        <button
                            type="button"
                            onClick={cast}
                            disabled={casting || chosenCount === 0}
                            className="flex h-11 items-center gap-2 rounded-[11px] bg-red px-[18px] text-[15px] font-semibold text-[hsl(4_60%_14%)] shadow-[0_0_22px_color-mix(in_srgb,var(--red)_40%,transparent)] disabled:opacity-50 disabled:shadow-none"
                        >
                            <Icon name="flame" size={16} />
                            Opruimen in Claude
                        </button>
                    </div>
                    {sent && (
                        <p className="text-[13px] text-green">
                            ✓ De opdracht staat in een nieuwe Claude-sessie. Druk daar op Enter.
                        </p>
                    )}
                </section>
            </div>
        </AppLayout>
    );
}
