import { router } from '@inertiajs/react';

import { toast } from '@/toast';

/** Lets Herd serve a card's working copy, then opens the new site in a new tab. */
export async function makeSite(cardKey: string): Promise<void> {
    const opened = window.open('', '_blank');
    toast(`Herd koppelt de werkkopie van ${cardKey}…`);
    const token = decodeURIComponent(document.cookie.match(/XSRF-TOKEN=([^;]+)/)?.[1] ?? '');
    const response = await fetch('/gemaakte-sites', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json', 'X-XSRF-TOKEN': token },
        body: JSON.stringify({ card: cardKey }),
    });
    if (!response.ok) {
        opened?.close();
        toast(`Herd kon geen site maken voor ${cardKey}`);
        return;
    }
    const site: { url: string } = await response.json();
    if (opened) {
        opened.location.href = site.url;
    } else {
        window.open(site.url, '_blank');
    }
    toast(`Geopend: ${site.url}`);
    router.reload();
}
