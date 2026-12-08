import { Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import Icon from '@/components/Icon';
import AppLayout from '@/layouts/AppLayout';
import { toast } from '@/toast';
import type { Summon } from '@/types/concept';

export default function Create({ summon }: { summon: Summon }) {
    const [done, setDone] = useState(0);
    const appeared = done >= summon.steps.length;

    useEffect(() => {
        if (appeared) {
            return;
        }
        const timer = setTimeout(() => setDone((count) => count + 1), 1100);
        return () => clearTimeout(timer);
    }, [done, appeared]);

    return (
        <AppLayout title={`${summon.key} oproepen`}>
            <div className="relative flex min-h-[calc(100vh-56px)] items-center justify-center">
                <div
                    aria-hidden="true"
                    className="pointer-events-none absolute top-1/2 left-1/2 size-[900px] -translate-x-1/2 -translate-y-1/2 rounded-full"
                    style={{ background: 'radial-gradient(circle, var(--soft), transparent 62%)' }}
                />
                <section
                    aria-label={`Werkkopie oproepen voor ${summon.key}`}
                    className={`relative flex w-full max-w-[620px] flex-col gap-5 rounded-[20px] border border-magic-line bg-panel px-9 py-8 shadow-[var(--glow)] ${appeared ? 'fx-shimmer fx-conjure fx-shimmer-panel' : ''}`}
                >
                    <div className="flex flex-col items-center gap-2 text-center">
                        <div className="relative h-[72px] w-[110px]" aria-hidden="true">
                            <Icon
                                name="star"
                                size={34}
                                className="fx-sparkle absolute top-[18px] left-[38px] fill-gold-soft text-gold"
                            />
                            {!appeared && (
                                <>
                                    <span className="fx-orbit -mt-1 -ml-1 size-2 rounded-full bg-accent shadow-[0_0_10px_var(--accent)]" />
                                    <span className="fx-orbit -mt-[3px] -ml-[3px] size-1.5 rounded-full bg-gold shadow-[0_0_10px_var(--gold)] [animation-direction:reverse] [animation-duration:4s]" />
                                </>
                            )}
                        </div>
                        <span className="font-mono text-[13px] text-accent-ink">
                            {summon.key} · {summon.project}
                        </span>
                        <h1 className="font-serif text-3xl leading-tight font-semibold">
                            {appeared ? 'Je werkkopie is verschenen' : 'Je werkkopie verschijnt'}
                        </h1>
                        <p className="text-[14.5px] text-muted">{summon.title}</p>
                    </div>

                    <ol className="flex flex-col border-t border-line">
                        {summon.steps.map((step, index) => {
                            const state = index < done ? 'done' : index === done ? 'busy' : 'wait';
                            return (
                                <li
                                    key={step}
                                    className="fx-rise flex items-center gap-3 border-b border-line px-0.5 py-3 text-[14.5px]"
                                    style={{ animationDelay: `${index * 0.12}s` }}
                                >
                                    <span
                                        aria-hidden="true"
                                        className={`grid size-[22px] shrink-0 place-items-center rounded-full text-xs font-semibold ${state === 'done' ? 'bg-green-soft text-green' : state === 'busy' ? 'bg-gold-soft text-gold' : ''}`}
                                    >
                                        {state === 'done' ? '✓' : state === 'busy' ? '✦' : ''}
                                    </span>
                                    <span className={`flex-1 ${state === 'wait' ? 'text-muted' : ''}`}>{step}</span>
                                    {state === 'busy' && <span className="text-[13px] text-gold">bezig…</span>}
                                </li>
                            );
                        })}
                    </ol>

                    <div className="flex flex-col gap-3 rounded-[14px] bg-soft px-[18px] py-4">
                        <span className="text-[13px] text-muted">
                            {appeared ? 'Klaar om te gebruiken' : 'Zodra hij er is'}
                        </span>
                        <div className="flex flex-wrap gap-2">
                            <a
                                href={`http://${summon.site}`}
                                target="_blank"
                                rel="noreferrer"
                                aria-disabled={!appeared}
                                className={`fx-btn flex h-10 items-center gap-2 rounded-[10px] bg-accent px-4 text-sm font-semibold text-on-accent ${appeared ? '' : 'pointer-events-none opacity-55'}`}
                            >
                                <Icon name="globe" size={15} />
                                Open {summon.site}
                            </a>
                            <button
                                type="button"
                                disabled={!appeared}
                                onClick={() => toast('Opdracht voor Claude gekopieerd')}
                                className="h-10 rounded-[10px] border border-line px-3.5 text-sm font-medium disabled:opacity-55"
                            >
                                Kopieer opdracht voor Claude
                            </button>
                        </div>
                    </div>
                    <Link href="/" className="self-center text-[13.5px] text-muted hover:text-ink">
                        {appeared ? 'Terug naar het bord' : 'Verder op het bord, dit loopt door'}
                    </Link>
                </section>
            </div>
        </AppLayout>
    );
}
