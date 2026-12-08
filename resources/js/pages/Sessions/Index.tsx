import { useMemo, useState } from 'react';

import ConfirmDialog, { type Confirmation } from '@/components/ConfirmDialog';
import Icon from '@/components/Icon';
import Select from '@/components/Select';
import AppLayout from '@/layouts/AppLayout';
import { openSession } from '@/desktop';
import { toast } from '@/toast';
import type { Session } from '@/types/concept';

export default function Index({ sessions }: { sessions: Session[] }) {
    const [rows, setRows] = useState(sessions);
    const [search, setSearch] = useState('');
    const [project, setProject] = useState('');
    const [picked, setPicked] = useState<string[]>([]);
    const [confirmation, setConfirmation] = useState<Confirmation | null>(null);

    const projects = useMemo(
        () => [...new Set(sessions.map((session) => session.project).filter(Boolean))].sort(),
        [sessions],
    );
    const needle = search.trim().toLowerCase();
    const shown = rows.filter(
        (session) =>
            (project === '' || session.project === project) &&
            (needle === '' ||
                [session.name, session.project, session.branch].some((text) => text.toLowerCase().includes(needle))),
    );
    const running = rows.filter((session) => session.running).length;

    const toggle = (name: string) =>
        setPicked((names) =>
            names.includes(name) ? names.filter((pickedName) => pickedName !== name) : [...names, name],
        );

    const remove = () => {
        setRows((current) => current.filter((session) => !picked.includes(session.id)));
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
                        ]}
                    />
                </div>

                <section aria-label="Sessies" className="overflow-hidden rounded-2xl border border-line bg-panel">
                    {shown.map((session) => {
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
                                <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                                    <b className="truncate text-sm font-semibold">{session.name}</b>
                                    <small className="truncate font-mono text-xs text-muted">
                                        {[session.project || 'geen project', session.branch]
                                            .filter(Boolean)
                                            .join(' · ')}
                                    </small>
                                    <small className="truncate text-xs text-muted sm:hidden">
                                        {session.running ? 'Draait nu' : 'Stil'} · {session.turns} beurten ·{' '}
                                        {session.age}
                                    </small>
                                </span>
                                <span
                                    className={`hidden w-[110px] text-[13px] sm:block ${session.running ? 'text-green' : 'text-muted'}`}
                                >
                                    {session.running ? 'Draait nu' : 'Stil'}
                                </span>
                                <span className="hidden w-[100px] text-right text-[13px] text-muted sm:block">
                                    {session.turns} beurten
                                </span>
                                <span className="hidden w-[90px] text-right text-[13px] text-muted sm:block">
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
        </AppLayout>
    );
}
