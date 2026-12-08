import { useState } from 'react';

import ConfirmDialog, { type Confirmation } from '@/components/ConfirmDialog';
import Icon from '@/components/Icon';
import AppLayout from '@/layouts/AppLayout';
import { toast } from '@/toast';
import type { Scope, Spell } from '@/types/concept';

const withoutKey = (record: Record<string, string>, key: string): Record<string, string> =>
    Object.fromEntries(Object.entries(record).filter(([candidate]) => candidate !== key));

export default function Index({ scopes }: { scopes: Scope[] }) {
    const firstSpell = scopes[0]?.rules[0] ?? scopes[0]?.skills[0];
    const askedPath = typeof window === 'undefined' ? null : new URLSearchParams(window.location.search).get('spreuk');
    const askedScope = scopes.find((scope) =>
        [...scope.rules, ...scope.skills].some((candidate) => candidate.path === askedPath),
    );
    const [spellPath, setSpellPath] = useState(askedScope ? (askedPath ?? '') : (firstSpell?.path ?? ''));
    const [openScopes, setOpenScopes] = useState<string[]>(
        askedScope ? [askedScope.name] : scopes[0] ? [scopes[0].name] : [],
    );
    const [search, setSearch] = useState('');
    const [saved, setSaved] = useState<Record<string, string>>({});
    const [drafts, setDrafts] = useState<Record<string, string>>({});
    const [confirmation, setConfirmation] = useState<Confirmation | null>(null);

    const needle = search.trim().toLowerCase();
    const matches = (spell: Spell) => needle === '' || spell.name.toLowerCase().includes(needle);
    const located = scopes
        .flatMap((scope) => [
            ...scope.rules.map((spell) => ({ scope, group: 'Regels', spell })),
            ...scope.skills.map((spell) => ({ scope, group: 'Skills', spell })),
        ])
        .find((entry) => entry.spell.path === spellPath);
    const spell = located?.spell;

    const savedText = (candidate: Spell) => saved[candidate.path] ?? candidate.content;
    const text = (candidate: Spell) => drafts[candidate.path] ?? savedText(candidate);
    const isEdited = (candidate: Spell) => text(candidate) !== savedText(candidate);
    const editedIn = (scope: Scope) => [...scope.rules, ...scope.skills].filter(isEdited).length;

    const toggleScope = (name: string) =>
        setOpenScopes((names) => (names.includes(name) ? names.filter((open) => open !== name) : [...names, name]));

    const save = () => {
        if (!spell) {
            return;
        }
        setSaved((current) => ({ ...current, [spell.path]: text(spell) }));
        setDrafts((current) => withoutKey(current, spell.path));
        toast(`${spell.name} opgeslagen (alleen in dit concept)`);
    };

    const group = (title: string, spells: Spell[]) => {
        const shown = spells.filter(matches);
        if (shown.length === 0) {
            return null;
        }
        return (
            <div className="flex flex-col">
                <span className="flex items-center gap-2 py-1.5 pl-9 text-[11.5px] font-semibold tracking-wider text-muted uppercase">
                    {title}
                    <span className="font-mono font-normal tracking-normal">{shown.length}</span>
                </span>
                <div className="ml-[42px] flex flex-col border-l border-line">
                    {shown.map((candidate) => {
                        const active = candidate.path === spellPath;
                        return (
                            <button
                                key={candidate.path}
                                type="button"
                                onClick={() => setSpellPath(candidate.path)}
                                aria-current={active}
                                className={`-ml-px flex items-center gap-2 border-l-2 py-1.5 pr-3 pl-3 text-left ${active ? 'border-accent bg-soft text-accent-ink' : 'border-transparent text-ink hover:border-line hover:bg-soft/40'}`}
                            >
                                <span className="min-w-0 flex-1 truncate font-mono text-[13px]">{candidate.name}</span>
                                {isEdited(candidate) && (
                                    <span
                                        title="Niet opgeslagen"
                                        className="size-[7px] shrink-0 rounded-full bg-gold"
                                    />
                                )}
                            </button>
                        );
                    })}
                </div>
            </div>
        );
    };

    return (
        <AppLayout title="Spreukenboek">
            <div className="flex flex-col gap-5 md:h-[calc(100vh-56px)]">
                <div className="flex flex-col gap-1">
                    <h1 className="font-serif text-3xl font-semibold">Spreukenboek</h1>
                    <span className="text-sm text-muted">Regels en skills, globaal en per project</span>
                </div>

                <div className="grid min-h-0 flex-1 gap-4 md:grid-cols-[minmax(260px,320px)_minmax(0,1fr)]">
                    <section
                        aria-label="Bestanden"
                        className="flex max-h-[45vh] min-h-0 flex-col rounded-2xl border border-line bg-panel md:max-h-none"
                    >
                        <label className="m-2 flex h-9 items-center gap-2 rounded-[9px] border border-line bg-work px-3 text-muted">
                            <Icon name="search" size={14} />
                            <span className="sr-only">Zoeken</span>
                            <input
                                type="search"
                                value={search}
                                onChange={(event) => setSearch(event.target.value)}
                                placeholder="Zoek een regel of skill"
                                className="min-w-0 flex-1 bg-transparent text-[13px] text-ink outline-none placeholder:text-muted"
                            />
                        </label>

                        <div className="flex min-h-0 flex-1 flex-col overflow-y-auto px-2 pb-2">
                            {scopes.map((scope, index) => {
                                const visible = [...scope.rules, ...scope.skills].some(matches);
                                if (!visible) {
                                    return null;
                                }
                                const open = needle !== '' || openScopes.includes(scope.name);
                                const holdsActive = located?.scope.name === scope.name;
                                const edited = editedIn(scope);
                                return (
                                    <div key={scope.name} className="flex flex-col">
                                        {index === 1 && (
                                            <span className="mx-3 mt-3 mb-1 text-[11.5px] font-semibold tracking-wider text-muted uppercase">
                                                Projecten
                                            </span>
                                        )}
                                        <button
                                            type="button"
                                            onClick={() => toggleScope(scope.name)}
                                            aria-expanded={open}
                                            className="flex items-center gap-2.5 rounded-[10px] px-2.5 py-2 text-left hover:bg-soft/40"
                                        >
                                            <span
                                                className={`text-[10px] text-muted transition-transform ${open ? 'rotate-90' : ''}`}
                                                aria-hidden="true"
                                            >
                                                ▶
                                            </span>
                                            <Icon
                                                name={index === 0 ? 'globe' : 'hex'}
                                                size={16}
                                                className={holdsActive ? 'text-accent' : 'text-muted'}
                                            />
                                            <span className="flex min-w-0 flex-1 flex-col">
                                                <span
                                                    className={`truncate text-sm ${holdsActive ? 'font-semibold' : 'font-medium'}`}
                                                >
                                                    {scope.name}
                                                </span>
                                                {!open && (
                                                    <span className="truncate text-[11.5px] text-muted">
                                                        {scope.rules.length} regels · {scope.skills.length} skills
                                                    </span>
                                                )}
                                            </span>
                                            {edited > 0 && (
                                                <span className="rounded-full bg-gold-soft px-1.5 text-[11px] font-semibold text-gold">
                                                    {edited}
                                                </span>
                                            )}
                                        </button>
                                        {open && (
                                            <div className="flex flex-col pb-2">
                                                {group('Regels', scope.rules)}
                                                {group('Skills', scope.skills)}
                                            </div>
                                        )}
                                    </div>
                                );
                            })}
                        </div>

                        <button
                            type="button"
                            onClick={() => toast('Nieuw bestand: nog niet gekoppeld in dit concept')}
                            className="m-2 h-[34px] rounded-[9px] border border-dashed border-line text-[13px] font-medium text-muted hover:text-ink"
                        >
                            Nieuw bestand
                        </button>
                    </section>

                    {spell && located && (
                        <section
                            aria-label={spell.name}
                            className="flex min-w-0 flex-col overflow-hidden rounded-2xl border border-line bg-panel"
                        >
                            <div className="flex flex-wrap items-center gap-2.5 border-b border-line px-[18px] py-3.5">
                                <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                                    <span className="flex items-center gap-1.5 text-[12.5px] text-muted">
                                        <span>{located.scope.name}</span>
                                        <span aria-hidden="true">›</span>
                                        <span>{located.group}</span>
                                    </span>
                                    <h2 className="font-mono text-[15px] font-medium">{spell.name}</h2>
                                    <span className="truncate font-mono text-xs text-muted">{spell.path}</span>
                                </div>
                                {isEdited(spell) && (
                                    <span className="text-[13px] font-medium text-gold">Gewijzigd</span>
                                )}
                                <button
                                    type="button"
                                    disabled={!isEdited(spell)}
                                    onClick={() =>
                                        setConfirmation({
                                            title: 'Wijzigingen weggooien?',
                                            body: 'Het bestand gaat terug naar de laatst opgeslagen versie.',
                                            items: [spell.path],
                                            confirmLabel: 'Weggooien',
                                            onConfirm: () => setDrafts((current) => withoutKey(current, spell.path)),
                                        })
                                    }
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
                                className="min-h-[55vh] flex-1 resize-none bg-work md:min-h-0 px-5 py-[18px] font-mono text-[13.5px] leading-[1.7] text-ink outline-none"
                            />
                        </section>
                    )}
                </div>
            </div>
            {confirmation && <ConfirmDialog confirmation={confirmation} onClose={() => setConfirmation(null)} />}
        </AppLayout>
    );
}
