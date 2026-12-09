import { Link, router } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import Icon from '@/components/Icon';
import MagicLines from '@/components/MagicLines';
import RuneOption from '@/components/RuneOption';
import Sigil from '@/components/Sigil';
import AppLayout from '@/layouts/AppLayout';
import { continueSession } from '@/desktop';
import { toast } from '@/toast';
import type { Summon, SummonKind } from '@/types/concept';

export default function Create({ summon }: { summon: Summon }) {
    const [kind, setKind] = useState<SummonKind>('copy');
    const [chosen, setChosen] = useState<string[]>(summon.options.map((option) => option.option));
    const [weaving, setWeaving] = useState(false);
    const [casting, setCasting] = useState(false);
    const [sent, setSent] = useState(false);

    const lines = useMemo(() => {
        const context = [
            { key: 'gap-context', text: '' },
            ...summon.context.map((text, index) => ({ key: `context-${index}`, text })),
        ];
        if (kind === 'branch') {
            return [
                ...summon.branchPrompt.split('\n').map((text, index) => ({ key: `branch-${index}`, text })),
                ...context,
            ];
        }
        const doing = summon.options.filter((option) => chosen.includes(option.option));
        const skipping = summon.options.filter((option) => !chosen.includes(option.option));
        return [
            { key: 'heading', text: summon.copyHeading },
            { key: 'gap-do', text: '' },
            { key: 'do', text: 'Doe:' },
            ...doing.map((option) => ({ key: `do-${option.option}`, text: `- ${option.instruction}` })),
            ...(skipping.length
                ? [
                      { key: 'gap-skip', text: '' },
                      { key: 'skip', text: 'Sla over:' },
                      ...skipping.map((option) => ({ key: `skip-${option.option}`, text: `- ${option.instruction}` })),
                  ]
                : []),
            ...context,
        ];
    }, [kind, chosen, summon]);

    const cast = () => {
        setCasting(true);
        if (summon.sessionId && summon.session) {
            void continueSession(summon.sessionId, summon.session, lines.map((line) => line.text).join('\n')).then(
                () => {
                    setSent(true);
                    window.setTimeout(() => setCasting(false), 1200);
                },
            );
            return;
        }
        router.post(
            '/oproepen',
            { card: summon.key, kind, options: kind === 'copy' ? chosen : [] },
            {
                preserveScroll: true,
                preserveState: true,
                onSuccess: () => {
                    setSent(true);
                    toast(`De opdracht voor ${summon.key} staat klaar in Claude: druk daar op Enter om te starten`);
                },
                onError: () => toast('Claude kon niet gestart worden'),
                onFinish: () => window.setTimeout(() => setCasting(false), 1200),
            },
        );
    };

    return (
        <AppLayout title={`${summon.key} oproepen`}>
            <div className="relative flex min-h-[calc(100vh-160px)] items-center justify-center py-6 md:min-h-[calc(100vh-56px)]">
                <div
                    aria-hidden="true"
                    className="pointer-events-none absolute top-[40%] left-1/2 size-[900px] -translate-x-1/2 -translate-y-1/2 rounded-full"
                    style={{ background: 'radial-gradient(circle, var(--soft), transparent 62%)' }}
                />
                <section
                    aria-label={`Oproepen voor ${summon.key}`}
                    className="relative flex w-full max-w-[660px] flex-col gap-5 rounded-[20px] border border-magic-line bg-panel px-5 py-7 shadow-[var(--glow)] sm:px-9 sm:py-8"
                >
                    <div className="flex flex-col items-center gap-1.5 text-center">
                        <Sigil colour="var(--accent)" casting={casting} />
                        <span className="font-mono text-[13px] text-accent-ink">
                            {summon.key} · {summon.project}
                        </span>
                        <h1 className="font-serif text-3xl leading-tight font-semibold">Wat roep je op?</h1>
                        <p className="text-[14.5px] text-muted">{summon.title}</p>
                    </div>

                    <div className="flex flex-col gap-2">
                        <h2 className="text-xs font-semibold tracking-wide text-muted uppercase">
                            1 · Werkkopie of branch
                        </h2>
                        <div className="grid gap-2.5 sm:grid-cols-2">
                            {(
                                [
                                    [
                                        'copy',
                                        'Werkkopie',
                                        'hex',
                                        'Een eigen map en een eigen site, naast je project. Je project blijft zoals het is.',
                                    ],
                                    [
                                        'branch',
                                        'Alleen de branch',
                                        'board',
                                        'Uitchecken in je projectmap. Geen extra map en geen extra site.',
                                    ],
                                ] as const
                            ).map(([value, label, icon, description]) => (
                                <button
                                    key={value}
                                    type="button"
                                    aria-pressed={kind === value}
                                    onClick={() => setKind(value)}
                                    className="flex min-h-11 flex-col gap-1 rounded-[14px] border border-line bg-work p-3.5 text-left transition-shadow aria-pressed:border-accent aria-pressed:shadow-[0_0_0_1px_var(--accent),0_0_18px_color-mix(in_srgb,var(--accent)_25%,transparent)]"
                                >
                                    <span className="flex items-center gap-2 text-[15px] font-semibold">
                                        <Icon name={icon} size={15} />
                                        {label}
                                    </span>
                                    <span className="text-[12.5px] text-muted">{description}</span>
                                </button>
                            ))}
                        </div>
                    </div>

                    <p className="rounded-[10px] bg-work px-3 py-2.5 text-[13px] text-muted">
                        {summon.fromPullRequest
                            ? 'Deze ticket heeft een pull request. Claude gebruikt de branch daarvan: '
                            : 'Branch: '}
                        <code className="font-mono text-[12.5px] text-ink">{summon.branch}</code>
                        {summon.branchExists && ' · staat al lokaal'}
                        {kind === 'branch' && (
                            <span className="mt-1 block">
                                Claude kijkt eerst of je projectmap gewijzigde bestanden heeft, en vraagt wat daarmee
                                moet.
                            </span>
                        )}
                    </p>

                    {kind === 'copy' && (
                        <div className="flex flex-col">
                            <h2 className="mb-1 text-xs font-semibold tracking-wide text-muted uppercase">
                                2 · Wat moet de werkkopie krijgen
                            </h2>
                            {summon.options.map((option, index) => (
                                <div key={option.option}>
                                    {summon.options[index - 1]?.group !== option.group && (
                                        <h3 className="mt-3 mb-1 text-[12.5px] font-semibold text-accent-ink">
                                            {option.group}
                                        </h3>
                                    )}
                                    <RuneOption
                                        checked={chosen.includes(option.option)}
                                        onChange={(checked) =>
                                            setChosen((current) =>
                                                checked
                                                    ? [...current, option.option]
                                                    : current.filter((value) => value !== option.option),
                                            )
                                        }
                                    >
                                        <span className="font-mono text-[13px]">{option.label}</span>
                                        {option.option === 'herd_link' && (
                                            <span className="text-[12.5px] text-muted">{summon.site}.test</span>
                                        )}
                                    </RuneOption>
                                </div>
                            ))}
                        </div>
                    )}

                    <div className="flex flex-col gap-2 rounded-[14px] bg-work px-4 py-3.5">
                        <span className="flex items-center justify-between text-[12.5px] text-muted">
                            Opdracht voor Claude
                            {weaving && <span className="text-gold">✦ wordt opgebouwd…</span>}
                        </span>
                        <MagicLines lines={lines.map(({ key, text }) => ({ key, text }))} onWeave={setWeaving} />
                    </div>

                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <Link href="/" className="text-[13.5px] text-muted hover:text-ink">
                            ← Terug naar het bord
                        </Link>
                        <button
                            type="button"
                            onClick={cast}
                            disabled={casting}
                            className="fx-btn flex h-11 items-center gap-2 rounded-[11px] bg-accent px-[18px] text-[15px] font-semibold text-on-accent disabled:opacity-60"
                        >
                            <Icon name="hex" size={16} />
                            Oproepen in Claude
                        </button>
                    </div>
                    {sent && (
                        <p className="text-[13px] text-green">
                            {summon.session
                                ? `✓ De opdracht staat op je klembord: plak hem in "${summon.session}" en druk op Enter.`
                                : '✓ De opdracht staat in een nieuwe Claude-sessie. Druk daar op Enter.'}
                        </p>
                    )}
                </section>
            </div>
        </AppLayout>
    );
}
