import { router } from '@inertiajs/react';
import { useEffect } from 'react';

import AppLayout from '@/layouts/AppLayout';

/** Shown while Hexcode reads the Claude Code logs for the first time since it started; reloads until they are read. */
export default function Reading() {
    useEffect(() => {
        const reload = window.setTimeout(() => router.reload(), 3000);
        return () => window.clearTimeout(reload);
    });
    return (
        <AppLayout title="Verbruik" width="normal">
            <div className="flex flex-col items-center gap-3 py-24 text-center">
                <span className="size-8 animate-spin rounded-full border-2 border-line border-t-accent" />
                <h1 className="font-serif text-2xl font-semibold">Logboeken worden ingelezen</h1>
                <p className="text-sm text-muted">
                    Hexcode is net gestart en leest de logboeken van Claude Code. De pagina komt vanzelf.
                </p>
            </div>
        </AppLayout>
    );
}
