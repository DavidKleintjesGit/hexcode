import Icon from '@/components/Icon';
import WandPicture from '@/components/WandPicture';
import AppLayout from '@/layouts/AppLayout';
import {
    type Family,
    type LightLevel,
    families,
    lightLevels,
    themeVariables,
    updatePreferences,
    useTheme,
} from '@/theme';
import { wandDesign, wandDesigns, wandKeys } from '@/wand/designs';

export default function Edit() {
    const theme = useTheme();
    const { preferences } = theme;
    const wand = wandDesign(preferences.wand);
    const hour = preferences.previewHour ?? new Date().getHours() + new Date().getMinutes() / 60;

    return (
        <AppLayout title="Instellingen" width="narrow">
            <div className="grid grid-cols-[minmax(0,1fr)] gap-6 xl:grid-cols-2">
                <div className="flex flex-col gap-1 xl:col-span-2">
                    <h1 className="font-serif text-3xl font-semibold">Instellingen</h1>
                    <span className="text-sm text-muted">Kies een kleur; het licht volgt de zon, of zet het vast.</span>
                </div>

                <section className="flex flex-col gap-4 rounded-2xl border border-line bg-panel p-5 xl:col-span-2">
                    <h2 className="text-[15px] font-semibold">Kleur</h2>
                    <div className="grid grid-cols-[repeat(auto-fill,minmax(140px,1fr))] gap-3">
                        {(Object.keys(families) as Family[]).map((family) => {
                            const sample = themeVariables(family, theme.light);
                            const active = preferences.family === family;
                            return (
                                <button
                                    key={family}
                                    type="button"
                                    aria-pressed={active}
                                    onClick={() => updatePreferences({ family })}
                                    className={`flex flex-col gap-2 rounded-xl border-2 p-3 text-left ${active ? 'border-gold' : 'border-line'}`}
                                    style={{ background: sample['--bg'], color: sample['--ink'] }}
                                >
                                    <span className="flex gap-1.5">
                                        {['--card', '--accent', '--gold'].map((name) => (
                                            <span
                                                key={name}
                                                className="size-6 rounded-md"
                                                style={{ background: sample[name] }}
                                            />
                                        ))}
                                    </span>
                                    <span className="text-sm font-semibold capitalize">{family}</span>
                                </button>
                            );
                        })}
                    </div>
                </section>

                <section className="flex flex-col gap-4 rounded-2xl border border-line bg-panel p-5">
                    <div className="flex items-center gap-2">
                        <Icon name={theme.altitude > 0 ? 'sun' : 'moon'} className="text-gold" />
                        <h2 className="flex-1 text-[15px] font-semibold">Licht</h2>
                        <span className="text-[13px] text-muted">
                            Nu: {theme.lightName} · zon {Math.round(theme.altitude)}° boven de horizon
                        </span>
                    </div>
                    <div className="flex flex-wrap gap-2">
                        {(['zon', ...lightLevels] as const).map((option: 'zon' | LightLevel) => (
                            <button
                                key={option}
                                type="button"
                                aria-pressed={preferences.light === option}
                                onClick={() => updatePreferences({ light: option })}
                                className={`h-10 rounded-[10px] border px-4 text-sm font-medium capitalize ${preferences.light === option ? 'border-accent bg-accent text-on-accent' : 'border-line'}`}
                            >
                                {option === 'zon' ? 'Volg de zon' : option}
                            </button>
                        ))}
                    </div>
                    {preferences.light === 'zon' && (
                        <div className="flex flex-col gap-2 rounded-xl bg-work p-4">
                            <label htmlFor="preview-hour" className="flex items-center justify-between text-[13.5px]">
                                <span>Bekijk een ander tijdstip</span>
                                <span className="font-mono">
                                    {String(Math.floor(hour)).padStart(2, '0')}:
                                    {String(Math.round((hour % 1) * 60)).padStart(2, '0')}
                                </span>
                            </label>
                            <input
                                id="preview-hour"
                                type="range"
                                min={0}
                                max={23.75}
                                step={0.25}
                                value={hour}
                                onChange={(event) => updatePreferences({ previewHour: Number(event.target.value) })}
                                className="accent-[var(--accent)]"
                            />
                            {preferences.previewHour !== null && (
                                <button
                                    type="button"
                                    onClick={() => updatePreferences({ previewHour: null })}
                                    className="self-start text-[13px] font-medium text-accent-ink"
                                >
                                    Terug naar nu
                                </button>
                            )}
                        </div>
                    )}
                </section>

                <section className="flex items-start gap-4 self-start rounded-2xl border border-line bg-panel p-5">
                    <div className="flex flex-1 flex-col gap-1">
                        <h2 className="text-[15px] font-semibold">Effecten</h2>
                        <span className="text-[13.5px] text-muted">
                            Sterrenhemel, glinsterende randen en fonkelingen.
                        </span>
                    </div>
                    <button
                        type="button"
                        role="switch"
                        aria-checked={preferences.effects}
                        onClick={() => updatePreferences({ effects: !preferences.effects })}
                        className={`relative h-6 w-11 rounded-full ${preferences.effects ? 'bg-accent' : 'bg-line'}`}
                    >
                        <span
                            className={`absolute top-1 size-4 rounded-full bg-panel transition-all ${preferences.effects ? 'left-6' : 'left-1'}`}
                        />
                        <span className="sr-only">Effecten</span>
                    </button>
                </section>

                <section
                    id="toverstok"
                    className="flex scroll-mt-6 flex-col gap-4 rounded-2xl border bg-panel p-5 xl:col-span-2"
                    style={{ borderColor: `color-mix(in srgb, ${wand.accent} 45%, var(--line))` }}
                >
                    <div className="flex flex-wrap items-baseline justify-between gap-2">
                        <h2 className="text-[15px] font-semibold">Toverstok</h2>
                        <span className="text-[13px] text-muted">Alt+W pakt hem op</span>
                    </div>
                    <div className="rounded-xl border border-line bg-[radial-gradient(ellipse_at_50%_40%,#232c3b,#0f141c_70%)] px-[5%] py-4">
                        <WandPicture design={wand} pose="lying" className="block max-h-[150px] w-full" />
                    </div>
                    <div className="flex flex-col">
                        <span className="text-base font-semibold">{wand.name}</span>
                        <span className="text-[13.5px] text-muted">{wand.description}</span>
                    </div>
                    <div className="flex snap-x snap-mandatory gap-2.5 overflow-x-auto pb-1.5">
                        {wandKeys.map((key) => (
                            <button
                                key={key}
                                type="button"
                                aria-pressed={preferences.wand === key}
                                onClick={() => updatePreferences({ wand: key })}
                                className="flex w-[104px] shrink-0 snap-start flex-col items-center gap-1 rounded-xl border border-line bg-card p-2 text-center text-xs"
                                style={
                                    preferences.wand === key
                                        ? {
                                              borderColor: wandDesigns[key].accent,
                                              boxShadow: `inset 0 0 0 1px ${wandDesigns[key].accent}`,
                                          }
                                        : undefined
                                }
                            >
                                <WandPicture design={wandDesigns[key]} pose="tile" className="size-[84px]" />
                                {wandDesigns[key].name}
                            </button>
                        ))}
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}
