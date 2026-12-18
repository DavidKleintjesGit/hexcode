import { useForm } from '@inertiajs/react';
import { useState } from 'react';

import WorkDialog from '@/components/WorkDialog';
import { formatTokens, type Session, type SessionUsage } from '@/types/concept';

const field = 'w-full rounded-lg border border-line bg-work px-3 py-2 text-sm text-ink';
const action =
    'self-end rounded-lg border border-accent-line bg-soft px-4 py-2 text-sm font-semibold text-accent-ink disabled:opacity-50';

type Props = {
    onClose: () => void;
    projects: string[];
    sessions: Session[];
    usage: Record<string, SessionUsage>;
};

type ProjectPreview = { git: boolean; herd: string[]; sessions: string[] };

export function ProjectForm({ onClose, usage }: Pick<Props, 'onClose' | 'usage'>) {
    const form = useForm({ folder: '', name: '' });
    const [preview, setPreview] = useState<ProjectPreview | null>(null);
    const [message, setMessage] = useState('');
    const [loading, setLoading] = useState(false);

    async function discover(folder: string) {
        if (!folder.trim()) return;
        setLoading(true);
        setMessage('');
        setPreview(null);
        try {
            const response = await fetch(`/eigen-projecten/voorvertoning?folder=${encodeURIComponent(folder.trim())}`);
            if (!response.ok) throw new Error();
            setPreview((await response.json()) as ProjectPreview);
        } catch {
            setMessage('Deze map kon niet worden gelezen.');
        } finally {
            setLoading(false);
        }
    }

    async function pickFolder() {
        setLoading(true);
        setMessage('');
        try {
            const response = await fetch('/projectmapkeuzes/create', { headers: { Accept: 'application/json' } });
            if (!response.ok) throw new Error();
            const folder: string | null = await response.json();
            if (folder === null) return;
            form.setData({ folder, name: form.data.name || folder.split(/[\\/]/).filter(Boolean).at(-1) || '' });
            await discover(folder);
        } catch {
            setMessage('De mapkiezer kon niet worden geopend. Je kunt het pad ook invullen.');
        } finally {
            setLoading(false);
        }
    }

    return (
        <WorkDialog title="Project toevoegen" onClose={onClose}>
            <form
                className="flex flex-col gap-3"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/eigen-projecten', { preserveScroll: true, onSuccess: onClose });
                }}
            >
                <label className="grid gap-1 text-sm">
                    Map
                    <input
                        className={field}
                        required
                        value={form.data.folder}
                        onChange={(event) => {
                            form.setData('folder', event.target.value);
                            setPreview(null);
                        }}
                    />
                </label>
                <div className="flex flex-wrap gap-2">
                    <button type="button" className={action} disabled={loading} onClick={() => void pickFolder()}>
                        Kies map…
                    </button>
                    <button
                        type="button"
                        className={action}
                        disabled={loading || !form.data.folder}
                        onClick={() => void discover(form.data.folder)}
                    >
                        Map bekijken
                    </button>
                </div>
                <label className="grid gap-1 text-sm">
                    Naam
                    <input
                        className={field}
                        required
                        maxLength={100}
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                    />
                </label>
                {preview && (
                    <ul className="rounded-lg border border-line bg-work p-3 text-sm text-muted">
                        <li>{preview.git ? 'Git-repository gevonden' : 'Geen Git-repository gevonden'}</li>
                        <li>{preview.herd.length ? preview.herd.join(', ') : 'Geen Herd-site gevonden'}</li>
                        <li>
                            {preview.sessions.length} Claude-sessies ·{' '}
                            {formatTokens(preview.sessions.reduce((sum, id) => sum + (usage[id]?.total ?? 0), 0))}{' '}
                            tokens
                        </li>
                    </ul>
                )}
                {(message || form.errors.folder || form.errors.name) && (
                    <p role="alert" className="text-sm text-red">
                        {message || form.errors.folder || form.errors.name}
                    </p>
                )}
                <button className={action} disabled={form.processing || loading}>
                    Toevoegen
                </button>
            </form>
        </WorkDialog>
    );
}

export function TaskForm({ onClose, projects, sessions, usage }: Props) {
    const form = useForm({
        title: '',
        project: projects[0] ?? '',
        description: '',
        branch: '',
        sessions: [] as string[],
    });
    return (
        <WorkDialog title="Eigen taak" onClose={onClose}>
            <form
                className="flex flex-col gap-3"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/eigen-taken', { preserveScroll: true, onSuccess: onClose });
                }}
            >
                <label className="grid gap-1 text-sm">
                    Titel
                    <input
                        required
                        className={field}
                        value={form.data.title}
                        onChange={(event) => form.setData('title', event.target.value)}
                    />
                </label>
                <label className="grid gap-1 text-sm">
                    Project
                    <select
                        required
                        className={field}
                        value={form.data.project}
                        onChange={(event) => form.setData('project', event.target.value)}
                    >
                        {projects.map((name) => (
                            <option key={name}>{name}</option>
                        ))}
                    </select>
                </label>
                <label className="grid gap-1 text-sm">
                    Omschrijving
                    <textarea
                        className={field}
                        rows={3}
                        value={form.data.description}
                        onChange={(event) => form.setData('description', event.target.value)}
                    />
                </label>
                <label className="grid gap-1 text-sm">
                    Branch (optioneel)
                    <input
                        className={field}
                        value={form.data.branch}
                        onChange={(event) => form.setData('branch', event.target.value)}
                    />
                </label>
                {sessions.length > 0 && (
                    <fieldset className="max-h-44 overflow-auto rounded-lg border border-line p-2 text-sm">
                        <legend className="px-1">Sessies koppelen</legend>
                        {sessions.map((session) => (
                            <label key={session.id} className="flex items-center gap-2 py-1">
                                <input
                                    type="checkbox"
                                    checked={form.data.sessions.includes(session.id)}
                                    onChange={(event) =>
                                        form.setData(
                                            'sessions',
                                            event.target.checked
                                                ? [...form.data.sessions, session.id]
                                                : form.data.sessions.filter((id) => id !== session.id),
                                        )
                                    }
                                />
                                <span>{session.name}</span>
                                {usage[session.id]?.total > 0 && (
                                    <span className="ml-auto shrink-0 text-muted">
                                        {formatTokens(usage[session.id].total)}
                                    </span>
                                )}
                            </label>
                        ))}
                    </fieldset>
                )}
                {Object.values(form.errors).map((error) => (
                    <p key={error} role="alert" className="text-sm text-red">
                        {error}
                    </p>
                ))}
                {!projects.length && <p className="text-sm text-muted">Voeg eerst een project toe.</p>}
                <button className={action} disabled={form.processing || !projects.length}>
                    Taak maken
                </button>
            </form>
        </WorkDialog>
    );
}
