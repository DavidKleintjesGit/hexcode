import { Link, router } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import Icon from '@/components/Icon';
import MagicLines from '@/components/MagicLines';
import RuneOption from '@/components/RuneOption';
import Sigil from '@/components/Sigil';
import AppLayout from '@/layouts/AppLayout';
import { continueSession } from '@/desktop';
import { toast } from '@/toast';
import type { Dismissal } from '@/types/concept';

const warningClasses: Record<string, string> = {
    green: 'bg-green-soft text-green',
    gold: 'bg-gold-soft text-gold',
    red: 'bg-red/15 text-red',
};

export default function Create({ dismissal }: { dismissal: Dismissal }) {
    const [chosen, setChosen] = useState<string[]>(
        dismissal.items.filter((item) => item.chosen).map((item) => item.item),
    );
    const [weaving, setWeaving] = useState(false);
    const [casting, setCasting] = useState(false);
    const [sent, setSent] = useState(false);

    const lines = useMemo(() => {
        const picked = dismissal.items.filter((item) => chosen.includes(item.item));
        if (!picked.length) {
            return [{ key: 'none', text: 'Kies wat er weg mag.' }];
        }
        return [
            { key: 'heading', text: dismissal.heading },
            ...picked.map((item) => ({ key: `item-${item.item}`, text: `- ${item.instruction}` })),
            { key: 'gap-closing', text: '' },
            { key: 'closing', text: dismissal.closing },
            { key: 'gap-context', text: '' },
            ...dismissal.context.map((text, index) => ({ key: `context-${index}`, text })),
        ];
    }, [chosen, dismissal]);

    const cast = () => {
        setCasting(true);
        if (dismissal.sessionId && dismissal.session) {
            void continueSession(
                dismissal.sessionId,
                dismissal.session,
                lines.map((line) => line.text).join('\n'),
            ).then(() => {
                setSent(true);
                window.setTimeout(() => setCasting(false), 1200);
            });
            return;
        }
        router.post(
            dismissal.looseCopy ? '/opgeruimde-kopieen' : '/opruimen',
            dismissal.looseCopy
                ? { project: dismissal.project, name: dismissal.looseCopy, items: chosen }
                : { card: dismissal.key, items: chosen },
            {
                preserveScroll: true,
                preserveState: true,
                onSuccess: () => {
                    setSent(true);
                    toast(
                        `De opruimopdracht voor ${dismissal.key} staat klaar in Claude: druk daar op Enter om te starten`,
                    );
                },
                onError: () => toast('Claude kon niet gestart worden'),
                onFinish: () => window.setTimeout(() => setCasting(false), 1200),
            },
        );
    };

    return (
        <AppLayout title={`${dismissal.key} opruimen`}>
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
                    aria-label={`Opruimen voor ${dismissal.key}`}
                    className="relative flex w-full max-w-[660px] flex-col gap-5 rounded-[20px] border border-line bg-panel px-5 py-7 shadow-[0_0_40px_-12px_var(--red)] sm:px-9 sm:py-8"
                >
                    <div className="flex flex-col items-center gap-1.5 text-center">
                        <Sigil colour="var(--red)" casting={casting} />
                        <span className="font-mono text-[13px] text-red">
                            {dismissal.key} · {dismissal.project}
                        </span>
                        <h1 className="font-serif text-3xl leading-tight font-semibold">Wat ruim je op?</h1>
                        <p className="text-[14.5px] text-muted">{dismissal.title}</p>
                    </div>

                    <div className="flex flex-col">
                        <h2 className="mb-1 text-xs font-semibold tracking-wide text-muted uppercase">
                            {dismissal.found}
                        </h2>
                        {dismissal.items.length === 0 && (
                            <p className="text-[13.5px] text-muted">{dismissal.nothingFound}</p>
                        )}
                        {dismissal.items.map((item) => (
                            <RuneOption
                                key={item.item}
                                danger
                                checked={chosen.includes(item.item)}
                                onChange={(checked) =>
                                    setChosen((current) =>
                                        checked
                                            ? [...current, item.item]
                                            : current.filter((value) => value !== item.item),
                                    )
                                }
                            >
                                <span>
                                    {item.label} <code className="font-mono text-[12.5px] break-all">{item.name}</code>
                                </span>
                                {item.warning && (
                                    <span
                                        className={`mt-1 self-start rounded-md px-[7px] py-0.5 text-[12.5px] font-semibold ${warningClasses[item.tone] ?? warningClasses.gold}`}
                                    >
                                        {item.tone === 'green' ? '✓' : item.tone === 'red' ? '⛔' : '⚠'} {item.warning}
                                    </span>
                                )}
                            </RuneOption>
                        ))}
                    </div>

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
                            disabled={casting || chosen.length === 0}
                            className="flex h-11 items-center gap-2 rounded-[11px] bg-red px-[18px] text-[15px] font-semibold text-[hsl(4_60%_14%)] shadow-[0_0_22px_color-mix(in_srgb,var(--red)_40%,transparent)] disabled:opacity-50 disabled:shadow-none"
                        >
                            <Icon name="flame" size={16} />
                            Opruimen in Claude
                        </button>
                    </div>
                    {sent && (
                        <p className="text-[13px] text-green">
                            {dismissal.session
                                ? `✓ De opdracht staat op je klembord: plak hem in "${dismissal.session}" en druk op Enter.`
                                : '✓ De opdracht staat in een nieuwe Claude-sessie. Druk daar op Enter.'}
                        </p>
                    )}
                </section>
            </div>
        </AppLayout>
    );
}
