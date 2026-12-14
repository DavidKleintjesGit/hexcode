import { router } from '@inertiajs/react';
import { useState } from 'react';

import Icon from '@/components/Icon';
import { toast } from '@/toast';
import type { LooseDatabase } from '@/types/concept';

/** The databases of no working copy and no card, to choose and hand to Claude for removal. */
export default function LooseDatabases({ looseDatabases }: { looseDatabases: LooseDatabase[] }) {
    const [open, setOpen] = useState(false);
    const [chosen, setChosen] = useState<string[]>(() =>
        looseDatabases.filter((looseDatabase) => looseDatabase.chosen).map((looseDatabase) => looseDatabase.key),
    );
    const groups = [
        { title: 'Met een ticketcode', databases: looseDatabases.filter((looseDatabase) => !looseDatabase.test) },
        { title: 'Testdatabases', databases: looseDatabases.filter((looseDatabase) => looseDatabase.test) },
    ].filter((group) => group.databases.length > 0);

    const toggle = (key: string) =>
        setChosen((current) =>
            current.includes(key) ? current.filter((chosenKey) => chosenKey !== key) : [...current, key],
        );

    const cleanUp = () => {
        toast('De opdracht staat klaar in Claude: druk daar op Enter om te starten');
        router.post(
            '/opgeruimde-databases',
            { databases: chosen },
            {
                preserveScroll: true,
                preserveState: true,
                onError: () => toast('Claude kon niet gestart worden'),
            },
        );
    };

    return (
        <section aria-label="Losse databases" className="flex flex-col gap-2.5 rounded-2xl bg-column p-3">
            <button
                type="button"
                aria-expanded={open}
                onClick={() => setOpen((current) => !current)}
                className="flex items-center gap-2 rounded-lg px-1.5 py-1 text-left hover:bg-soft/40"
            >
                <Icon name="hex" size={15} className="text-muted" />
                <h2 className="text-sm font-semibold">Losse databases</h2>
                <span className="grid h-[22px] min-w-[22px] place-items-center rounded-full bg-panel px-1.5 text-xs text-muted">
                    {looseDatabases.length}
                </span>
                <span className="hidden flex-1 text-right text-[12.5px] text-muted sm:block">
                    Van geen werkkopie of ticket op het bord
                </span>
                <svg
                    viewBox="0 0 16 16"
                    aria-hidden="true"
                    className={`ml-auto size-4 shrink-0 text-muted transition-transform sm:ml-0 ${open ? 'rotate-180' : ''}`}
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
            {open && (
                <div className="flex flex-col gap-3">
                    {groups.map((group) => (
                        <div key={group.title} className="flex flex-col gap-1.5">
                            <h3 className="px-1.5 text-[11px] font-semibold tracking-wider text-muted uppercase">
                                {group.title}
                            </h3>
                            <div className="grid grid-cols-1 gap-2 md:grid-cols-2 xl:grid-cols-3">
                                {group.databases.map((looseDatabase) => (
                                    <label
                                        key={looseDatabase.key}
                                        className="flex min-w-0 cursor-pointer items-center gap-3 rounded-xl border border-line bg-card px-3.5 py-2.5 hover:border-red/45"
                                    >
                                        <input
                                            type="checkbox"
                                            checked={chosen.includes(looseDatabase.key)}
                                            onChange={() => toggle(looseDatabase.key)}
                                            className="size-4 shrink-0 accent-red"
                                        />
                                        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                                            <span className="truncate font-mono text-[13px] text-accent-ink">
                                                {looseDatabase.name}
                                            </span>
                                            <span className="truncate text-[12px] text-muted">
                                                {looseDatabase.server} · {looseDatabase.megabytes} MB
                                            </span>
                                        </div>
                                    </label>
                                ))}
                            </div>
                        </div>
                    ))}
                    <div className="flex justify-end">
                        <button
                            type="button"
                            disabled={chosen.length === 0}
                            onClick={cleanUp}
                            className="flex items-center gap-2 rounded-xl bg-red px-4 py-2 text-sm font-semibold text-bg disabled:opacity-40"
                        >
                            <Icon name="flame" size={15} />
                            {chosen.length} opruimen in Claude
                        </button>
                    </div>
                </div>
            )}
        </section>
    );
}
