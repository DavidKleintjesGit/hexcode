import { Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import AppLayout from '@/layouts/AppLayout';
import type { Dismissal } from '@/types/concept';

const embers = Array.from({ length: 16 }, (_, index) => ({
    left: 50 + Math.sin(index * 2.4) * 28,
    drift: Math.cos(index * 1.7) * 34,
    delay: (index * 0.37) % 2.2,
    duration: 1.6 + ((index * 0.53) % 1.2),
}));

export default function Create({ dismissal }: { dismissal: Dismissal }) {
    const [done, setDone] = useState(0);
    const total = dismissal.steps.length;
    const gone = done >= total;
    const progress = done / total;

    useEffect(() => {
        if (gone) {
            return;
        }
        const timer = setTimeout(() => setDone((count) => count + 1), 1100);
        return () => clearTimeout(timer);
    }, [done, gone]);

    return (
        <AppLayout title={`${dismissal.key} opruimen`}>
            <div className="relative flex min-h-[calc(100vh-160px)] md:min-h-[calc(100vh-56px)] items-center justify-center">
                <div
                    aria-hidden="true"
                    className="pointer-events-none absolute top-1/2 left-1/2 size-[900px] -translate-x-1/2 -translate-y-1/2 rounded-full transition-opacity duration-1000"
                    style={{
                        background:
                            'radial-gradient(circle, color-mix(in srgb, var(--red) 14%, transparent), transparent 60%)',
                        opacity: gone ? 0.25 : 1,
                    }}
                />
                <section
                    aria-label={`Werkkopie opruimen voor ${dismissal.key}`}
                    className="relative flex w-full max-w-[620px] flex-col gap-5 rounded-[20px] border border-line bg-panel px-5 py-7 sm:px-9 sm:py-8 shadow-[0_0_40px_-12px_var(--red)]"
                >
                    <div className="flex flex-col items-center gap-2 text-center">
                        <div className="relative grid size-[120px] place-items-center" aria-hidden="true">
                            {!gone &&
                                embers.map((ember, index) => (
                                    <span
                                        key={index}
                                        className="fx-ember absolute bottom-[38%] size-[3px] rounded-full"
                                        style={
                                            {
                                                left: `${ember.left}%`,
                                                '--drift': `${ember.drift}px`,
                                                animationDelay: `${ember.delay}s`,
                                                animationDuration: `${ember.duration}s`,
                                                background: index % 3 === 0 ? 'var(--gold)' : 'var(--red)',
                                            } as React.CSSProperties
                                        }
                                    />
                                ))}
                            {gone && <span className="fx-flash absolute inset-0 rounded-full border-2 border-gold" />}
                            {gone && (
                                <svg viewBox="0 0 120 120" className="fx-afterglow absolute size-[104px] text-muted">
                                    <path
                                        d="M60 18l36.4 21v42L60 102l-36.4-21V39z"
                                        fill="none"
                                        stroke="currentColor"
                                        strokeWidth="1.4"
                                        strokeDasharray="3 6"
                                    />
                                </svg>
                            )}
                            <svg
                                viewBox="0 0 120 120"
                                className={`size-[104px] text-red drop-shadow-[0_0_14px_var(--red)] transition-transform duration-700 ${gone ? 'fx-implode' : 'fx-sigil-fast'}`}
                                style={{ transform: gone ? undefined : `scale(${1 - progress * 0.45})` }}
                            >
                                <g className="fx-turn" fill="none" stroke="currentColor" strokeWidth="1.2">
                                    <circle
                                        cx="60"
                                        cy="60"
                                        r="56"
                                        strokeOpacity="0.5"
                                        strokeDasharray={`${352 * (1 - progress)} 352`}
                                    />
                                    {Array.from({ length: 12 }, (_, index) => (
                                        <path
                                            key={index}
                                            d="M60 4v8"
                                            transform={`rotate(${index * 30} 60 60)`}
                                            strokeWidth={index % 3 === 0 ? 2.4 : 1.2}
                                            className="transition-opacity duration-500"
                                            opacity={index / 12 < 1 - progress ? 1 : 0}
                                        />
                                    ))}
                                </g>
                                <g className="fx-turn-back" fill="none" stroke="currentColor" strokeWidth="1.8">
                                    <path d="M60 18l36.4 21v42L60 102l-36.4-21V39z" />
                                    <path d="M60 30l26 45H34z" strokeOpacity="0.6" />
                                </g>
                                <path
                                    d="M60 44v32M46.1 52l27.8 16M73.9 52l-27.8 16"
                                    stroke="var(--gold)"
                                    strokeWidth="2.4"
                                    strokeLinecap="round"
                                />
                            </svg>
                        </div>
                        <span className="font-mono text-[13px] text-red">
                            {dismissal.key} · {dismissal.project}
                        </span>
                        <h1 className="font-serif text-3xl leading-tight font-semibold">
                            {gone ? 'De werkkopie is opgeruimd' : 'De werkkopie wordt opgeruimd'}
                        </h1>
                        <p className="text-[14.5px] text-muted">{dismissal.title}</p>
                        <code
                            className={`mt-1 font-mono text-[12.5px] break-all transition-all duration-1000 ${gone ? 'text-muted line-through opacity-40 blur-[1px]' : 'text-ink'}`}
                        >
                            {dismissal.folder}
                        </code>
                    </div>

                    <ol className="flex flex-col border-t border-line">
                        {dismissal.steps.map((step, index) => {
                            const state = index < done ? 'done' : index === done ? 'busy' : 'wait';
                            return (
                                <li
                                    key={step}
                                    className="flex items-center gap-3 border-b border-line px-0.5 py-3 text-[14.5px]"
                                >
                                    <span
                                        aria-hidden="true"
                                        className={`grid size-[22px] shrink-0 place-items-center rounded-full text-xs font-semibold ${state === 'done' ? 'bg-red/15 text-red' : state === 'busy' ? 'fx-call bg-gold-soft text-gold' : ''}`}
                                    >
                                        {state === 'done' ? '✕' : state === 'busy' ? '◆' : ''}
                                    </span>
                                    <span
                                        className={`flex-1 transition-colors duration-500 ${state === 'wait' ? 'text-muted' : state === 'done' ? 'text-muted' : ''}`}
                                    >
                                        {step}
                                    </span>
                                    {state === 'busy' && <span className="text-[13px] text-gold">bezig…</span>}
                                </li>
                            );
                        })}
                    </ol>

                    <div className="flex items-center justify-between gap-3 rounded-[14px] bg-work px-[18px] py-4">
                        <span className="text-[13px] text-muted">
                            {gone ? 'Er staat niets meer van deze branch op je schijf.' : `${done} van ${total} gedaan`}
                        </span>
                        <Link
                            href="/"
                            className={`flex h-10 items-center rounded-[10px] px-4 text-sm font-semibold ${gone ? 'fx-btn bg-accent text-on-accent' : 'border border-line text-ink'}`}
                        >
                            {gone ? 'Terug naar het bord' : 'Verder op het bord'}
                        </Link>
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}
