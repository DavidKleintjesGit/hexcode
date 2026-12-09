import type { BoardPreference } from '@/types/concept';

/** The board as it opens before anything was remembered, or with what an older version kept in the browser. */
export function legacyPreference(): BoardPreference {
    const stored = typeof window === 'undefined' ? null : window.localStorage;
    let sort = ['kleur', 'prioriteit', 'ticket'];
    try {
        const kept: unknown = JSON.parse(stored?.getItem('hexcode:board-sort') ?? 'null');
        if (Array.isArray(kept)) {
            sort = kept.filter((key): key is string => typeof key === 'string');
        }
    } catch {
        // An unreadable stored order leaves the default one.
    }
    return {
        project: '',
        sort,
        onlyMine: false,
        showArchived: false,
        column: stored?.getItem('hexcode:board-column') ?? '',
    };
}

let pending: number | undefined;

/** Remembers how the board is left on the server, shortly after the last change. */
export function saveBoardPreference(preference: BoardPreference): void {
    window.clearTimeout(pending);
    pending = window.setTimeout(() => {
        void fetch('/api/bordvoorkeuren', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
            body: JSON.stringify({
                project: preference.project,
                sort: preference.sort,
                only_mine: preference.onlyMine,
                show_archived: preference.showArchived,
                column: preference.column,
            }),
        });
    }, 300);
}
