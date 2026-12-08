import { router } from '@inertiajs/react';

import { toast } from '@/toast';

/** Opens a Code session in Claude Desktop. */
export function openSession(sessionId: string, name: string): void {
    toast(`Opent "${name}" in Claude Desktop…`);
    router.post(
        `/geopende-sessies/${encodeURIComponent(sessionId)}`,
        {},
        {
            preserveScroll: true,
            preserveState: true,
            onError: () => toast(`"${name}" kon niet geopend worden`),
        },
    );
}

/** Opens the folder a card's work lies in, in Windows Explorer. */
export function openCardFolder(cardKey: string): void {
    router.post(
        `/geopende-mappen/${encodeURIComponent(cardKey)}`,
        {},
        {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => toast('Map geopend in Verkenner'),
            onError: () => toast('De map kon niet geopend worden'),
        },
    );
}
