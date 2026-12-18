import { router } from '@inertiajs/react';
import { useState } from 'react';

import BulkActions from '@/components/BulkActions';
import Icon from '@/components/Icon';
import Wand from '@/components/Wand';
import AppLayout from '@/layouts/AppLayout';
import { toast } from '@/toast';

const groups = [
    { id: 'tickets', tab: 'Tickets', label: 'Per ticket' },
    { id: 'copies', tab: 'Werkkopieën', label: 'Werkkopieën zonder ticket' },
    { id: 'databases', tab: 'Testdatabases', label: 'Testdatabases van niemand' },
    { id: 'branches', tab: 'Branches', label: 'Branches zonder ticketcode' },
    { id: 'herd', tab: 'Herd-sites', label: 'Dode Herd-sites zonder ticket' },
    { id: 'claude', tab: 'Claude', label: 'Claude-werkkopieën' },
] as const;

type Resource = {
    kind: string;
    name: string;
    location: string;
    detail: string;
    megabytes: number | null;
};

type Row = {
    id: string;
    group: (typeof groups)[number]['id'];
    label: string;
    detail: string;
    items: Resource[];
    selectable: boolean;
    choiceLabel: string;
    choiceTone: 'green' | 'gold' | 'quiet';
};

const choiceTones = {
    green: 'border-green/40 text-green',
    gold: 'border-gold/40 text-gold',
    quiet: 'border-line text-muted',
};

const sizes = new Intl.NumberFormat('nl-NL', { maximumFractionDigits: 2 });

function formatSize(megabytes: number) {
    return megabytes >= 1000 ? `${sizes.format(megabytes / 1000)} GB` : `${sizes.format(megabytes)} MB`;
}

export default function Index({ rows }: { rows: Row[] }) {
    const [selected, setSelected] = useState<string[]>([]);
    const [selectMode, setSelectMode] = useState(false);
    const [sending, setSending] = useState(false);
    const [wandActive, setWandActive] = useState(false);
    const picked = rows.filter((row) => selected.includes(row.id));
    const total = picked.flatMap((row) => row.items).reduce((sum, item) => sum + (item.megabytes ?? 0), 0);

    function toggle(id: string) {
        if (!rows.find((row) => row.id === id)?.selectable) {
            return;
        }
        setSelected((current) => (current.includes(id) ? current.filter((value) => value !== id) : [...current, id]));
    }

    function startCleanUp() {
        router.post(
            '/opruimselecties',
            { rows: picked.map((row) => row.id) },
            {
                preserveScroll: true,
                onStart: () => setSending(true),
                onSuccess: () => {
                    toast('De opruimopdracht staat klaar in Claude.');
                    setSelected([]);
                },
                onError: (errors) => toast(errors.rows ?? 'De opruimopdracht kon niet worden gestart.'),
                onFinish: () => setSending(false),
            },
        );
    }

    return (
        <AppLayout title="Opruimen" width="wide">
            <div className="flex flex-col gap-5 pb-16">
                <header className="pr-20 md:pr-0">
                    <h1 className="font-serif text-3xl font-semibold">Opruimen</h1>
                    <p className="mt-1 text-sm text-muted">
                        Alles van tickets die in Jira klaar zijn. De rest staat er ter info.
                    </p>
                </header>
                <div className="flex flex-wrap items-center gap-3 text-sm text-muted">
                    <span>
                        <kbd className="rounded border border-line bg-panel px-1.5 py-0.5 font-mono text-ink">Ctrl</kbd>{' '}
                        + klik om regels te selecteren.
                    </span>
                    <button
                        type="button"
                        aria-pressed={selectMode}
                        onClick={() => setSelectMode((current) => !current)}
                        className={`rounded-lg border px-3 py-1.5 ${selectMode ? 'border-gold text-gold' : 'border-line text-ink'}`}
                    >
                        {selectMode ? 'Klaar met selecteren' : 'Selecteren'}
                    </button>
                </div>
                <nav
                    aria-label="Soorten opruimwerk"
                    className="grid auto-cols-max grid-flow-col gap-2 overflow-x-auto pb-2 lg:auto-cols-fr"
                >
                    {groups.map((group) => (
                        <a
                            key={group.id}
                            href={`#opruimen-${group.id}`}
                            className="flex items-center gap-2 rounded-xl border border-line bg-panel px-3 py-2 text-sm hover:border-accent-line lg:flex-col lg:items-start"
                        >
                            <span className="font-mono font-semibold text-accent-ink">
                                {rows.filter((row) => row.group === group.id).length}
                            </span>
                            {group.tab}
                        </a>
                    ))}
                </nav>
                {groups.map((group) => {
                    const entries = rows.filter((row) => row.group === group.id);
                    return (
                        <details
                            key={group.id}
                            id={`opruimen-${group.id}`}
                            open={entries.length > 0}
                            className="scroll-mt-4 rounded-2xl border border-line bg-column p-3 md:p-4"
                        >
                            <summary className="cursor-pointer rounded-lg px-1 py-1 font-semibold">
                                {group.id !== 'tickets' && (
                                    <span className="mr-2 rounded-full border border-line px-2 py-0.5 text-[11px] font-semibold text-muted">
                                        Ter info
                                    </span>
                                )}
                                {group.label}
                                <span className="ml-2 rounded-full bg-panel px-2 py-1 font-mono text-xs text-muted">
                                    {entries.length}
                                </span>
                            </summary>
                            {entries.length === 0 && <p className="mt-2 px-1 text-sm text-muted">Niets gevonden.</p>}
                            <div className="mt-2 flex flex-col gap-2">
                                {entries.map((row) => (
                                    <details
                                        key={row.id}
                                        className={`rounded-xl border bg-card ${selected.includes(row.id) ? 'wand-chosen border-gold' : 'border-line'}`}
                                    >
                                        <summary
                                            aria-label={`${row.label}${selected.includes(row.id) ? ', geselecteerd' : ''}`}
                                            onClick={(event) => {
                                                if (event.ctrlKey || event.metaKey || selectMode) {
                                                    event.preventDefault();
                                                    toggle(row.id);
                                                }
                                            }}
                                            onKeyDown={(event) => {
                                                if (
                                                    (event.ctrlKey || event.metaKey) &&
                                                    (event.key === 'Enter' || event.key === ' ')
                                                ) {
                                                    event.preventDefault();
                                                    toggle(row.id);
                                                }
                                            }}
                                            className="cursor-pointer rounded-xl px-3 py-3 hover:bg-soft/40"
                                        >
                                            {row.selectable && (
                                                <input
                                                    type="checkbox"
                                                    aria-label={`${row.label} kiezen`}
                                                    checked={selected.includes(row.id)}
                                                    onClick={(event) => event.stopPropagation()}
                                                    onChange={() => toggle(row.id)}
                                                    className="mr-2 size-4 align-middle accent-[var(--accent)]"
                                                />
                                            )}
                                            <span className="ml-1 font-mono text-sm font-semibold break-all text-accent-ink">
                                                {row.label}
                                            </span>
                                            {row.detail && (
                                                <span className="ml-2 text-sm text-muted">{row.detail}</span>
                                            )}
                                            {row.group === 'tickets' && (
                                                <span
                                                    className={`ml-2 rounded-full border px-2 py-0.5 text-[11px] font-semibold ${choiceTones[row.choiceTone]}`}
                                                >
                                                    {row.choiceLabel}
                                                </span>
                                            )}
                                            <span className="mt-2 flex flex-wrap gap-1.5 pl-4">
                                                {[...new Set(row.items.map((item) => item.kind))].map((kind) => (
                                                    <span
                                                        key={kind}
                                                        className="rounded-md bg-panel px-2 py-0.5 text-xs text-muted"
                                                    >
                                                        {kind}
                                                    </span>
                                                ))}
                                            </span>
                                        </summary>
                                        <ul className="flex flex-col gap-2 border-t border-line px-4 py-3 text-sm">
                                            {row.items.map((item) => (
                                                <li key={JSON.stringify([item.kind, item.name, item.location])}>
                                                    <span className="font-medium">{item.kind} </span>
                                                    <code className="break-all text-accent-ink">{item.name}</code>
                                                    <div className="break-all text-muted">
                                                        {item.location}
                                                        {item.detail && ` · ${item.detail}`}
                                                        {item.megabytes !== null && ` · ${formatSize(item.megabytes)}`}
                                                    </div>
                                                </li>
                                            ))}
                                        </ul>
                                    </details>
                                ))}
                            </div>
                        </details>
                    );
                })}
            </div>
            {picked.length > 0 && (
                <BulkActions label="Acties voor de gekozen regels">
                    <span role="status" className="mr-1 text-sm font-bold text-gold">
                        {picked.length} gekozen{total > 0 && ` · ${formatSize(total)} bekend`}
                    </span>
                    <button
                        type="button"
                        onClick={startCleanUp}
                        disabled={sending}
                        className="inline-flex h-9 items-center gap-2 rounded-[10px] border border-red/50 px-3 text-[13px] font-semibold text-red hover:bg-red/10 disabled:opacity-50"
                    >
                        <Icon name="flame" size={16} />
                        Opruimen in Claude
                    </button>
                    <button
                        type="button"
                        aria-label="Keuze wissen"
                        onClick={() => setSelected([])}
                        className="grid size-9 place-items-center rounded-[10px] border border-line text-muted hover:bg-soft hover:text-ink"
                    >
                        ✕
                    </button>
                </BulkActions>
            )}
            <Wand
                active={wandActive}
                onActiveChange={setWandActive}
                cards={[]}
                chosen={[]}
                onChosenChange={() => {}}
                onToggleWaiting={() => {}}
            />
        </AppLayout>
    );
}
