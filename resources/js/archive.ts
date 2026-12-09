import { router } from '@inertiajs/react';

import { toast } from '@/toast';

/** Puts a card out of sight on the board, remembering the status it has now. */
export function archiveCard(cardKey: string, onDone?: () => void): void {
    router.post(
        '/gearchiveerde-kaarten',
        { card: cardKey },
        {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => {
                toast(`${cardKey} gearchiveerd`);
                onDone?.();
            },
            onError: () => toast(`${cardKey} kon niet gearchiveerd worden`),
        },
    );
}

/** Brings an archived card back onto the board. */
export function restoreCard(cardKey: string): void {
    router.post(
        '/teruggezette-kaarten',
        { card: cardKey },
        {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => toast(`${cardKey} staat weer op het bord`),
            onError: () => toast(`${cardKey} kon niet teruggezet worden`),
        },
    );
}
