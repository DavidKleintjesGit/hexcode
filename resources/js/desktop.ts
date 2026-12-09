import { router } from '@inertiajs/react';

import { toast } from '@/toast';

/** Copies a prompt for Claude, also where the page is not served over https. */
export async function copyPrompt(prompt: string): Promise<void> {
    if (navigator.clipboard) {
        await navigator.clipboard.writeText(prompt);
        return;
    }
    const field = document.createElement('textarea');
    field.value = prompt;
    document.body.append(field);
    field.select();
    document.execCommand('copy');
    field.remove();
}

/** Opens a Code session in Claude Desktop with the prompt on the clipboard, ready to paste. */
export async function continueSession(sessionId: string, name: string, prompt: string): Promise<void> {
    await copyPrompt(prompt);
    openSession(sessionId, name, `Opdracht gekopieerd: plak hem met Ctrl+V in "${name}" en druk op Enter`);
}

/** Opens a Code session in Claude Desktop. */
export function openSession(sessionId: string, name: string, message = `Opent "${name}" in Claude Desktop…`): void {
    toast(message);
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

/** Starts a new Claude Desktop session for a card's work, with its prompt filled in. */
export function startClaude(cardKey: string, task: string): void {
    toast(`De opdracht voor ${cardKey} staat klaar in Claude: druk daar op Enter om te starten`);
    router.post(
        '/gestarte-sessies',
        { card: cardKey, task },
        {
            preserveScroll: true,
            preserveState: true,
            onError: () => toast('Claude kon niet gestart worden'),
        },
    );
}

/** Starts a new Claude Desktop session that cleans up a loose working copy. */
export function cleanUpLooseCopy(project: string, name: string): void {
    toast(`De opruimopdracht voor ${name} staat klaar in Claude: druk daar op Enter om te starten`);
    router.post(
        '/opgeruimde-kopieen',
        { project, name },
        {
            preserveScroll: true,
            preserveState: true,
            onError: () => toast('Claude kon niet gestart worden'),
        },
    );
}

/** Opens the folder a card's work lies in, in GitKraken: its own tab, made when it has none. */
export function openInGitKraken(cardKey: string): void {
    router.post(
        `/gitkraken-openingen/${encodeURIComponent(cardKey)}`,
        {},
        {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => toast(`${cardKey} opent in GitKraken`),
            onError: () => toast('GitKraken kon niet geopend worden'),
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
