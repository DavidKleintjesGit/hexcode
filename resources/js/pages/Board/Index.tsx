import { Link, router } from '@inertiajs/react';
import { useMemo, useState } from 'react';
import { createPortal } from 'react-dom';

import Icon from '@/components/Icon';
import Rune from '@/components/Rune';
import Select from '@/components/Select';
import { toneClasses } from '@/components/tone';
import ConfirmDialog, { type Confirmation } from '@/components/ConfirmDialog';
import AppLayout from '@/layouts/AppLayout';
import { toast } from '@/toast';
import type { Card, Column, Next } from '@/types/concept';

const nextClasses: Record<string, string> = {
    red: 'border-red/45 bg-red/10 text-red',
    gold: 'border-gold/45 bg-gold-soft text-gold',
    blue: 'border-blue/40 bg-blue/10 text-blue',
    green: 'border-green/40 bg-green-soft text-green',
    magic: 'fx-call border-accent/50 bg-soft text-accent-ink',
};

export default function Index({ columns }: { columns: Column[] }) {
    const [search, setSearch] = useState('');
    const [project, setProject] = useState('');
    const [openKey, setOpenKey] = useState<string | null>(null);
    const [onlyMine, setOnlyMine] = useState(false);
    const [confirmation, setConfirmation] = useState<Confirmation | null>(null);

    const cleanUp = (card: Card) =>
        setConfirmation({
            title: `Werkkopie van ${card.key} opruimen?`,
            body: 'Alles hieronder verdwijnt van je schijf. Wat gepusht is, blijft op origin staan.',
            items: [
                card.copy?.folder ?? '',
                `Site ${card.copy?.site ?? ''} en zijn database`,
                `Lokale branch ${card.branch}`,
            ],
            confirmLabel: 'Opruimen',
            onConfirm: () => router.visit(`/opruimen/${card.key}`),
        });

    const act = (card: Card) => {
        if (card.next?.href?.startsWith('/opruimen/')) {
            cleanUp(card);
        } else if (card.next?.label.startsWith('Force push')) {
            setConfirmation({
                title: 'Force push naar origin?',
                body: 'De branch op origin wordt overschreven met je lokale versie van na de rebase.',
                items: [`origin/${card.branch}`],
                confirmLabel: 'Overschrijven',
                onConfirm: () => toast('Force push: nog niet gekoppeld in dit concept'),
            });
        } else if (card.next?.href) {
            router.visit(card.next.href);
        } else {
            toast(`${card.next?.label}: nog niet gekoppeld in dit concept`);
        }
    };

    const projects = useMemo(
        () => [...new Set(columns.flatMap((column) => column.cards.map((card) => card.project)))].sort(),
        [columns],
    );
    const needle = search.trim().toLowerCase();
    const shown = columns.map((column) => ({
        ...column,
        cards: column.cards.filter(
            (card) =>
                (project === '' || card.project === project) &&
                (needle === '' ||
                    [card.key, card.title, card.branch, card.project].some((text) =>
                        text.toLowerCase().includes(needle),
                    )),
        ),
    }));
    const mineCount = columns.flatMap((column) => column.cards).filter((card) => card.next?.mine).length;
    const openCard = columns.flatMap((column) => column.cards).find((card) => card.key === openKey) ?? null;

    return (
        <AppLayout title="Bord" width="wide">
            <div className="flex flex-col gap-5">
                <div className="flex flex-wrap items-center gap-3">
                    <h1 className="w-full font-serif text-3xl font-semibold sm:w-auto sm:flex-1">Bord</h1>
                    <label className="flex h-10 w-full items-center gap-2 rounded-[10px] border border-line bg-panel px-3 text-muted sm:w-64">
                        <Icon name="search" size={15} />
                        <span className="sr-only">Zoeken</span>
                        <input
                            type="search"
                            value={search}
                            onChange={(event) => setSearch(event.target.value)}
                            placeholder="Zoek ticket of branch"
                            className="min-w-0 flex-1 bg-transparent text-sm text-ink outline-none placeholder:text-muted"
                        />
                    </label>
                    <Select
                        label="Project"
                        value={project}
                        onChange={setProject}
                        options={[
                            {
                                value: '',
                                label: 'Alle projecten',
                                hint: String(columns.flatMap((column) => column.cards).length),
                            },
                            ...projects.map((name) => ({
                                value: name,
                                label: name,
                                hint: String(
                                    columns.flatMap((column) => column.cards).filter((entry) => entry.project === name)
                                        .length,
                                ),
                            })),
                        ]}
                    />
                    <button
                        type="button"
                        aria-pressed={onlyMine}
                        onClick={() => setOnlyMine((current) => !current)}
                        className={`flex h-10 items-center gap-2 rounded-[10px] border px-3.5 text-sm font-medium ${onlyMine ? 'border-gold bg-gold-soft text-gold' : 'border-line bg-panel text-ink'}`}
                    >
                        <span className="grid h-5 min-w-5 place-items-center rounded-full bg-gold px-1 text-xs font-bold text-on-accent">
                            {mineCount}
                        </span>
                        Wacht op jou
                    </button>
                </div>

                <div className="-mx-4 snap-x snap-mandatory overflow-x-auto px-4 pb-2 md:mx-0 md:snap-none md:px-0">
                    <div className="grid auto-cols-[minmax(272px,86%)] grid-flow-col gap-4 md:min-w-[1000px] md:grid-flow-row md:grid-cols-4">
                        {shown.map((column) => (
                            <section
                                key={column.name}
                                aria-label={column.name}
                                className="flex snap-start flex-col gap-2.5 self-start rounded-2xl bg-column p-3 md:self-stretch"
                            >
                                <div className="flex items-center gap-2 px-1.5 py-1">
                                    <Rune tone={column.tone} />
                                    <h2 className="flex-1 text-sm font-semibold">{column.name}</h2>
                                    <span className="grid h-[22px] min-w-[22px] place-items-center rounded-full bg-panel px-1.5 text-xs text-muted">
                                        {column.cards.length}
                                    </span>
                                </div>
                                {column.cards.map((card) => (
                                    <BoardCard
                                        key={card.key}
                                        card={card}
                                        dimmed={onlyMine && !card.next?.mine}
                                        onOpen={() => setOpenKey(card.key)}
                                        onAct={() => act(card)}
                                    />
                                ))}
                                {column.cards.length === 0 && (
                                    <p className="px-2 py-3 text-[13px] text-muted">Niets hier.</p>
                                )}
                            </section>
                        ))}
                    </div>
                </div>
            </div>

            {openCard && (
                <CardDrawer
                    card={openCard}
                    onClose={() => setOpenKey(null)}
                    onAct={() => act(openCard)}
                    onCleanUp={() => cleanUp(openCard)}
                />
            )}
            {confirmation && <ConfirmDialog confirmation={confirmation} onClose={() => setConfirmation(null)} />}
        </AppLayout>
    );
}

function NextStep({ next, onAct }: { next: Next; onAct: () => void }) {
    if (!next.mine) {
        return (
            <span className="flex items-center gap-2 border-t border-line pt-2 text-[12.5px] text-muted">
                <span className="size-[7px] shrink-0 rounded-full border border-muted" />
                {next.label}
            </span>
        );
    }
    return (
        <button
            type="button"
            onClick={(event) => {
                event.stopPropagation();
                onAct();
            }}
            className={`flex items-center gap-2 rounded-lg border px-2.5 py-1.5 text-left text-[12.5px] font-semibold hover:brightness-125 ${nextClasses[next.tone] ?? nextClasses.gold}`}
        >
            <span className="min-w-0 flex-1">{next.label}</span>
            <span aria-hidden="true">→</span>
        </button>
    );
}

function BoardCard({
    card,
    dimmed,
    onOpen,
    onAct,
}: {
    card: Card;
    dimmed: boolean;
    onOpen: () => void;
    onAct: () => void;
}) {
    const settled = card.next === null && card.tone === 'green';
    const tone = toneClasses(card.tone);
    const charged = card.next?.mine ?? false;
    const magic = card.tone === 'magic';
    const cursed = card.tone === 'conflict';

    return (
        <div
            role="button"
            tabIndex={0}
            onClick={onOpen}
            onKeyDown={(event) => event.key === 'Enter' && onOpen()}
            style={{ '--tone': tone.colour } as React.CSSProperties}
            className={`fx-glow flex cursor-pointer flex-col gap-2 rounded-xl border bg-card px-3.5 py-3 text-left hover:border-accent-line ${magic ? 'fx-shimmer border-magic-line shadow-[var(--glow)]' : cursed ? 'fx-curse border-red' : 'border-line shadow-[var(--card-shadow)]'} ${dimmed ? 'opacity-30 saturate-50' : settled ? 'opacity-60' : ''}`}
        >
            {tone.lit && !settled && (
                <span aria-hidden="true" className={`fx-aura ${charged ? 'fx-aura-charged' : ''}`} />
            )}
            <span className="flex min-w-0 items-center gap-1.5 text-xs text-muted">
                <span className="font-mono font-medium text-accent-ink">{card.key}</span>
                <span>·</span>
                <span className="min-w-0 flex-1 truncate">{card.project}</span>
                {card.behind !== null && <span className="font-mono text-gold">↓{card.behind}</span>}
            </span>
            <span className="text-sm leading-snug font-semibold">{card.title}</span>
            <span className="flex min-w-0 items-center gap-2 text-[12.5px]">
                <Rune tone={card.tone} charged={charged} />
                <span className={`min-w-0 flex-1 truncate font-medium ${tone.text} ${tone.lit ? 'fx-tone-text' : ''}`}>
                    {card.status}
                </span>
                {card.copy && (
                    <span className="flex gap-1">
                        <a
                            href={`http://${card.copy.site}`}
                            target="_blank"
                            rel="noreferrer"
                            title="Open in browser"
                            aria-label={`Open ${card.copy.site} in de browser`}
                            onClick={(event) => event.stopPropagation()}
                            className="grid size-[26px] place-items-center rounded-md bg-soft text-accent-ink hover:bg-accent hover:text-on-accent"
                        >
                            <Icon name="globe" size={14} />
                        </a>
                        <button
                            type="button"
                            title="Open sessie in Claude Desktop"
                            aria-label="Open sessie in Claude Desktop"
                            onClick={(event) => {
                                event.stopPropagation();
                                toast(`Opent "${card.copy?.session}" in Claude Desktop`);
                            }}
                            className="grid size-[26px] place-items-center rounded-md bg-soft text-accent-ink hover:bg-accent hover:text-on-accent"
                        >
                            <Icon name="session" size={14} />
                        </button>
                    </span>
                )}
            </span>
            {card.next && <NextStep next={card.next} onAct={onAct} />}
        </div>
    );
}

function CardDrawer({
    card,
    onClose,
    onAct,
    onCleanUp,
}: {
    card: Card;
    onClose: () => void;
    onAct: () => void;
    onCleanUp: () => void;
}) {
    const copyInstruction = async () => {
        if (!card.copy) {
            return;
        }
        await navigator.clipboard.writeText(`Werk in de map ${card.copy.folder} op branch ${card.branch}.`);
        toast('Opdracht voor Claude gekopieerd');
    };

    const tone = toneClasses(card.tone);

    return createPortal(
        <div className="fixed inset-0 z-40 flex justify-end">
            <button type="button" aria-label="Kaart sluiten" onClick={onClose} className="fx-fade flex-1 bg-scrim" />
            <aside
                aria-label={`Kaart ${card.key}`}
                style={{ '--tone': tone.colour } as React.CSSProperties}
                className={`fx-slide fx-edge flex w-full max-w-[760px] overflow-hidden border-l bg-bg ${tone.lit ? 'fx-drawer-lit' : 'border-line'} ${card.tone === 'conflict' ? 'fx-drawer-cursed' : ''}`}
            >
                <div className="flex min-w-0 flex-1 flex-col overflow-y-auto [scrollbar-gutter:stable]">
                    <header className="fx-drawer-head relative flex flex-col gap-3 overflow-hidden border-b border-line px-4 pt-6 pb-5 sm:px-7">
                        <div className="flex items-center gap-2 text-[13px] text-muted">
                            <span className="font-mono font-medium text-accent-ink">{card.key}</span>
                            <span>·</span>
                            <span>{card.project}</span>
                            <span className="flex-1" />
                            <button
                                type="button"
                                onClick={onClose}
                                aria-label="Sluiten"
                                className="fx-close grid size-9 place-items-center text-muted hover:text-ink"
                            >
                                <svg viewBox="0 0 36 36" width={36} height={36} aria-hidden="true">
                                    <path
                                        className="fx-close-hex"
                                        d="M18 3l13 7.5v15L18 33 5 25.5v-15z"
                                        fill="none"
                                        stroke="currentColor"
                                        strokeWidth="1.3"
                                        strokeLinejoin="round"
                                    />
                                    <path
                                        d="M13.5 13.5l9 9M22.5 13.5l-9 9"
                                        stroke="currentColor"
                                        strokeWidth="1.8"
                                        strokeLinecap="round"
                                    />
                                </svg>
                            </button>
                        </div>
                        <div className="flex items-center gap-4">
                            <ToneSigil tone={card.tone} charged={card.next?.mine ?? false} />
                            <div className="flex min-w-0 flex-col gap-1.5">
                                <h2 className="font-serif text-[22px] leading-tight font-semibold sm:text-[26px]">
                                    {card.title}
                                </h2>
                                <span
                                    className={`text-[13.5px] font-semibold ${tone.text} ${tone.lit ? 'fx-tone-text' : ''}`}
                                >
                                    {card.status}
                                </span>
                            </div>
                        </div>
                    </header>

                    <div className="flex flex-1 flex-col gap-4 bg-work px-4 pt-5 pb-7 sm:px-7">
                        {card.next && (
                            <div className="flex flex-col gap-1.5">
                                <span className="text-xs font-semibold tracking-wider text-muted uppercase">
                                    Volgende stap
                                </span>
                                <NextStep next={card.next} onAct={onAct} />
                            </div>
                        )}
                        {card.copy ? (
                            <>
                                <section className="fx-shimmer fx-shimmer-panel relative flex flex-col gap-3.5 rounded-2xl border border-magic-line bg-panel px-5 py-[18px] shadow-[var(--glow)]">
                                    <div className="flex items-center gap-2.5">
                                        <Icon name="hex" size={18} className="text-accent" />
                                        <h3 className="flex-1 text-[15px] font-semibold">Werkkopie</h3>
                                        <span className="text-[13px] font-medium text-green">
                                            Verschenen · {card.copy.ready}
                                        </span>
                                    </div>
                                    <dl className="grid grid-cols-[96px_minmax(0,1fr)] gap-x-3 gap-y-1.5 text-[13.5px]">
                                        <dt className="text-muted">Map</dt>
                                        <dd className="font-mono text-[12.5px] break-all">{card.copy.folder}</dd>
                                        <dt className="text-muted">Site</dt>
                                        <dd className="font-mono text-[12.5px]">{card.copy.site}</dd>
                                    </dl>
                                    <div className="flex flex-wrap gap-2">
                                        <a
                                            href={`http://${card.copy.site}`}
                                            target="_blank"
                                            rel="noreferrer"
                                            className="fx-btn flex h-10 items-center gap-2 rounded-[10px] bg-accent px-4 text-sm font-semibold text-on-accent"
                                        >
                                            <Icon name="globe" size={15} />
                                            Open in browser
                                        </a>
                                        <button
                                            type="button"
                                            onClick={() => toast('Opent de map in Verkenner')}
                                            className="flex h-10 items-center gap-2 rounded-[10px] border border-line px-3.5 text-sm font-medium"
                                        >
                                            <Icon name="folder" size={15} />
                                            Open map
                                        </button>
                                        <button
                                            type="button"
                                            onClick={copyInstruction}
                                            className="flex h-10 items-center gap-2 rounded-[10px] border border-line px-3.5 text-sm font-medium"
                                        >
                                            <Icon name="copy" size={15} />
                                            Kopieer opdracht voor Claude
                                        </button>
                                    </div>
                                </section>

                                <section className="flex flex-wrap items-center gap-3.5 rounded-2xl border border-line bg-panel px-5 py-[18px]">
                                    <div className="flex min-w-0 flex-[1_1_300px] flex-col gap-1">
                                        <h3 className="text-[15px] font-semibold">Sessie</h3>
                                        <span className="text-[13.5px] text-muted">
                                            {card.copy.session} · {card.copy.sessionAge} actief
                                        </span>
                                    </div>
                                    <button
                                        type="button"
                                        onClick={() => toast(`Opent "${card.copy?.session}" in Claude Desktop`)}
                                        className="flex h-10 items-center gap-2 rounded-[10px] border border-accent-line bg-soft px-4 text-sm font-semibold text-accent-ink"
                                    >
                                        <Icon name="session" size={15} />
                                        Open in Claude Desktop
                                    </button>
                                </section>
                            </>
                        ) : (
                            <section className="flex flex-wrap items-center gap-3.5 rounded-2xl border border-line bg-panel px-5 py-[18px]">
                                <div className="flex min-w-0 flex-[1_1_300px] flex-col gap-1">
                                    <h3 className="text-[15px] font-semibold">Nog geen werkkopie</h3>
                                    <span className="text-[13.5px] text-muted">
                                        Roep er een op; daarna open je hem in de browser of in Claude.
                                    </span>
                                </div>
                                <Link
                                    href={`/oproepen/${card.key}`}
                                    className="fx-btn flex h-10 items-center gap-2 rounded-[10px] bg-accent px-4 text-sm font-semibold text-on-accent"
                                >
                                    <Icon name="hex" size={15} />
                                    Werkkopie oproepen
                                </Link>
                            </section>
                        )}

                        <section className="flex flex-col gap-3 rounded-2xl border border-line bg-panel px-5 py-[18px]">
                            <div className="flex items-center gap-2.5">
                                <h3 className="flex-1 text-[15px] font-semibold">Branch</h3>
                                <span className="font-mono text-[12.5px] text-muted">
                                    {card.target} → {card.branch}
                                </span>
                            </div>
                            <div className="flex flex-col border-t border-line">
                                {card.checks.map((check) => (
                                    <div
                                        key={check.label}
                                        className="flex items-center gap-2.5 border-b border-line py-2.5 text-[13.5px] last:border-b-0"
                                    >
                                        <Rune tone={check.tone} />
                                        <span className="flex-1">{check.label}</span>
                                        {check.action !== '' && (
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    toast(`${check.action}: nog niet gekoppeld in dit concept`)
                                                }
                                                className="h-[34px] rounded-[9px] border border-line px-3 text-[13px] font-medium"
                                            >
                                                {check.action}
                                            </button>
                                        )}
                                    </div>
                                ))}
                            </div>
                        </section>

                        <div className="grid gap-4 sm:grid-cols-2">
                            <section className="flex flex-col gap-2 rounded-2xl border border-line bg-panel px-5 py-[18px]">
                                <h3 className="text-[15px] font-semibold">Ticket</h3>
                                <p className="text-[13.5px] leading-relaxed text-muted">{card.description}</p>
                                <a href="#" className="text-[13.5px] font-medium text-accent-ink">
                                    Open in Jira
                                </a>
                            </section>
                            <section className="flex flex-col gap-2 rounded-2xl border border-line bg-panel px-5 py-[18px]">
                                <h3 className="text-[15px] font-semibold">Regels &amp; skills</h3>
                                <p className="text-[13.5px] leading-relaxed text-muted">
                                    {card.copy && card.copy.rulesBehind > 0
                                        ? `${card.copy.rulesBehind} bestanden lopen achter`
                                        : 'Alles is bij'}
                                </p>
                                <Link href="/spreukenboek" className="text-[13.5px] font-medium text-accent-ink">
                                    Open het spreukenboek
                                </Link>
                            </section>
                        </div>

                        {card.copy && (
                            <div className="mt-auto flex justify-end">
                                <button
                                    type="button"
                                    onClick={onCleanUp}
                                    className="flex h-9 items-center gap-1.5 rounded-[9px] px-3 text-[13px] font-medium text-red hover:bg-red/10"
                                >
                                    <Icon name="flame" size={15} />
                                    Werkkopie opruimen
                                </button>
                            </div>
                        )}
                    </div>
                </div>
            </aside>
        </div>,
        document.body,
    );
}

/** The card's state as a turning sigil in its tone; it turns faster while the next step is the user's. */
function ToneSigil({ tone, charged }: { tone: Card['tone']; charged: boolean }) {
    const { colour, lit } = toneClasses(tone);
    return (
        <svg
            viewBox="0 0 48 48"
            aria-hidden="true"
            className={`size-14 shrink-0 ${lit ? 'fx-sigil-glow' : ''} ${charged ? 'fx-sigil-fast' : ''}`}
            style={{ color: colour }}
        >
            <g className="fx-turn" fill="none" stroke="currentColor" strokeWidth="1.2">
                <circle cx="24" cy="24" r="22" strokeOpacity="0.45" strokeDasharray="2 4" />
                {Array.from({ length: 6 }, (_, index) => (
                    <path key={index} d="M24 1.5v4" transform={`rotate(${index * 60} 24 24)`} strokeWidth="2" />
                ))}
            </g>
            <g className="fx-turn-back" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinejoin="round">
                <path d="M24 9l13 7.5v15L24 39l-13-7.5v-15z" fill="currentColor" fillOpacity="0.12" />
            </g>
            <path
                d="M24 17v14M17.9 20.5l12.2 7M30.1 20.5l-12.2 7"
                stroke="var(--gold)"
                strokeWidth="2"
                strokeLinecap="round"
            />
        </svg>
    );
}
