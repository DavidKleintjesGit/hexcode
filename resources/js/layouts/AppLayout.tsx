import { Head, Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useState } from 'react';

import Icon, { type IconName } from '@/components/Icon';
import FetchStatus from '@/components/FetchStatus';
import MagicLayer from '@/components/MagicLayer';
import SearchSpell from '@/components/SearchSpell';
import { WandGradients } from '@/components/WandPicture';
import type { Fetch, UsageSummary } from '@/types/concept';
import { type Family, families, lightLevels, themeVariables, updatePreferences, useTheme } from '@/theme';

/** The main menu; `wide` items sit in the sidebar only, and a narrow screen reaches them at the top right. */
const menu: { href: string; label: string; icon: IconName; wide?: boolean }[] = [
    { href: '/', label: 'Bord', icon: 'board' },
    { href: '/sessies', label: 'Sessies', icon: 'session' },
    { href: '/verbruik', label: 'Verbruik', icon: 'gauge' },
    { href: '/spreukenboek', label: 'Spreukenboek', icon: 'book', wide: true },
    { href: '/opruimen', label: 'Opruimen', icon: 'flame' },
];

const meterTones = {
    green: 'bg-accent',
    gold: 'bg-gradient-to-r from-gold to-[hsl(25_95%_65%)]',
    red: 'bg-red',
    quiet: 'bg-muted',
};

/** The last usage summary, kept across page visits so opening a page does not fetch it again. */
let lastUsageSummary: { summary: UsageSummary; fetchedAt: number } | null = null;

/** The usage summary, fetched at most once every two minutes. */
function useUsageSummary() {
    const [summary, setSummary] = useState<UsageSummary | null>(lastUsageSummary?.summary ?? null);
    useEffect(() => {
        let stopped = false;
        const load = () => {
            if (lastUsageSummary && Date.now() - lastUsageSummary.fetchedAt < 120_000) {
                return;
            }
            fetch('/verbruiksoverzichten', { headers: { Accept: 'application/json' } })
                .then((response) => (response.ok ? response.json() : null))
                .then((body: UsageSummary | null) => {
                    if (!body) return;
                    lastUsageSummary = { summary: body, fetchedAt: Date.now() };
                    if (!stopped) setSummary(body);
                })
                .catch(() => {});
        };
        load();
        const timer = setInterval(load, 30_000);
        return () => {
            stopped = true;
            clearInterval(timer);
        };
    }, []);
    return summary;
}

/** How wide a page may grow on a wide screen. */
const widths = {
    wide: 'max-w-[1680px]',
    normal: 'max-w-[1320px]',
    narrow: 'max-w-[1060px]',
};

export default function AppLayout({
    title,
    width = 'normal',
    children,
}: {
    title: string;
    width?: keyof typeof widths;
    children: ReactNode;
}) {
    const { url, props } = usePage<{ fetch: Fetch; waitingOnYou: number }>();
    const theme = useTheme();
    const [message, setMessage] = useState<string | null>(null);

    useEffect(() => {
        const root = document.documentElement;
        Object.entries(theme.variables).forEach(([name, value]) => root.style.setProperty(name, value));
        root.classList.toggle('fx-off', !theme.preferences.effects);
    }, [theme.variables, theme.preferences.effects]);

    // The tab icon turns gold with a dot while work waits on the user, so a background tab shows it too.
    const waiting = props.waitingOnYou > 0;
    useEffect(() => {
        const ink = waiting ? 'hsl(43 92% 58%)' : `hsl(${families[theme.preferences.family].base} 75% 52%)`;
        const dot = waiting
            ? '<circle cx="18.6" cy="5" r="3.4" fill="hsl(43 92% 58%)" stroke="hsl(230 30% 10%)" stroke-width="1.4"/>'
            : '';
        const sigil = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="2.5 1.5 19 21"><g fill="none" stroke="${ink}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2.5l8.2 4.75v9.5L12 21.5l-8.2-4.75v-9.5z"/><path d="M12 7.5v9M8.1 9.75l7.8 4.5M15.9 9.75l-7.8 4.5"/></g>${dot}</svg>`;
        document
            .querySelector('link[rel="icon"]')
            ?.setAttribute('href', `data:image/svg+xml,${encodeURIComponent(sigil)}`);
    }, [waiting, theme.preferences.family]);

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
    const usage = useUsageSummary();
    const usageWarns = usage !== null && (usage.weekTone === 'gold' || usage.weekTone === 'red');

    return (
        <div className="shell relative min-h-screen bg-bg font-sans text-ink">
            <Head title={title} />
            <div className="fx-aurora" aria-hidden="true" />
            <div className="fx-stars" aria-hidden="true" />
            {theme.preferences.effects && <MagicLayer accent={theme.variables['--accent']} />}
            <SearchSpell />
            <WandGradients />

            <nav
                className="side fixed inset-x-0 bottom-0 z-30 flex items-center justify-around border-t border-line bg-panel/90 px-1 pt-1.5 pb-[max(6px,env(safe-area-inset-bottom))] whitespace-nowrap backdrop-blur-md md:sticky md:inset-x-auto md:top-0 md:bottom-auto md:z-10 md:h-screen md:flex-col md:items-stretch md:justify-start md:gap-1.5 md:overflow-hidden md:border-t-0 md:border-r md:bg-transparent md:px-3 md:py-6 md:backdrop-blur-none"
                aria-label="Hoofdmenu"
            >
                <Link href="/" className="hidden items-center gap-2.5 px-2.5 pb-5 md:flex">
                    <Icon name="hex" size={22} className="shrink-0 text-accent" />
                    <span className="side-label font-serif text-[22px] font-semibold">Hexcode</span>
                </Link>
                {menu.map((item) => {
                    const active = item.href === '/' ? path === '/' : path.startsWith(item.href);
                    return (
                        <Link
                            key={item.href}
                            href={item.href}
                            aria-current={active ? 'page' : undefined}
                            className={`${item.wide ? 'hidden md:flex' : 'flex'} min-w-0 flex-1 flex-col items-center gap-1 rounded-[10px] px-0.5 py-1.5 text-[10.5px] tracking-tight md:flex-none md:tracking-normal md:flex-row md:gap-3 md:py-2.5 md:pr-3 md:pl-[10px] md:text-sm ${active ? 'bg-soft font-semibold text-accent-ink md:shadow-[inset_2px_0_0_var(--accent)]' : 'text-muted hover:bg-soft/40 hover:text-ink'}`}
                        >
                            <span className="relative shrink-0">
                                <Icon
                                    name={item.icon}
                                    size={20}
                                    className={active ? 'drop-shadow-[0_0_6px_var(--accent)]' : ''}
                                />
                                {item.href === '/' && props.waitingOnYou > 0 && (
                                    <span
                                        title={`${props.waitingOnYou} wachten op jou`}
                                        className="absolute -top-1.5 -right-2 grid h-4 min-w-4 place-items-center rounded-full bg-gold px-1 font-mono text-[10px] leading-none font-bold text-on-accent shadow-[0_0_8px_var(--gold)]"
                                    >
                                        {props.waitingOnYou}
                                    </span>
                                )}
                                {item.href === '/verbruik' && usageWarns && (
                                    <span
                                        title={`Week: ${usage.weekLeftLabel}`}
                                        className="absolute -top-1 -right-1.5 size-2 rounded-full bg-gold shadow-[0_0_6px_var(--gold)] md:hidden"
                                    />
                                )}
                            </span>
                            <span className="side-label max-w-full truncate">{item.label}</span>
                        </Link>
                    );
                })}

                <span
                    className="side-mini absolute bottom-[92px] left-0 hidden w-16 place-items-center text-gold md:grid"
                    title={`Licht: ${theme.lightName}`}
                >
                    <Icon name={theme.altitude > 0 ? 'sun' : 'moon'} size={18} />
                </span>
                <div className="side-label mt-auto hidden w-[208px] flex-col gap-2.5 rounded-xl border border-line p-3 md:flex">
                    <Link
                        href="/instellingen"
                        className="flex items-center gap-2 text-sm font-medium hover:text-accent-ink"
                    >
                        <Icon name="settings" size={16} />
                        Instellingen
                        <span className="ml-auto text-xs text-muted">Alles ›</span>
                    </Link>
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
                {usage && !path.startsWith('/verbruik') && (
                    <Link
                        href="/verbruik"
                        title="Verbruik"
                        className="side-label mt-2.5 hidden w-[208px] flex-col gap-1.5 rounded-xl border border-line bg-column px-3 py-2.5 text-[11.5px] text-muted hover:border-accent-line md:flex"
                    >
                        {[
                            {
                                name: 'Week',
                                left: usage.weekLeftLabel,
                                percent: usage.weekPercent,
                                tone: usage.weekTone,
                            },
                            {
                                name: '5 uur',
                                left: usage.fiveHourLeftLabel,
                                percent: usage.fiveHourPercent,
                                tone: usage.fiveHourTone,
                            },
                        ].map((meter) => (
                            <span key={meter.name} className="flex flex-col gap-1">
                                <span className="flex justify-between">
                                    {meter.name}
                                    <b className="font-mono font-semibold text-ink">{meter.left}</b>
                                </span>
                                <span className="block h-[5px] overflow-hidden rounded-full bg-panel">
                                    <i
                                        className={`block h-full ${meterTones[meter.tone]}`}
                                        style={{ width: `${meter.percent ?? 0}%` }}
                                    />
                                </span>
                            </span>
                        ))}
                    </Link>
                )}
                <div className="shrink-0 md:mt-3 md:border-t md:border-line md:pt-3">
                    <FetchStatus fetch={props.fetch} />
                </div>
            </nav>

            <main className="fx-enter relative min-w-0 flex-1 px-4 pt-5 pb-28 md:px-8 md:py-7">
                <div className="absolute top-5 right-4 z-10 flex gap-2 md:hidden">
                    <Link
                        href="/spreukenboek"
                        aria-label="Spreukenboek"
                        className="grid size-8 place-items-center rounded-lg border border-line bg-panel text-muted hover:text-ink"
                    >
                        <Icon name="book" size={17} />
                    </Link>
                    <Link
                        href="/instellingen"
                        aria-label="Instellingen"
                        className="grid size-8 place-items-center rounded-lg border border-line bg-panel text-muted hover:text-ink"
                    >
                        <Icon name="settings" size={17} />
                    </Link>
                </div>
                <div className={`mx-auto w-full ${widths[width]}`}>{children}</div>
            </main>

            {message && (
                <div
                    role="status"
                    className="app-toast fx-rise fixed bottom-24 left-1/2 max-w-[calc(100vw-32px)] md:bottom-6 z-50 -translate-x-1/2 rounded-xl border border-magic-line bg-panel px-4 py-3 text-sm shadow-[var(--glow)]"
                >
                    {message}
                </div>
            )}
        </div>
    );
}
