import { Link, router } from '@inertiajs/react';
import { useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';

import Icon from '@/components/Icon';
import LooseDatabases from '@/components/LooseDatabases';
import { ProjectForm, TaskForm } from '@/components/PersonalWorkForms';
import WorkDialog from '@/components/WorkDialog';
import Rune from '@/components/Rune';
import Select from '@/components/Select';
import Sorter from '@/components/Sorter';
import { toneClasses } from '@/components/tone';
import {
    continueSession,
    copyPrompt,
    openCardFolder,
    openSession,
    startClaude,
    openInGitKraken,
    openInPhpStorm,
} from '@/desktop';
import { archiveCard, restoreCard } from '@/archive';
import Wand from '@/components/Wand';
import { legacyPreference, saveBoardPreference } from '@/preference';
import AppLayout from '@/layouts/AppLayout';
import { toast } from '@/toast';
import { formatTokens } from '@/types/concept';
import type {
    BoardPreference,
    Card,
    ClaudeLaunch,
    Column,
    LooseCopy,
    LooseDatabase,
    Next,
    PersonalTask,
    Session,
    SessionUsage,
    Signal as SignalType,
} from '@/types/concept';

const orders: Record<string, (first: Card, second: Card) => number> = {
    kleur: (first, second) => first.urgency - second.urgency,
    prioriteit: (first, second) => (second.priority?.level ?? 3) - (first.priority?.level ?? 3),
    project: (first, second) => first.project.localeCompare(second.project),
    ticket: (first, second) => first.key.localeCompare(second.key, undefined, { numeric: true }),
};

const nextClasses: Record<string, string> = {
    red: 'border-red/45 bg-red/10 text-red',
    gold: 'border-gold/45 bg-gold-soft text-gold',
    blue: 'border-blue/40 bg-blue/10 text-blue',
    green: 'border-green/40 bg-green-soft text-green',
    magic: 'fx-call border-accent/50 bg-soft text-accent-ink',
};

export default function Index({
    building,
    columns,
    looseCopies,
    looseDatabases,
    preference,
    personalTasks,
    workProjects,
    sessions,
    sessionTasks,
    usage = {},
}: {
    building: boolean;
    columns: Column[];
    looseCopies: LooseCopy[];
    looseDatabases: LooseDatabase[];
    preference: BoardPreference | null;
    personalTasks: PersonalTask[];
    workProjects: string[];
    sessions: Session[];
    sessionTasks: Record<string, string>;
    /** Deferred: absent until the client fetched it after the first render. */
    usage?: Record<string, SessionUsage>;
}) {
    const [search, setSearch] = useState('');
    const [workForm, setWorkForm] = useState<'project' | 'task' | null>(null);
    const [tokenCard, setTokenCard] = useState<string | null>(null);
    const usageFor = (code: string, primary?: string | null) =>
        sessions
            .filter((session) => (sessionTasks[session.id] ?? (session.id === primary ? code : '')) === code)
            .filter((session) => usage[session.id]?.total > 0);
    const tokenTotal = (code: string, primary?: string | null) =>
        usageFor(code, primary).reduce((count, session) => count + usage[session.id].total, 0);
    const [kept, setKept] = useState<BoardPreference>(() => preference ?? legacyPreference());
    const keep = (change: Partial<BoardPreference>) => {
        const next = { ...kept, ...change };
        setKept(next);
        saveBoardPreference(next);
    };
    const project = kept.project;
    const setProject = (chosen: string) => keep({ project: chosen });
    const order = kept.sort.filter((key) => key in orders);
    const chooseOrder = (chosen: string[]) => keep({ sort: chosen });
    const chosenColumn = kept.column;
    const chooseColumn = (name: string) => keep({ column: name });
    const narrowColumn = columns.some((column) => column.name === chosenColumn) ? chosenColumn : columns[0]?.name;
    const [openKey, setOpenKey] = useState<string | null>(() =>
        typeof window === 'undefined' ? null : new URLSearchParams(window.location.search).get('kaart'),
    );

    useEffect(() => {
        if (!building) {
            return;
        }
        const reload = window.setTimeout(() => router.reload(), 3000);
        return () => window.clearTimeout(reload);
    }, [building, columns]);

    useEffect(() => {
        const openChosen = (event: Event) => setOpenKey((event as CustomEvent<string>).detail);
        window.addEventListener('hexcode:open-card', openChosen);
        return () => window.removeEventListener('hexcode:open-card', openChosen);
    }, []);
    const onlyMine = kept.onlyMine;
    const setOnlyMine = (update: boolean | ((current: boolean) => boolean)) =>
        keep({ onlyMine: typeof update === 'function' ? update(kept.onlyMine) : update });
    const showArchived = kept.showArchived;
    const setShowArchived = (update: boolean | ((current: boolean) => boolean)) =>
        keep({ showArchived: typeof update === 'function' ? update(kept.showArchived) : update });
    const [looseOpen, setLooseOpen] = useState(false);
    const [wandActive, setWandActive] = useState(false);
    const [chosenKeys, setChosenKeys] = useState<string[]>([]);

    const closeCard = () => {
        const closedKey = openKey;
        setOpenKey(null);
        if (window.location.search.includes('kaart=')) {
            window.history.replaceState(window.history.state, '', window.location.pathname);
        }
        requestAnimationFrame(() =>
            document.querySelector<HTMLElement>(`[data-card-key="${CSS.escape(closedKey ?? '')}"]`)?.focus(),
        );
    };

    const projects = useMemo(
        () =>
            [...new Set([...workProjects, ...columns.flatMap((column) => column.cards.map((card) => card.project))])]
                .filter(Boolean)
                .sort(),
        [columns, workProjects],
    );
    const needle = search.trim().toLowerCase();
    const shownTasks = personalTasks.filter(
        (task) =>
            (!project || task.project === project) &&
            [task.code, task.title, task.branch ?? ''].some((value) => value.toLowerCase().includes(needle)),
    );
    const shown = columns.map((column) => ({
        ...column,
        cards: column.cards
            .filter(
                (card) =>
                    (showArchived || card.archive === null) &&
                    (project === '' || card.project === project) &&
                    (needle === '' ||
                        [card.key, card.title, card.branch, card.project].some((text) =>
                            text.toLowerCase().includes(needle),
                        )),
            )
            .sort((first, second) => {
                for (const key of order) {
                    const difference = orders[key]?.(first, second) ?? 0;
                    if (difference !== 0) {
                        return difference;
                    }
                }
                return 0;
            }),
    }));
    const mineCount = columns
        .flatMap((column) => column.cards)
        .filter((card) => card.next?.mine && card.archive === null).length;
    const archivedCards = columns.flatMap((column) => column.cards).filter((card) => card.archive !== null);
    const changedArchived = archivedCards.filter((card) => card.archive?.changed).length;
    const openCard = columns.flatMap((column) => column.cards).find((card) => card.key === openKey) ?? null;
    const filtered = needle !== '' || project !== '';

    useEffect(() => {
        const steer = (event: KeyboardEvent) => {
            if (event.ctrlKey || event.metaKey || event.altKey) {
                return;
            }
            if (openKey !== null) {
                if (event.key === 'Escape') {
                    closeCard();
                }
                return;
            }
            if ((event.target as HTMLElement).closest('input, textarea, select, [role="dialog"], [role="listbox"]')) {
                return;
            }
            if (event.key.toLowerCase() === 'w') {
                setOnlyMine((current) => !current);
                return;
            }
            if (!['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(event.key)) {
                return;
            }
            event.preventDefault();
            const grid = shown.map((column) => column.cards.map((card) => card.key));
            const focusedKey = (document.activeElement as HTMLElement | null)?.dataset.cardKey ?? '';
            let columnIndex = grid.findIndex((keys) => keys.includes(focusedKey));
            let rowIndex = columnIndex === -1 ? 0 : grid[columnIndex].indexOf(focusedKey);
            if (columnIndex === -1) {
                columnIndex = grid.findIndex((keys) => keys.length > 0);
            } else if (event.key === 'ArrowDown') {
                rowIndex = Math.min(rowIndex + 1, grid[columnIndex].length - 1);
            } else if (event.key === 'ArrowUp') {
                rowIndex = Math.max(rowIndex - 1, 0);
            } else {
                const direction = event.key === 'ArrowRight' ? 1 : -1;
                let candidate = columnIndex + direction;
                while (candidate >= 0 && candidate < grid.length && grid[candidate].length === 0) {
                    candidate += direction;
                }
                if (candidate >= 0 && candidate < grid.length) {
                    columnIndex = candidate;
                    rowIndex = Math.min(rowIndex, grid[candidate].length - 1);
                }
            }
            const key = grid[columnIndex]?.[rowIndex];
            if (key === undefined) {
                return;
            }
            const element = document.querySelector<HTMLElement>(`[data-card-key="${CSS.escape(key)}"]`);
            element?.focus({ preventScroll: true });
            element?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
        };
        window.addEventListener('keydown', steer);
        return () => window.removeEventListener('keydown', steer);
    });

    return (
        <AppLayout title="Bord" width="wide">
            <div className="flex flex-col gap-5">
                <div className="flex flex-wrap items-center gap-3">
                    <h1 className="w-full font-serif text-3xl font-semibold sm:w-auto sm:flex-1">
                        Bord
                        {building && (
                            <span className="ml-3 align-middle font-sans text-sm font-normal text-muted">
                                wordt opgebouwd…
                            </span>
                        )}
                    </h1>
                    <button
                        type="button"
                        onClick={() => setWorkForm('project')}
                        className="rounded-lg border border-line bg-panel px-3 py-2 text-sm font-semibold"
                    >
                        + Project
                    </button>
                    <button
                        type="button"
                        onClick={() => setWorkForm('task')}
                        className="rounded-lg border border-accent-line bg-soft px-3 py-2 text-sm font-semibold text-accent-ink"
                    >
                        + Eigen taak
                    </button>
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
                        className="min-w-0 flex-1 basis-[calc(50%-6px)] sm:flex-none sm:basis-auto"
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
                    <Sorter
                        value={order}
                        onChange={chooseOrder}
                        keys={[
                            { value: 'kleur', label: 'Kleur', hint: 'rood → geel → blauw' },
                            { value: 'prioriteit', label: 'Prioriteit', hint: 'hoogste eerst' },
                            { value: 'project', label: 'Project', hint: 'A → Z' },
                            { value: 'ticket', label: 'Ticket', hint: 'op nummer' },
                        ]}
                    />
                    <button
                        type="button"
                        aria-pressed={onlyMine}
                        onClick={() => setOnlyMine((current) => !current)}
                        className={`flex h-10 flex-1 items-center justify-center gap-2 rounded-[10px] border px-3.5 text-sm font-medium sm:flex-none ${onlyMine ? 'border-gold bg-gold-soft text-gold' : 'border-line bg-panel text-ink'}`}
                    >
                        <span className="grid h-5 min-w-5 place-items-center rounded-full bg-gold px-1 text-xs font-bold text-on-accent">
                            {mineCount}
                        </span>
                        Wacht op jou
                    </button>
                    <button
                        type="button"
                        aria-pressed={wandActive}
                        title="Toverstaf: teken spreuken op het bord (Alt+W)"
                        onClick={() => setWandActive((current) => !current)}
                        className={`flex h-10 items-center justify-center gap-2 rounded-[10px] border px-3.5 text-sm font-medium ${wandActive ? 'border-gold bg-gold-soft text-gold shadow-[0_0_16px_-6px_var(--gold)]' : 'border-line bg-panel text-ink'}`}
                    >
                        <span aria-hidden="true">✦</span>
                        Toverstaf
                    </button>
                    {archivedCards.length > 0 && (
                        <button
                            type="button"
                            aria-pressed={showArchived}
                            onClick={() => setShowArchived((current) => !current)}
                            title={
                                changedArchived > 0
                                    ? `${changedArchived} gearchiveerd ${changedArchived === 1 ? 'ticket is' : 'tickets zijn'} gewijzigd`
                                    : `${archivedCards.length} gearchiveerd`
                            }
                            className={`relative flex h-10 flex-1 items-center justify-center gap-2 rounded-[10px] border px-3.5 text-sm font-medium sm:flex-none ${showArchived ? 'border-accent bg-soft text-accent-ink' : 'border-line bg-panel text-ink'}`}
                        >
                            <Icon name="book" size={15} />
                            Gearchiveerd
                            <span
                                className={`absolute -top-2 -right-2 grid h-5 min-w-5 place-items-center rounded-full px-1 font-mono text-[11px] font-bold ${changedArchived > 0 ? 'bg-red text-on-accent shadow-[0_0_8px_var(--red)]' : 'bg-column text-muted'}`}
                            >
                                {changedArchived > 0 ? changedArchived : archivedCards.length}
                            </span>
                        </button>
                    )}
                </div>

                <div
                    role="tablist"
                    aria-label="Kolom"
                    className="grid grid-cols-4 gap-1 rounded-xl bg-column p-1 md:hidden"
                >
                    {shown.map((column) => (
                        <button
                            key={column.name}
                            type="button"
                            role="tab"
                            aria-selected={column.name === narrowColumn}
                            onClick={() => chooseColumn(column.name)}
                            className={`flex min-w-0 flex-col items-center gap-0.5 rounded-lg px-1 py-1.5 text-[11.5px] font-medium ${column.name === narrowColumn ? 'bg-panel text-ink shadow-[var(--card-shadow)]' : 'text-muted'}`}
                        >
                            <span className="flex items-center gap-1.5">
                                <Rune tone={column.tone} />
                                <span className="font-mono text-[12px]">{column.cards.length}</span>
                            </span>
                            <span className="max-w-full truncate">{column.name}</span>
                        </button>
                    ))}
                </div>

                <div className="pb-2 md:overflow-x-auto">
                    <div className="grid grid-cols-1 gap-4 md:min-w-[1000px] md:grid-cols-4">
                        {shown.map((column) => (
                            <section
                                key={column.name}
                                aria-label={column.name}
                                className={`${column.name === narrowColumn ? 'flex' : 'hidden'} flex-col gap-2.5 self-start rounded-2xl bg-column p-3 md:flex md:self-stretch`}
                            >
                                <div className="flex items-center gap-2 px-1.5 py-1">
                                    <Rune tone={column.tone} />
                                    <h2 className="flex-1 text-sm font-semibold">{column.name}</h2>
                                    <span className="grid h-[22px] min-w-[22px] place-items-center rounded-full bg-panel px-1.5 text-xs text-muted">
                                        {column.cards.length}
                                    </span>
                                </div>
                                {onlyMine &&
                                    column.cards.length > 0 &&
                                    !column.cards.some((card) => card.next?.mine) && (
                                        <EmptyColumn label="Niets wacht op je" />
                                    )}
                                {column.cards.map((card) => (
                                    <BoardCard
                                        key={card.key}
                                        card={card}
                                        dimmed={onlyMine && !card.next?.mine}
                                        chosen={chosenKeys.includes(card.key)}
                                        tokenTotal={tokenTotal(card.key, card.sessionId)}
                                        onTokens={() => setTokenCard(card.key)}
                                        onOpen={() => setOpenKey(card.key)}
                                        onChoose={() =>
                                            setChosenKeys((current) =>
                                                current.includes(card.key)
                                                    ? current.filter((key) => key !== card.key)
                                                    : [...current, card.key],
                                            )
                                        }
                                    />
                                ))}
                                {column.cards.length === 0 && (
                                    <EmptyColumn label={filtered ? 'Niets gevonden' : column.empty} />
                                )}
                            </section>
                        ))}
                    </div>
                </div>

                {shownTasks.length > 0 && (
                    <section aria-label="Eigen taken" className="rounded-2xl bg-column p-3">
                        <h2 className="mb-2 font-semibold">Eigen taken</h2>
                        <div className="grid gap-2 sm:grid-cols-2 xl:grid-cols-3">
                            {shownTasks.map((task) => (
                                <article
                                    key={task.code}
                                    className="flex flex-col gap-1 rounded-xl border border-line bg-card p-3"
                                >
                                    <div className="flex items-center gap-2 text-xs text-muted">
                                        <span className="font-mono font-semibold text-purple-300">{task.code}</span>
                                        <span className="flex-1 truncate">{task.project}</span>
                                        {tokenTotal(task.code) > 0 && (
                                            <TokenButton
                                                count={tokenTotal(task.code)}
                                                onClick={() => setTokenCard(task.code)}
                                            />
                                        )}
                                    </div>
                                    <h3 className="text-sm font-semibold">{task.title}</h3>
                                    {task.description && (
                                        <p className="text-sm whitespace-pre-wrap text-muted">{task.description}</p>
                                    )}
                                    {task.branch && (
                                        <span className="font-mono text-xs break-all text-muted">{task.branch}</span>
                                    )}
                                    {sessions
                                        .filter((session) => sessionTasks[session.id] === task.code)
                                        .map((session) => (
                                            <button
                                                key={session.id}
                                                type="button"
                                                onClick={() => openSession(session.id, session.name)}
                                                className="text-left text-xs text-accent-ink hover:underline"
                                            >
                                                {session.name}
                                            </button>
                                        ))}
                                </article>
                            ))}
                        </div>
                    </section>
                )}

                {looseCopies.length > 0 && (
                    <section aria-label="Losse werkkopieën" className="flex flex-col gap-2.5 rounded-2xl bg-column p-3">
                        <button
                            type="button"
                            aria-expanded={looseOpen}
                            onClick={() => setLooseOpen((current) => !current)}
                            className="flex items-center gap-2 rounded-lg px-1.5 py-1 text-left hover:bg-soft/40"
                        >
                            <Icon name="hex" size={15} className="text-muted" />
                            <h2 className="text-sm font-semibold">Losse werkkopieën</h2>
                            <span className="grid h-[22px] min-w-[22px] place-items-center rounded-full bg-panel px-1.5 text-xs text-muted">
                                {looseCopies.length}
                            </span>
                            <span className="hidden flex-1 text-right text-[12.5px] text-muted sm:block">
                                Zonder ticket of pull request op jouw naam
                            </span>
                            <svg
                                viewBox="0 0 16 16"
                                aria-hidden="true"
                                className={`ml-auto size-4 shrink-0 text-muted transition-transform sm:ml-0 ${looseOpen ? 'rotate-180' : ''}`}
                            >
                                <path
                                    d="M4 6l4 4 4-4"
                                    fill="none"
                                    stroke="currentColor"
                                    strokeWidth="1.6"
                                    strokeLinecap="round"
                                    strokeLinejoin="round"
                                />
                            </svg>
                        </button>
                        {looseOpen && (
                            <div className="grid grid-cols-1 gap-2 md:grid-cols-2 xl:grid-cols-3">
                                {looseCopies.map((looseCopy) => (
                                    <div
                                        key={looseCopy.folder}
                                        data-loose-copy={looseCopy.cleanUpUrl}
                                        className="flex min-w-0 items-center gap-3 rounded-xl border border-line bg-card px-3.5 py-2.5"
                                    >
                                        <Rune tone={looseCopy.tone} />
                                        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                                            <span className="truncate text-[13px]">
                                                <span className="font-mono text-accent-ink">{looseCopy.name}</span>
                                                <span className="text-muted"> · {looseCopy.project}</span>
                                            </span>
                                            <span className="truncate text-[12px] text-muted">
                                                {looseCopy.branch} · {looseCopy.status}
                                            </span>
                                        </div>
                                        <Link
                                            href={looseCopy.cleanUpUrl}
                                            title="Opruimen"
                                            aria-label={`${looseCopy.name} opruimen`}
                                            className="grid size-8 shrink-0 place-items-center rounded-lg text-red hover:bg-red/10"
                                        >
                                            <Icon name="flame" size={15} />
                                        </Link>
                                    </div>
                                ))}
                            </div>
                        )}
                    </section>
                )}

                {looseDatabases.length > 0 && <LooseDatabases looseDatabases={looseDatabases} />}
            </div>

            {openCard && <CardDrawer card={openCard} onClose={closeCard} />}
            {workForm === 'project' && <ProjectForm onClose={() => setWorkForm(null)} usage={usage} />}
            {workForm === 'task' && (
                <TaskForm
                    onClose={() => setWorkForm(null)}
                    projects={workProjects}
                    sessions={sessions.filter((session) => !sessionTasks[session.id])}
                    usage={usage}
                />
            )}
            {tokenCard && (
                <WorkDialog title={`Tokens · ${tokenCard}`} onClose={() => setTokenCard(null)}>
                    <ul className="grid gap-3">
                        {usageFor(
                            tokenCard,
                            columns.flatMap((column) => column.cards).find((card) => card.key === tokenCard)?.sessionId,
                        ).map((session) => (
                            <li key={session.id} className="rounded-lg border border-line p-3">
                                <div className="flex justify-between gap-2 text-sm font-semibold">
                                    <span>{session.name}</span>
                                    <span className="shrink-0 text-gold">{formatTokens(usage[session.id].total)}</span>
                                </div>
                                <p className="mt-1 text-xs text-muted">Laatst actief {session.age}</p>
                                {Object.entries(usage[session.id].models).map(([model, tokens]) => (
                                    <p key={model} className="mt-1 text-xs text-muted">
                                        {model} · {formatTokens(tokens.inputTokens)} invoer ·{' '}
                                        {formatTokens(tokens.cacheReadInputTokens)} uit cache ·{' '}
                                        {formatTokens(tokens.cacheCreationInputTokens)} naar cache ·{' '}
                                        {formatTokens(tokens.outputTokens)} uitvoer
                                    </p>
                                ))}
                            </li>
                        ))}
                    </ul>
                    <Link href="/sessies" className="mt-4 inline-block text-sm text-accent-ink hover:underline">
                        Sessie koppelen
                    </Link>
                </WorkDialog>
            )}
            <Wand
                active={wandActive}
                onActiveChange={setWandActive}
                cards={shown.flatMap((column) => column.cards)}
                chosen={chosenKeys}
                onChosenChange={setChosenKeys}
                onToggleWaiting={() => setOnlyMine((current) => !current)}
            />
        </AppLayout>
    );
}

/** A ticket's description, folded to a few lines when it is long. */
function TicketText({ text }: { text: string }) {
    const [unfolded, setUnfolded] = useState(false);
    const long = text.length > 420;
    if (text === '') {
        return <p className="text-[13.5px] text-muted">Geen beschrijving</p>;
    }
    return (
        <div className="flex flex-col gap-1.5">
            <p
                className={`relative text-[13.5px] leading-relaxed whitespace-pre-line text-muted ${long && !unfolded ? 'max-h-[11.5em] overflow-hidden [mask-image:linear-gradient(to_bottom,black_60%,transparent)]' : ''}`}
            >
                {text}
            </p>
            {long && (
                <button
                    type="button"
                    onClick={() => setUnfolded((current) => !current)}
                    className="self-start text-[13px] font-medium text-accent-ink"
                >
                    {unfolded ? 'Minder tonen' : 'Alles tonen'}
                </button>
            )}
        </div>
    );
}

/** A quiet, half-faded sigil where a column has nothing to show. */
function EmptyColumn({ label }: { label: string }) {
    return (
        <div className="flex flex-col items-center gap-2.5 px-2 pt-8 pb-6 text-center">
            <svg viewBox="0 0 48 48" aria-hidden="true" className="fx-empty-sigil size-12 text-accent">
                <g className="fx-turn" fill="none" stroke="currentColor" strokeWidth="1">
                    <circle cx="24" cy="24" r="22" strokeDasharray="1.5 4.5" />
                </g>
                <g fill="none" stroke="currentColor" strokeWidth="1.4" strokeLinejoin="round" strokeLinecap="round">
                    <path d="M24 9l13 7.5v15L24 39l-13-7.5v-15z" />
                    <path d="M24 17v14M18 20.5l12 7M30 20.5l-12 7" strokeOpacity="0.7" />
                </g>
            </svg>
            <span className="text-[13px] text-muted">{label}</span>
        </div>
    );
}

/**
 * Hands a prompt to Claude: in the ticket's most recent session when it has one, with the prompt in its
 * message box, otherwise in a new session with the prompt filled in.
 */
function ClaudeLink({
    claude,
    card,
    title,
    className,
    children,
}: {
    claude: ClaudeLaunch;
    card: Card;
    title?: string;
    className: string;
    children: React.ReactNode;
}) {
    const sessionId = card.sessionId;
    const session = card.session;
    const task = claude.task;
    return (
        <button
            type="button"
            title={
                sessionId && session
                    ? `Ga verder in "${session}"; de opdracht staat dan klaar in het berichtvak`
                    : title
            }
            onClick={(event) => {
                event.stopPropagation();
                if (sessionId && session) {
                    void continueSession(sessionId, session, claude.prompt);
                } else if (task) {
                    startClaude(card.key, task);
                }
            }}
            className={className}
        >
            {children}
        </button>
    );
}

function NextStep({ next, card }: { next: Next; card: Card }) {
    if (next.mine && next.url) {
        return (
            <a
                href={next.url}
                target="_blank"
                rel="noreferrer"
                onClick={(event) => event.stopPropagation()}
                title={next.label}
                className={`inline-flex h-[30px] max-w-full items-center rounded-[9px] border text-left text-[12.5px] font-semibold whitespace-nowrap hover:brightness-125 ${nextClasses[next.tone] ?? nextClasses.gold}`}
            >
                <span className="min-w-0 truncate px-2.5">{next.label}</span>
                <span aria-hidden="true" className="grid h-full place-items-center border-l border-current/30 px-2">
                    ↗
                </span>
            </a>
        );
    }
    if (!next.mine || next.claude === null) {
        return (
            <span className="flex items-center gap-2 border-t border-line pt-2 text-[12.5px] text-muted">
                <span className="size-[7px] shrink-0 rounded-full border border-muted" />
                {next.label}
            </span>
        );
    }
    return (
        <ClaudeLink
            claude={next.claude}
            card={card}
            title={next.label}
            className={`inline-flex h-[30px] max-w-full items-center rounded-[9px] border text-left text-[12.5px] font-semibold whitespace-nowrap hover:brightness-125 ${nextClasses[next.tone] ?? nextClasses.gold}`}
        >
            <span className="min-w-0 truncate px-2.5">{next.label}</span>
            <span className="grid h-full shrink-0 place-items-center border-l border-current/30 px-2">
                <Icon name="session" size={13} />
            </span>
        </ClaudeLink>
    );
}

/** A problem on a card besides its status: gold when it is the user's to take on, grey when it only needs noticing. */
/** A ticket's Jira priority as a small arrow, warmer the higher it is. */
function Priority({ priority }: { priority: { level: number; label: string } }) {
    const marks: Record<number, { glyph: string; classes: string }> = {
        5: { glyph: '⇈', classes: 'bg-red/20 text-red' },
        4: { glyph: '↑', classes: 'bg-orange/15 text-orange' },
        3: { glyph: '=', classes: 'bg-gold-soft text-gold' },
        2: { glyph: '↓', classes: 'bg-slate/15 text-slate' },
        1: { glyph: '⇊', classes: 'border border-line text-muted' },
    };
    const mark = marks[priority.level] ?? marks[3];
    return (
        <span
            title={priority.label}
            aria-label={priority.label}
            className={`grid size-[17px] shrink-0 place-items-center rounded font-bold leading-none ${mark.classes}`}
        >
            {mark.glyph}
        </span>
    );
}

function Signal({ signal, card }: { signal: SignalType; card: Card }) {
    if ((signal.tone === 'invite' || signal.tone === 'invite-stale') && card.review) {
        return (
            <ClaudeLink
                claude={card.review}
                card={card}
                title={`${signal.label} · klik om een reviewronde te starten`}
                className={`fx-invite grid size-[26px] shrink-0 place-items-center rounded-[7px] text-accent-ink ${signal.tone === 'invite-stale' ? 'fx-invite-stale' : ''}`}
            >
                <Icon name={signal.icon} size={14} />
            </ClaudeLink>
        );
    }
    const classes = `flex h-[22px] shrink-0 items-center gap-1 rounded-md px-1.5 font-mono text-[11px] font-semibold ${signal.tone === 'gold' ? 'bg-gold-soft text-gold' : 'border border-dashed border-line text-muted'}`;
    const content = (
        <>
            <Icon name={signal.icon} size={12} />
            {signal.text}
        </>
    );
    return signal.url ? (
        <a
            href={signal.url}
            target="_blank"
            rel="noreferrer"
            title={signal.label}
            aria-label={signal.label}
            onClick={(event) => event.stopPropagation()}
            className={classes}
        >
            {content}
        </a>
    ) : (
        <span title={signal.label} aria-label={signal.label} className={classes}>
            {content}
        </span>
    );
}

function BoardCard({
    card,
    dimmed,
    chosen,
    onOpen,
    onChoose,
    tokenTotal,
    onTokens,
}: {
    card: Card;
    dimmed: boolean;
    chosen: boolean;
    onOpen: () => void;
    /** Adds the card to the choice, or takes it out: a click with Ctrl held. */
    onChoose: () => void;
    tokenTotal: number;
    onTokens: () => void;
}) {
    const settled = card.next === null && card.tone === 'green';
    const tone = toneClasses(card.tone);
    const charged = card.next?.mine ?? false;
    const cursed = card.tone === 'conflict';

    return (
        <div
            role="button"
            tabIndex={0}
            onClick={(event) => (event.ctrlKey || event.metaKey ? onChoose() : onOpen())}
            data-card-key={card.key}
            onKeyDown={(event) => event.target === event.currentTarget && event.key === 'Enter' && onOpen()}
            style={{ '--tone': tone.colour } as React.CSSProperties}
            className={`group/card fx-glow flex cursor-pointer flex-col gap-2 rounded-xl border bg-card px-3.5 py-3 text-left outline-none hover:border-accent-line focus:ring-2 focus:ring-accent focus:ring-offset-2 focus:ring-offset-column ${cursed ? 'fx-curse border-red' : 'border-line shadow-[var(--card-shadow)]'} ${dimmed ? 'opacity-30 saturate-50' : settled ? 'opacity-60' : ''} ${chosen ? 'wand-chosen' : ''}`}
        >
            {charged && !cursed && <span aria-hidden="true" className="fx-aura fx-aura-charged" />}
            <span className="flex min-w-0 items-center gap-1.5 text-xs text-muted">
                {card.priority && <Priority priority={card.priority} />}
                <span className="font-mono font-medium text-accent-ink">{card.key}</span>
                <span>·</span>
                <span className="min-w-0 flex-1 truncate">{card.project}</span>
                {tokenTotal > 0 && <TokenButton count={tokenTotal} onClick={onTokens} />}
                {card.archive && (
                    <span
                        title={card.archive.label}
                        className={`rounded-full px-1.5 text-[10.5px] font-semibold ${card.archive.changed ? 'bg-gold-soft text-gold' : 'bg-soft text-muted'}`}
                    >
                        {card.archive.changed ? 'Gewijzigd' : 'Archief'}
                    </span>
                )}
            </span>
            <span className="text-sm leading-snug font-semibold">{card.title}</span>
            <span className="flex min-w-0 items-center gap-2 text-[12.5px]">
                <Rune tone={card.tone} charged={charged} />
                <span className={`min-w-0 flex-1 truncate font-medium ${tone.text} ${tone.lit ? 'fx-tone-text' : ''}`}>
                    {card.status}
                </span>
                {card.session && card.sessionId && (
                    <span className="flex gap-1">
                        <button
                            type="button"
                            title="Open sessie in Claude Desktop"
                            aria-label="Open sessie in Claude Desktop"
                            onClick={(event) => {
                                event.stopPropagation();
                                openSession(card.sessionId ?? '', card.session ?? '');
                            }}
                            className="grid size-[26px] place-items-center rounded-md bg-soft text-accent-ink hover:bg-accent hover:text-on-accent"
                        >
                            <Icon name="session" size={14} />
                        </button>
                    </span>
                )}
                {card.summon && (
                    <Link
                        href={`/oproepen/${encodeURIComponent(card.key)}`}
                        title="Werkkopie of branch oproepen"
                        onClick={(event) => event.stopPropagation()}
                        className="flex h-[26px] shrink-0 items-center gap-1 rounded-md bg-soft px-2 text-[12px] font-semibold text-accent-ink hover:bg-accent hover:text-on-accent"
                    >
                        <Icon name="hex" size={13} />
                        Oproepen
                    </Link>
                )}
            </span>
            {card.problems.length > 0 && (
                <span className="-mt-0.5 flex flex-col gap-0.5 border-l-2 border-red/35 py-0.5 pl-2.5">
                    {card.problems.slice(0, 3).map((problem) => {
                        const content = (
                            <>
                                <span className="shrink-0 font-mono text-[10.5px] font-semibold text-muted">
                                    {problem.source}
                                </span>
                                <span className="truncate">{problem.label}</span>
                            </>
                        );
                        const classes = 'flex min-w-0 items-center gap-1.5 text-xs text-red';
                        return problem.url ? (
                            <a
                                key={problem.label}
                                href={problem.url}
                                target="_blank"
                                rel="noreferrer"
                                onClick={(event) => event.stopPropagation()}
                                className={`${classes} hover:[&>span:last-child]:underline`}
                            >
                                {content}
                            </a>
                        ) : (
                            <span key={problem.label} className={classes}>
                                {content}
                            </span>
                        );
                    })}
                    {card.problems.length > 3 && (
                        <span className="text-xs text-muted">+{card.problems.length - 3} meer</span>
                    )}
                </span>
            )}
            {(card.next || card.signals.length > 0) && (
                <span className="flex min-w-0 flex-wrap items-center gap-2">
                    <span className="max-w-full min-w-0">{card.next && <NextStep next={card.next} card={card} />}</span>
                    <span className="ml-auto flex items-center gap-2">
                        {card.signals.map((signal) => (
                            <Signal key={signal.icon} signal={signal} card={card} />
                        ))}
                    </span>
                </span>
            )}
        </div>
    );
}

function TokenButton({ count, onClick }: { count: number; onClick: () => void }) {
    return (
        <button
            type="button"
            title={`${count.toLocaleString('nl-NL')} tokens`}
            onClick={(event) => {
                event.stopPropagation();
                onClick();
            }}
            className="shrink-0 rounded-md bg-gold-soft px-1.5 py-0.5 font-mono text-[11px] font-semibold text-gold hover:bg-gold/20"
        >
            {formatTokens(count)}
        </button>
    );
}

function CardDrawer({ card, onClose }: { card: Card; onClose: () => void }) {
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
                    <header className="fx-drawer-head relative flex shrink-0 flex-col gap-3 overflow-hidden border-b border-line px-4 pt-6 pb-5 sm:px-7">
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
                                <NextStep next={card.next} card={card} />
                            </div>
                        )}
                        <section className="flex flex-col gap-3 rounded-2xl border border-line bg-panel px-5 py-[18px]">
                            <div className="flex items-center gap-2.5">
                                <Icon name="session" size={17} className="text-accent" />
                                <h3 className="flex-1 text-[15px] font-semibold">Opdracht voor Claude</h3>
                            </div>
                            <p className="rounded-[10px] bg-soft px-3.5 py-3 font-mono text-[12.5px] leading-relaxed whitespace-pre-line text-muted">
                                {card.claude.prompt}
                            </p>
                            <div className="flex flex-wrap gap-2">
                                <ClaudeLink
                                    claude={card.claude}
                                    card={card}
                                    className="fx-btn flex h-10 items-center gap-2 rounded-[10px] bg-accent px-4 text-sm font-semibold text-on-accent"
                                >
                                    <Icon name="session" size={15} />
                                    {card.sessionId ? 'Ga verder in sessie' : 'Start Claude'}
                                </ClaudeLink>
                                <button
                                    type="button"
                                    onClick={() =>
                                        copyPrompt(card.claude.prompt).then(() =>
                                            toast('Opdracht voor Claude gekopieerd'),
                                        )
                                    }
                                    className="flex h-10 items-center gap-2 rounded-[10px] border border-line px-3.5 text-sm font-medium"
                                >
                                    <Icon name="copy" size={15} />
                                    Kopieer opdracht
                                </button>
                                {card.review && (
                                    <ClaudeLink
                                        claude={card.review}
                                        card={card}
                                        title="Start Claude met een reviewronde op deze branch"
                                        className="flex h-10 items-center gap-2 rounded-[10px] border border-accent-line bg-soft px-3.5 text-sm font-semibold text-accent-ink"
                                    >
                                        <Icon name="star" size={15} />
                                        Reviewronde
                                    </ClaudeLink>
                                )}
                            </div>
                            <span className="text-[12.5px] text-muted">
                                {card.sessionId
                                    ? `Opent "${card.session}" in Claude Desktop en zet de opdracht in het berichtvak; jij verstuurt hem.`
                                    : 'Opent een nieuwe sessie in Claude Desktop met deze opdracht klaar; jij verstuurt hem.'}
                            </span>
                        </section>
                        {card.copy ? (
                            <>
                                <section className="fx-shimmer fx-shimmer-panel relative flex flex-col gap-3.5 rounded-2xl border border-magic-line bg-panel px-5 py-[18px] shadow-[var(--glow)]">
                                    <div className="flex items-center gap-2.5">
                                        <Icon name="hex" size={18} className="text-accent" />
                                        <h3 className="flex-1 text-[15px] font-semibold">
                                            {card.copy.isMain ? 'Projectmap' : 'Werkkopie'}
                                        </h3>
                                    </div>
                                    <dl className="grid grid-cols-[96px_minmax(0,1fr)] gap-x-3 gap-y-1.5 text-[13.5px]">
                                        <dt className="text-muted">Map</dt>
                                        <dd className="font-mono text-[12.5px] break-all">{card.copy.folder}</dd>
                                        {card.copy.siteUrl && (
                                            <>
                                                <dt className="text-muted">Site</dt>
                                                <dd className="font-mono text-[12.5px] break-all">
                                                    {card.copy.siteUrl}
                                                </dd>
                                            </>
                                        )}
                                    </dl>
                                    <div className="flex flex-wrap gap-2">
                                        <button
                                            type="button"
                                            onClick={() => openCardFolder(card.key)}
                                            className="flex h-10 items-center gap-2 rounded-[10px] border border-line px-3.5 text-sm font-medium"
                                        >
                                            <Icon name="folder" size={15} />
                                            Open map
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => openInGitKraken(card.key)}
                                            className="flex h-10 items-center gap-2 rounded-[10px] border border-line px-3.5 text-sm font-medium"
                                        >
                                            <Icon name="board" size={15} />
                                            Open in GitKraken
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => openInPhpStorm(card.key)}
                                            className="flex h-10 items-center gap-2 rounded-[10px] border border-line px-3.5 text-sm font-medium"
                                        >
                                            <Icon name="code" size={15} />
                                            Open in PhpStorm
                                        </button>
                                        {card.copy.siteUrl ? (
                                            <a
                                                href={card.copy.siteUrl}
                                                target="_blank"
                                                rel="noreferrer"
                                                className="flex h-10 items-center gap-2 rounded-[10px] border border-accent-line bg-soft px-3.5 text-sm font-semibold text-accent-ink"
                                            >
                                                <Icon name="globe" size={15} />
                                                Open in browser
                                            </a>
                                        ) : (
                                            <span className="self-center text-[13px] text-muted">
                                                Herd serveert deze werkkopie nog niet
                                            </span>
                                        )}
                                    </div>
                                </section>
                            </>
                        ) : (
                            <section className="flex flex-wrap items-center gap-3.5 rounded-2xl border border-line bg-panel px-5 py-[18px]">
                                <div className="flex min-w-0 flex-[1_1_300px] flex-col gap-1">
                                    <h3 className="text-[15px] font-semibold">Nog geen werkkopie</h3>
                                    <span className="text-[13.5px] text-muted">
                                        Claude roept er een op in de map van het project.
                                    </span>
                                </div>
                                {card.projectFolder && (
                                    <button
                                        type="button"
                                        onClick={() => openInGitKraken(card.key)}
                                        title={card.projectFolder}
                                        className="flex h-10 items-center gap-2 rounded-[10px] border border-line px-3.5 text-sm font-medium"
                                    >
                                        <Icon name="board" size={15} />
                                        Open in GitKraken
                                    </button>
                                )}
                                {card.canSummon && (
                                    <Link
                                        href={`/oproepen/${encodeURIComponent(card.key)}`}
                                        className="flex h-10 items-center gap-2 rounded-[10px] border border-accent-line bg-soft px-4 text-sm font-semibold text-accent-ink"
                                    >
                                        <Icon name="hex" size={15} />
                                        Werkkopie oproepen
                                    </Link>
                                )}
                            </section>
                        )}

                        <section className="flex flex-wrap items-center gap-3.5 rounded-2xl border border-line bg-panel px-5 py-[18px]">
                            <div className="flex min-w-0 flex-[1_1_300px] flex-col gap-1">
                                <h3 className="text-[15px] font-semibold">Sessie</h3>
                                <span className="text-[13.5px] text-muted">
                                    {card.session
                                        ? `${card.session} · ${card.sessionAge} actief`
                                        : 'Nog geen sessie voor dit ticket'}
                                </span>
                            </div>
                            {card.session && (
                                <button
                                    type="button"
                                    onClick={() => openSession(card.sessionId ?? '', card.session ?? '')}
                                    className="flex h-10 items-center gap-2 rounded-[10px] border border-accent-line bg-soft px-4 text-sm font-semibold text-accent-ink"
                                >
                                    <Icon name="session" size={15} />
                                    Open in Claude Desktop
                                </button>
                            )}
                        </section>

                        <section className="flex flex-col gap-3 rounded-2xl border border-line bg-panel px-5 py-[18px]">
                            <div className="flex items-center gap-2.5">
                                <h3 className="flex-1 text-[15px] font-semibold">Branch</h3>
                                <span className="font-mono text-[12.5px] text-muted">
                                    {card.branch} → {card.target}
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
                                        {check.href !== null ? (
                                            <a
                                                href={check.href}
                                                target="_blank"
                                                rel="noreferrer"
                                                className="grid h-[34px] place-items-center rounded-[9px] border border-line px-3 text-[13px] font-medium"
                                            >
                                                {check.action}
                                            </a>
                                        ) : (
                                            check.claude !== null && (
                                                <ClaudeLink
                                                    claude={check.claude}
                                                    card={card}
                                                    title="Start Claude met deze opdracht"
                                                    className="grid h-[34px] place-items-center rounded-[9px] border border-line px-3 text-[13px] font-medium"
                                                >
                                                    {check.action}
                                                </ClaudeLink>
                                            )
                                        )}
                                    </div>
                                ))}
                            </div>
                        </section>

                        <div className="grid gap-4 sm:grid-cols-2">
                            <section className="flex flex-col gap-2 rounded-2xl border border-line bg-panel px-5 py-[18px]">
                                <h3 className="text-[15px] font-semibold">Ticket</h3>
                                <TicketText text={card.description} />
                                {card.ticketUrl && (
                                    <a
                                        href={card.ticketUrl}
                                        target="_blank"
                                        rel="noreferrer"
                                        className="text-[13.5px] font-medium text-accent-ink"
                                    >
                                        Open in Jira
                                    </a>
                                )}
                            </section>
                            <section className="flex flex-col gap-2 rounded-2xl border border-line bg-panel px-5 py-[18px]">
                                <h3 className="text-[15px] font-semibold">Regels &amp; skills</h3>
                                <p className="text-[13.5px] leading-relaxed text-muted">
                                    Globale regels en die van {card.project || 'het project'} staan in het spreukenboek.
                                </p>
                                <Link href="/spreukenboek" className="text-[13.5px] font-medium text-accent-ink">
                                    Open het spreukenboek
                                </Link>
                            </section>
                        </div>

                        <div className="mt-auto flex flex-wrap items-center justify-end gap-2">
                            {card.archive ? (
                                <>
                                    <span
                                        className={`mr-auto text-[13px] ${card.archive.changed ? 'text-red' : 'text-muted'}`}
                                    >
                                        {card.archive.label}
                                    </span>
                                    {card.archive.changed && (
                                        <button
                                            type="button"
                                            title="Archief bijwerken naar de status van nu"
                                            onClick={() => archiveCard(card.key)}
                                            className="flex h-9 items-center gap-1.5 rounded-[9px] border border-line px-3 text-[13px] font-medium"
                                        >
                                            Gezien
                                        </button>
                                    )}
                                    <button
                                        type="button"
                                        onClick={() => restoreCard(card.key)}
                                        className="flex h-9 items-center gap-1.5 rounded-[9px] border border-line px-3 text-[13px] font-medium"
                                    >
                                        <Icon name="board" size={15} />
                                        Terugzetten op het bord
                                    </button>
                                </>
                            ) : (
                                <button
                                    type="button"
                                    title="Haal de kaart van het bord; je ziet hem terug onder Gearchiveerd"
                                    onClick={() => archiveCard(card.key, onClose)}
                                    className="flex h-9 items-center gap-1.5 rounded-[9px] px-3 text-[13px] font-medium text-muted hover:bg-soft hover:text-ink"
                                >
                                    <Icon name="book" size={15} />
                                    Archiveren
                                </button>
                            )}
                            {card.cleanUp && (
                                <Link
                                    href={`/opruimen/${encodeURIComponent(card.key)}`}
                                    title="Kies wat er opgeruimd wordt"
                                    className="flex h-9 items-center gap-1.5 rounded-[9px] px-3 text-[13px] font-medium text-red hover:bg-red/10"
                                >
                                    <Icon name="flame" size={15} />
                                    Opruimen
                                </Link>
                            )}
                        </div>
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
