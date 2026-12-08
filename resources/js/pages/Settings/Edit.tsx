import Icon from '@/components/Icon';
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

export default function Edit() {
    const theme = useTheme();
    const { preferences } = theme;
    const hour = preferences.previewHour ?? new Date().getHours() + new Date().getMinutes() / 60;

    return (
        <AppLayout title="Instellingen" width="narrow">
            <div className="grid gap-6 xl:grid-cols-2">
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
            </div>
        </AppLayout>
    );
}
