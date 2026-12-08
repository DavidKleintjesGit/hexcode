import { useState } from 'react';

import AppLayout from '@/layouts/AppLayout';
import { toast } from '@/toast';
import type { Scope, Spell } from '@/types/concept';

const withoutKey = (record: Record<string, string>, key: string): Record<string, string> =>
    Object.fromEntries(Object.entries(record).filter(([candidate]) => candidate !== key));

export default function Index({ scopes }: { scopes: Scope[] }) {
    const [scopeName, setScopeName] = useState(scopes[0]?.name ?? '');
    const scope = scopes.find((candidate) => candidate.name === scopeName) ?? scopes[0];
    const [spellPath, setSpellPath] = useState(scope?.rules[0]?.path ?? '');
    const [saved, setSaved] = useState<Record<string, string>>({});
    const [drafts, setDrafts] = useState<Record<string, string>>({});

    const spells = [...(scope?.rules ?? []), ...(scope?.skills ?? [])];
    const spell = spells.find((candidate) => candidate.path === spellPath) ?? spells[0];
    const savedText = (candidate: Spell) => saved[candidate.path] ?? candidate.content;
    const text = (candidate: Spell) => drafts[candidate.path] ?? savedText(candidate);
    const isEdited = (candidate: Spell) => text(candidate) !== savedText(candidate);

    const pickScope = (name: string) => {
        const next = scopes.find((candidate) => candidate.name === name);
        setScopeName(name);
        setSpellPath(next?.rules[0]?.path ?? next?.skills[0]?.path ?? '');
    };

    const save = () => {
        if (!spell) {
            return;
        }
        setSaved((current) => ({ ...current, [spell.path]: text(spell) }));
        setDrafts((current) => withoutKey(current, spell.path));
        toast(`${spell.name} opgeslagen (alleen in dit concept)`);
    };

    const fileList = (title: string, list: Spell[]) =>
        list.length > 0 && (
            <>
                <span className="mx-3 mt-2.5 mb-1 text-xs font-semibold tracking-wider text-muted uppercase">
                    {title}
                </span>
                {list.map((candidate) => (
                    <button
                        key={candidate.path}
                        type="button"
                        onClick={() => setSpellPath(candidate.path)}
                        className={`flex items-center gap-2 rounded-[9px] px-3 py-2 text-left ${candidate.path === spell?.path ? 'bg-soft text-accent-ink' : 'hover:bg-soft/50'}`}
                    >
                        <span className="min-w-0 flex-1 truncate font-mono text-[13px]">{candidate.name}</span>
                        {isEdited(candidate) && (
                            <span title="Niet opgeslagen" className="size-[7px] rounded-full bg-gold" />
                        )}
                    </button>
                ))}
            </>
        );

    return (
        <AppLayout title="Spreukenboek">
            <div className="flex h-[calc(100vh-56px)] flex-col gap-5">
                <div className="flex flex-col gap-1">
                    <h1 className="font-serif text-3xl font-semibold">Spreukenboek</h1>
                    <span className="text-sm text-muted">Regels en skills, globaal en per project</span>
                </div>

                <div className="grid min-h-0 flex-1 grid-cols-[minmax(190px,220px)_minmax(220px,260px)_minmax(0,1fr)] gap-4">
                    <section
                        aria-label="Waar"
                        className="flex flex-col gap-0.5 overflow-y-auto rounded-2xl border border-line bg-panel p-2"
                    >
                        {scopes.map((candidate, index) => (
                            <div key={candidate.name} className="flex flex-col">
                                {index === 1 && (
                                    <span className="mx-3 mt-2.5 mb-1 text-xs font-semibold tracking-wider text-muted uppercase">
                                        Projecten
                                    </span>
                                )}
                                <button
                                    type="button"
                                    onClick={() => pickScope(candidate.name)}
                                    className={`flex flex-col gap-0.5 rounded-[10px] px-3 py-2.5 text-left ${candidate.name === scope?.name ? 'bg-soft' : 'hover:bg-soft/50'}`}
                                >
                                    <span
                                        className={`text-sm ${candidate.name === scope?.name ? 'font-semibold text-accent-ink' : 'font-medium'}`}
                                    >
                                        {candidate.name}
                                    </span>
                                    <span className="truncate font-mono text-[11.5px] text-muted">
                                        {candidate.path}
                                    </span>
                                </button>
                            </div>
                        ))}
                    </section>

                    <section
                        aria-label="Bestanden"
                        className="flex flex-col gap-0.5 overflow-y-auto rounded-2xl border border-line bg-panel p-2"
                    >
                        {fileList('Regels', scope?.rules ?? [])}
                        {fileList('Skills', scope?.skills ?? [])}
                        <button
                            type="button"
                            onClick={() => toast('Nieuw bestand: nog niet gekoppeld in dit concept')}
                            className="mx-1 mt-auto mb-1 h-[34px] rounded-[9px] border border-dashed border-line text-[13px] font-medium text-muted"
                        >
                            Nieuw bestand
                        </button>
                    </section>

                    {spell && (
                        <section
                            aria-label={spell.name}
                            className="flex min-w-0 flex-col overflow-hidden rounded-2xl border border-line bg-panel"
                        >
                            <div className="flex flex-wrap items-center gap-2.5 border-b border-line px-[18px] py-3.5">
                                <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                                    <h2 className="font-mono text-[15px] font-medium">{spell.name}</h2>
                                    <span className="truncate font-mono text-xs text-muted">{spell.path}</span>
                                </div>
                                {isEdited(spell) && (
                                    <span className="text-[13px] font-medium text-gold">Gewijzigd</span>
                                )}
                                <button
                                    type="button"
                                    disabled={!isEdited(spell)}
                                    onClick={() => setDrafts((current) => withoutKey(current, spell.path))}
                                    className="h-9 rounded-[9px] border border-line px-3 text-[13px] font-medium disabled:opacity-50"
                                >
                                    Terugzetten
                                </button>
                                <button
                                    type="button"
                                    disabled={!isEdited(spell)}
                                    onClick={save}
                                    className="fx-btn h-9 rounded-[9px] bg-accent px-4 text-[13px] font-semibold text-on-accent disabled:opacity-50"
                                >
                                    Opslaan
                                </button>
                            </div>
                            <textarea
                                spellCheck={false}
                                aria-label={`Inhoud van ${spell.name}`}
                                value={text(spell)}
                                onChange={(event) =>
                                    setDrafts((current) => ({ ...current, [spell.path]: event.target.value }))
                                }
                                className="min-h-0 flex-1 resize-none bg-work px-5 py-[18px] font-mono text-[13.5px] leading-[1.7] text-ink outline-none"
                            />
                        </section>
                    )}
                </div>
            </div>
        </AppLayout>
    );
}
