import { Head, Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useState } from 'react';

import Icon, { type IconName } from '@/components/Icon';
import MagicLayer from '@/components/MagicLayer';
import { type Family, families, lightLevels, themeVariables, updatePreferences, useTheme } from '@/theme';

const menu: { href: string; label: string; icon: IconName }[] = [
    { href: '/', label: 'Bord', icon: 'board' },
    { href: '/sessies', label: 'Sessies', icon: 'session' },
    { href: '/spreukenboek', label: 'Spreukenboek', icon: 'book' },
    { href: '/instellingen', label: 'Instellingen', icon: 'settings' },
];

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const { url } = usePage();
    const theme = useTheme();
    const [message, setMessage] = useState<string | null>(null);

    useEffect(() => {
        const root = document.documentElement;
        Object.entries(theme.variables).forEach(([name, value]) => root.style.setProperty(name, value));
        root.classList.toggle('fx-off', !theme.preferences.effects);
    }, [theme.variables, theme.preferences.effects]);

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
                            className={`flex items-center gap-2.5 rounded-[10px] px-3 py-2.5 text-sm ${active ? 'bg-soft font-semibold text-accent-ink' : 'text-muted hover:text-ink'}`}
                        >
                            <Icon name={item.icon} className="shrink-0" />
                            <span className="side-label">{item.label}</span>
                        </Link>
                    );
                })}

                <span
                    className="side-mini absolute bottom-7 left-0 grid w-16 place-items-center text-gold"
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
