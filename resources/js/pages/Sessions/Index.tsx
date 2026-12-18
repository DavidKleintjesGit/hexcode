import { Link, useForm } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import ConfirmDialog, { type Confirmation } from '@/components/ConfirmDialog';
import Icon from '@/components/Icon';
import Select from '@/components/Select';
import Sorter from '@/components/Sorter';
import WorkDialog from '@/components/WorkDialog';
import AppLayout from '@/layouts/AppLayout';
import { openSession } from '@/desktop';
import { toast } from '@/toast';
import { formatTokens, type Session, type SessionUsage } from '@/types/concept';

export default function Index({
    sessions,
    usage = {},
    sessionTasks,
    taskChoices,
}: {
    sessions: Session[];
    /** Deferred: absent until the client fetched it after the first render. */
    usage?: Record<string, SessionUsage>;
    sessionTasks: Record<string, string>;
    taskChoices: Record<string, string>;
}) {
    const [hidden, setHidden] = useState<string[]>([]);
    const rows = sessions.filter((session) => !hidden.includes(session.id));
    const [search, setSearch] = useState('');
    const [project, setProject] = useState('');
    const [picked, setPicked] = useState<string[]>([]);
    const [confirmation, setConfirmation] = useState<Confirmation | null>(null);
    const [linking, setLinking] = useState<Session | null>(null);
    const projects = useMemo(
        () => [...new Set(sessions.map((session) => session.project).filter(Boolean))].sort(),
        [sessions],
    );
    const needle = search.trim().toLowerCase();
    const shown = rows.filter(
        (session) =>
            (project === '' || (project === 'zonder-project' ? !session.project : session.project === project)) &&
            (needle === '' ||
                [session.name, session.project, session.branch, sessionTasks[session.id] ?? ''].some((text) =>
                    text.toLowerCase().includes(needle),
                )),
    );
    const [order, setOrder] = useState<string[]>(() => {
        try {
            return JSON.parse(window.localStorage.getItem('hexcode:sessions-sort') ?? '[]') as string[];
        } catch {
            return [];
        }
    });
    const chooseOrder = (chosen: string[]) => {
        setOrder(chosen);
        window.localStorage.setItem('hexcode:sessions-sort', JSON.stringify(chosen));
    };
    const recency = new Map(sessions.map((session, index) => [session.id, index]));
    const orders: Record<string, (a: Session, b: Session) => number> = {
        recent: (a, b) => (recency.get(a.id) ?? 0) - (recency.get(b.id) ?? 0),
        tokens: (a, b) => (usage[b.id]?.total ?? 0) - (usage[a.id]?.total ?? 0),
        turns: (a, b) => b.turns - a.turns,
        project: (a, b) => (a.project || '~').localeCompare(b.project || '~'),
        task: (a, b) => (sessionTasks[a.id] || '~').localeCompare(sessionTasks[b.id] || '~', 'nl', { numeric: true }),
    };
    const sorted = [...shown].sort((a, b) => {
        for (const key of order) {
            const difference = orders[key]?.(a, b) ?? 0;
            if (difference !== 0) return difference;
        }
        return orders.recent(a, b);
    });
    const running = rows.filter((session) => session.running).length;

    const toggle = (name: string) =>
        setPicked((names) =>
            names.includes(name) ? names.filter((pickedName) => pickedName !== name) : [...names, name],
        );

    const remove = () => {
        setHidden((current) => [...current, ...picked]);
        toast(`${picked.length} ${picked.length === 1 ? 'sessie' : 'sessies'} verwijderd (alleen in dit concept)`);
        setPicked([]);
    };

    return (
        <AppLayout title="Sessies" width="narrow">
            <div className="flex flex-col gap-5 pb-24">
                <div className="flex flex-wrap items-center gap-3">
                    <div className="flex w-full flex-col gap-1 sm:w-auto sm:flex-1">
                        <h1 className="font-serif text-3xl font-semibold">Sessies</h1>
                        <span className="text-sm text-muted">
                            {rows.length} sessies · {running} draaien nu
                        </span>
                    </div>
                    <label className="flex h-10 w-full items-center gap-2 rounded-[10px] border border-line bg-panel px-3 text-muted">
                        <Icon name="search" size={15} />
                        <span className="sr-only">Zoeken</span>
                        <input
                            type="search"
                            value={search}
                            onChange={(event) => setSearch(event.target.value)}
                            placeholder="Zoek op naam, project, branch of ticket"
                            className="min-w-0 flex-1 bg-transparent text-sm text-ink outline-none placeholder:text-muted"
                        />
                    </label>
                    <Select
                        label="Project"
                        value={project}
                        onChange={setProject}
                        options={[
                            { value: '', label: 'Alle projecten', hint: String(sessions.length) },
                            ...projects.map((name) => ({
                                value: name,
                                label: name,
                                hint: String(sessions.filter((entry) => entry.project === name).length),
                            })),
                            ...(sessions.some((session) => !session.project)
                                ? [{ value: 'zonder-project', label: 'Zonder project' }]
                                : []),
                        ]}
                    />
                    <Sorter
                        value={order}
                        onChange={chooseOrder}
                        keys={[
                            { value: 'recent', label: 'Laatst actief', hint: 'nieuwste eerst' },
                            { value: 'tokens', label: 'Tokens', hint: 'meeste eerst' },
                            { value: 'turns', label: 'Beurten', hint: 'meeste eerst' },
                            { value: 'project', label: 'Project', hint: 'A → Z' },
                            { value: 'task', label: 'Taak', hint: 'op nummer' },
                        ]}
                    />
                </div>

                <section aria-label="Sessies" className="overflow-hidden rounded-2xl border border-line bg-panel">
                    <div className="hidden items-center gap-3 border-b border-line px-[18px] py-2 text-xs text-muted md:flex">
                        <span className="ml-12 flex-1">Sessie</span>
                        <span className="w-24">Taak</span>
                        <span className="w-20">Status</span>
                        <span className="w-16 text-right">Beurten</span>
                        <span className="w-16 text-right">Tokens</span>
                        <span className="w-20 text-right">Laatst</span>
                        <span className="w-[34px]" />
                    </div>
                    {sorted.map((session) => {
                        const isPicked = picked.includes(session.id);
                        return (
                            <div
                                key={session.id}
                                className={`flex items-center gap-3 border-b border-line px-3.5 py-3 last:border-b-0 sm:gap-3.5 sm:px-[18px] ${isPicked ? 'bg-soft' : ''}`}
                            >
                                {session.running ? (
                                    <span
                                        title="Draait nu"
                                        className="grid size-[18px] place-items-center text-muted"
                                        aria-label="Draait nu, blijft staan"
                                    >
                                        ·
                                    </span>
                                ) : (
                                    <input
                                        type="checkbox"
                                        checked={isPicked}
                                        onChange={() => toggle(session.id)}
                                        aria-label={`${session.name} kiezen`}
                                        className="size-[18px] accent-[var(--accent)]"
                                    />
                                )}
                                <span
                                    className={`size-2 shrink-0 rounded-full ${session.running ? 'fx-pulse bg-green' : 'bg-line'}`}
                                />
                                <Link
                                    href={`/sessies/${encodeURIComponent(session.id)}`}
                                    className="group flex min-w-0 flex-1 flex-col gap-0.5"
                                >
                                    <b className="truncate text-sm font-semibold group-hover:underline">
                                        {session.name}
                                    </b>
                                    <small className="truncate font-mono text-xs text-muted">
                                        {[session.project || 'geen project', session.branch]
                                            .filter(Boolean)
                                            .join(' · ')}
                                    </small>
                                    <small className="truncate text-xs text-muted sm:hidden">
                                        {session.running ? 'Draait nu' : 'Stil'} · {session.turns} beurten ·{' '}
                                        {session.age}
                                        {usage[session.id] && ` · ${formatTokens(usage[session.id].total)} tokens`}
                                    </small>
                                </Link>
                                <button
                                    type="button"
                                    aria-label={`Taak koppelen aan ${session.name}`}
                                    onClick={() => setLinking(session)}
                                    className={`w-[5.5rem] shrink-0 truncate text-left font-mono text-xs hover:underline md:w-24 ${sessionTasks[session.id]?.startsWith('T-') ? 'text-purple-300' : 'text-accent-ink'}`}
                                >
                                    {sessionTasks[session.id] || 'Koppelen…'}
                                </button>
                                <span
                                    className={`hidden w-20 shrink-0 text-[13px] md:block ${session.running ? 'text-green' : 'text-muted'}`}
                                >
                                    {session.running ? 'Draait nu' : 'Stil'}
                                </span>
                                <span className="hidden w-16 shrink-0 text-right text-[13px] text-muted md:block">
                                    {session.turns}
                                </span>
                                <Link
                                    href={`/sessies/${encodeURIComponent(session.id)}`}
                                    className="hidden w-16 shrink-0 text-right font-mono text-[13px] whitespace-nowrap text-gold hover:underline sm:block"
                                >
                                    {usage[session.id] ? formatTokens(usage[session.id].total) : '–'}
                                </Link>
                                <span className="hidden w-20 shrink-0 text-right text-[13px] text-muted md:block">
                                    {session.age}
                                </span>
                                <button
                                    type="button"
                                    title="Open in Claude Desktop"
                                    aria-label={`Open ${session.name} in Claude Desktop`}
                                    onClick={() => openSession(session.id, session.name)}
                                    className="grid size-[34px] shrink-0 place-items-center rounded-[9px] border border-accent-line bg-soft text-accent-ink hover:bg-accent hover:text-on-accent"
                                >
                                    <Icon name="session" size={15} />
                                </button>
                            </div>
                        );
                    })}
                    {shown.length === 0 && <p className="px-[18px] py-6 text-sm text-muted">Geen sessies gevonden.</p>}
                </section>
            </div>

            {picked.length > 0 && (
                <div className="fx-rise fixed right-4 bottom-24 left-4 z-20 md:right-8 md:bottom-6 md:left-[96px] flex items-center gap-3 rounded-[14px] border border-line bg-panel px-4 py-3 shadow-[0_10px_30px_rgb(0_0_0/0.25)]">
                    <span className="flex-1 text-sm font-semibold">
                        {picked.length} {picked.length === 1 ? 'sessie' : 'sessies'} gekozen
                    </span>
                    <button
                        type="button"
                        onClick={() => setPicked([])}
                        className="h-9 rounded-[9px] px-3 text-[13px] font-medium text-muted"
                    >
                        Selectie wissen
                    </button>
                    <button
                        type="button"
                        onClick={() =>
                            setConfirmation({
                                title: `${picked.length} ${picked.length === 1 ? 'sessie' : 'sessies'} verwijderen?`,
                                body: 'De gesprekken verdwijnen uit Claude Desktop, met alles wat erin besproken is.',
                                items: rows
                                    .filter((session) => picked.includes(session.id))
                                    .map((session) => session.name),
                                confirmLabel: 'Verwijderen',
                                onConfirm: remove,
                            })
                        }
                        className="h-9 rounded-[9px] border border-red px-3.5 text-[13px] font-semibold text-red"
                    >
                        Verwijderen
                    </button>
                </div>
            )}
            {confirmation && <ConfirmDialog confirmation={confirmation} onClose={() => setConfirmation(null)} />}
            {linking && (
                <SessionTaskForm
                    session={linking}
                    current={sessionTasks[linking.id] ?? ''}
                    choices={taskChoices}
                    onClose={() => setLinking(null)}
                />
            )}
        </AppLayout>
    );
}

function SessionTaskForm({
    session,
    current,
    choices,
    onClose,
}: {
    session: Session;
    current: string;
    choices: Record<string, string>;
    onClose: () => void;
}) {
    const form = useForm({ code: current });
    return (
        <WorkDialog title="Sessie koppelen" onClose={onClose}>
            <form
                className="grid gap-3"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.patch(`/sessies/${encodeURIComponent(session.id)}/taak`, {
                        preserveScroll: true,
                        onSuccess: onClose,
                    });
                }}
            >
                <p className="text-sm text-muted">{session.name}</p>
                <label className="grid gap-2 text-sm">
                    Taak
                    <select
                        className="rounded-lg border border-line bg-work px-3 py-2"
                        value={form.data.code}
                        onChange={(event) => form.setData('code', event.target.value)}
                    >
                        <option value="">Geen taak</option>
                        {current && !(current in choices) && <option value={current}>{current}</option>}
                        {Object.entries(choices).map(([code, title]) => (
                            <option key={code} value={code}>
                                {code} · {title}
                            </option>
                        ))}
                    </select>
                </label>
                {form.errors.code && (
                    <p role="alert" className="text-sm text-red">
                        {form.errors.code}
                    </p>
                )}
                <button
                    disabled={form.processing}
                    className="justify-self-end rounded-lg border border-accent-line bg-soft px-4 py-2 text-sm font-semibold text-accent-ink"
                >
                    Opslaan
                </button>
            </form>
        </WorkDialog>
    );
}
