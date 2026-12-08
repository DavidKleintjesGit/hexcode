import { Head, Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useState } from 'react';

import Icon, { type IconName } from '@/components/Icon';
import FetchStatus from '@/components/FetchStatus';
import MagicLayer from '@/components/MagicLayer';
import type { Fetch } from '@/types/concept';
import { type Family, families, lightLevels, themeVariables, updatePreferences, useTheme } from '@/theme';

const menu: { href: string; label: string; icon: IconName }[] = [
    { href: '/', label: 'Bord', icon: 'board' },
    { href: '/sessies', label: 'Sessies', icon: 'session' },
    { href: '/spreukenboek', label: 'Spreukenboek', icon: 'book' },
    { href: '/instellingen', label: 'Instellingen', icon: 'settings' },
];

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const { url, props } = usePage<{ fetch: Fetch }>();
    const theme = useTheme();
    const [message, setMessage] = useState<string | null>(null);

    useEffect(() => {
        const root = document.documentElement;
        Object.entries(theme.variables).forEach(([name, value]) => root.style.setProperty(name, value));
        root.classList.toggle('fx-off', !theme.preferences.effects);

        const ink = `hsl(${families[theme.preferences.family].base} 75% 52%)`;
        const sigil = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="2.5 1.5 19 21"><g fill="none" stroke="${ink}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2.5l8.2 4.75v9.5L12 21.5l-8.2-4.75v-9.5z"/><path d="M12 7.5v9M8.1 9.75l7.8 4.5M15.9 9.75l-7.8 4.5"/></g></svg>`;
        document
            .querySelector('link[rel="icon"]')
            ?.setAttribute('href', `data:image/svg+xml,${encodeURIComponent(sigil)}`);
    }, [theme.variables, theme.preferences.effects, theme.preferences.family]);

    useEffect(() => {
        let timer: ReturnType<typeof setTimeout> | undefined;
        const show = (event: Event) => {
            setMessage((event as CustomEvent<string>).detail);
            clearTimeout(timer);
            timer = setTimeout(() => setMessage(null), 2600);
        };
        window.addEventListener('hexcode:toast', show);
        return () => window.removeEventListener('hexcode:toast', show);
    }, []);

    const path = url.split('?')[0];

    return (
        <div className="shell relative min-h-screen bg-bg font-sans text-ink">
            <Head title={title} />
            <div className="fx-aurora" aria-hidden="true" />
            <div className="fx-stars" aria-hidden="true" />
            {theme.preferences.effects && <MagicLayer accent={theme.variables['--accent']} />}

            <nav
                className="side sticky top-0 z-10 flex h-screen flex-col gap-1.5 overflow-hidden border-r border-line px-3 py-6 whitespace-nowrap"
                aria-label="Hoofdmenu"
            >
                <Link href="/" className="flex items-center gap-2.5 px-2.5 pb-5">
                    <Icon name="hex" size={22} className="shrink-0 text-accent" />
                    <span className="side-label font-serif text-[22px] font-semibold">Hexcode</span>
                </Link>
                {menu.map((item) => {
                    const active = item.href === '/' ? path === '/' : path.startsWith(item.href);
                    return (
                        <Link
                            key={item.href}
                            href={item.href}
                            className={`flex items-center gap-3 rounded-[10px] py-2.5 pr-3 pl-[10px] text-sm ${active ? 'bg-soft font-semibold text-accent-ink shadow-[inset_2px_0_0_var(--accent)]' : 'text-muted hover:bg-soft/40 hover:text-ink'}`}
                        >
                            <Icon
                                name={item.icon}
                                size={20}
                                className={`shrink-0 ${active ? 'drop-shadow-[0_0_6px_var(--accent)]' : ''}`}
                            />
                            <span className="side-label">{item.label}</span>
                        </Link>
                    );
                })}

                <span
                    className="side-mini absolute bottom-[92px] left-0 grid w-16 place-items-center text-gold"
                    title={`Licht: ${theme.lightName}`}
                >
                    <Icon name={theme.altitude > 0 ? 'sun' : 'moon'} size={18} />
                </span>
                <div className="side-label mt-auto flex w-[208px] flex-col gap-2.5 rounded-xl border border-line p-3">
                    <span className="text-xs font-semibold tracking-wider text-muted uppercase">Kleur</span>
                    <div className="grid grid-cols-5 gap-1.5">
                        {(Object.keys(families) as Family[]).map((family) => {
                            const sample = themeVariables(family, theme.light);
                            return (
                                <button
                                    key={family}
                                    type="button"
                                    title={family}
                                    aria-label={`Kleur ${family}`}
                                    aria-pressed={theme.preferences.family === family}
                                    onClick={() => updatePreferences({ family })}
                                    className={`h-6 rounded-md border-2 ${theme.preferences.family === family ? 'border-gold' : 'border-line'}`}
                                    style={{
                                        background: `linear-gradient(135deg, ${sample['--bg']} 50%, ${sample['--accent']} 50%)`,
                                    }}
                                />
                            );
                        })}
                    </div>
                    <span className="text-xs font-semibold tracking-wider text-muted uppercase">
                        {theme.preferences.light === 'zon' ? 'Licht volgt de zon' : 'Vast licht'}
                    </span>
                    <div className="flex items-center gap-1" aria-label={`Licht: ${theme.lightName}`}>
                        {lightLevels.map((level, index) => (
                            <span
                                key={level}
                                title={level}
                                className="h-2 flex-1 rounded-full"
                                style={{
                                    background: themeVariables(theme.preferences.family, index)['--bg'],
                                    outline: `2px solid ${Math.round(theme.light) === index ? 'var(--gold)' : 'var(--line)'}`,
                                    outlineOffset: 1,
                                }}
                            />
                        ))}
                    </div>
                    <span className="flex items-center gap-1.5 text-[12.5px]">
                        <Icon name={theme.altitude > 0 ? 'sun' : 'moon'} size={14} className="text-gold" />
                        Nu: {theme.lightName}
                    </span>
                </div>
                <div className="mt-3 border-t border-line pt-3">
                    <FetchStatus fetch={props.fetch} />
                </div>
            </nav>

            <main className="fx-enter relative min-w-0 flex-1 px-8 py-7">{children}</main>

            {message && (
                <div
                    role="status"
                    className="fx-rise fixed bottom-6 left-1/2 z-50 -translate-x-1/2 rounded-xl border border-magic-line bg-panel px-4 py-3 text-sm shadow-[var(--glow)]"
                >
                    {message}
                </div>
            )}
        </div>
    );
}
