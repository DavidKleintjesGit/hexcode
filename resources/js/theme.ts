import { useSyncExternalStore } from 'react';

import { defaultWand, type WandKey } from '@/wand/designs';

/** Each family's hue for its surfaces and, where it differs, the hue of its light: buttons, links and glow. */
export const families = {
    saffier: { base: 226, accent: 196 },
    blauw: { base: 212, accent: 212 },
    indigo: { base: 238, accent: 238 },
    violet: { base: 265, accent: 265 },
    petrol: { base: 188, accent: 188 },
    smaragd: { base: 158, accent: 158 },
    koper: { base: 24, accent: 24 },
    robijn: { base: 350, accent: 350 },
    pruim: { base: 305, accent: 305 },
} as const;

export type Family = keyof typeof families;

export const lightLevels = ['nacht', 'avond', 'schemer', 'ochtend', 'middag'] as const;

export type LightLevel = (typeof lightLevels)[number];

interface Level {
    dark: boolean;
    bg: number;
    column: number;
    panel: number;
    card: number;
    line: number;
    scrim: number;
    saturation: number;
    stars: number;
}

const levels: Record<LightLevel, Level> = {
    nacht: { dark: true, bg: 7, column: 9, panel: 11, card: 14, line: 22, scrim: 4, saturation: 38, stars: 0.5 },
    avond: { dark: true, bg: 12, column: 15, panel: 17, card: 21, line: 29, scrim: 8, saturation: 30, stars: 0.35 },
    schemer: { dark: true, bg: 19, column: 23, panel: 25, card: 29, line: 38, scrim: 14, saturation: 22, stars: 0.25 },
    ochtend: { dark: false, bg: 91, column: 86, panel: 97, card: 99, line: 79, scrim: 78, saturation: 40, stars: 0 },
    middag: { dark: false, bg: 96.5, column: 92, panel: 100, card: 100, line: 85, scrim: 82, saturation: 35, stars: 0 },
};

const hsl = (hue: number, saturation: number, lightness: number, alpha = 1): string =>
    alpha === 1 ? `hsl(${hue} ${saturation}% ${lightness}%)` : `hsl(${hue} ${saturation}% ${lightness}% / ${alpha})`;

const luminance = (hue: number, saturation: number, lightness: number): number => {
    const k = (n: number) => (n + hue / 30) % 12;
    const a = (saturation / 100) * Math.min(lightness / 100, 1 - lightness / 100);
    const [red, green, blue] = [0, 8, 4]
        .map((n) => lightness / 100 - a * Math.max(-1, Math.min(k(n) - 3, Math.min(9 - k(n), 1))))
        .map((channel) => (channel <= 0.03928 ? channel / 12.92 : Math.pow((channel + 0.055) / 1.055, 2.4)));
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
};

type Colour = [hue: number, saturation: number, lightness: number];

const contrast = (first: Colour, second: Colour): number => {
    const [high, low] = [luminance(...first), luminance(...second)].sort((x, y) => y - x);
    return (high + 0.05) / (low + 0.05);
};

/** Moves a colour's lightness away from its backgrounds until it reads at 4.6:1 against all of them. */
const legible = (colour: Colour, backgrounds: Colour[], lighter: boolean): string => {
    let [hue, saturation, lightness] = colour;
    while (
        lightness > 2 &&
        lightness < 98 &&
        backgrounds.some((background) => contrast([hue, saturation, lightness], background) < 4.6)
    ) {
        lightness += lighter ? 2 : -2;
    }
    return hsl(hue, saturation, lightness);
};

const blend = (from: Level, to: Level, share: number): Level => {
    const mix = (key: keyof Omit<Level, 'dark'>) => from[key] + (to[key] - from[key]) * share;
    return {
        dark: from.dark,
        bg: mix('bg'),
        column: mix('column'),
        panel: mix('panel'),
        card: mix('card'),
        line: mix('line'),
        scrim: mix('scrim'),
        saturation: mix('saturation'),
        stars: mix('stars'),
    };
};

/** The theme's CSS variables for a family at a point on the light scale (0 = nacht, 4 = middag). */
export function themeVariables(family: Family, light: number): Record<string, string> {
    const { base: hue, accent } = families[family];
    const position = Math.max(0, Math.min(4, light));
    const lower = position < 3 ? Math.min(Math.floor(position), 2) : 3;
    const upper = position < 3 ? Math.min(lower + 1, 2) : 4;
    const level = blend(
        levels[lightLevels[lower]],
        levels[lightLevels[upper]],
        upper === lower ? 0 : (position - lower) / (upper - lower),
    );
    const s = level.saturation;
    const grounds: Colour[] = [
        [hue, s, level.card],
        [hue, s, level.panel],
        [hue, s, level.column],
    ];
    const ink = (colour: Colour) => legible(colour, grounds, level.dark);
    const base = {
        '--bg': hsl(hue, s, level.bg),
        '--column': hsl(hue, s, level.column),
        '--panel': hsl(hue, s, level.panel),
        '--card': hsl(hue, s, level.card),
        '--work': hsl(hue, s, level.dark ? level.bg + 1.5 : level.bg),
        '--scrim': hsl(hue, s, level.scrim, 0.7),
        '--line': hsl(hue, s, level.line),
        '--star': `hsl(0 0% 100% / ${level.stars})`,
    };
    if (level.dark) {
        return {
            ...base,
            '--ink': ink([hue, 45, 96]),
            '--muted': ink([hue, 22, 78]),
            '--accent': hsl(accent, 90, 74),
            '--on-accent': hsl(accent, 60, 12),
            '--accent-ink': ink([accent, 100, 84]),
            '--accent-line': hsl(accent, 90, 74, 0.45),
            '--soft': hsl(accent, 90, 74, 0.14),
            '--aurora-1': hsl(accent, 90, 60, 0.2),
            '--aurora-2': hsl(hue + 30, 80, 60, 0.14),
            '--aurora-3': hsl(43, 88, 62, 0.08),
            '--gold': ink([43, 88, 70]),
            '--gold-soft': hsl(43, 88, 70, 0.16),
            '--magic-line': hsl(43, 88, 70, 0.55),
            '--red': ink([4, 100, 77]),
            '--green': ink([152, 62, 69]),
            '--green-soft': hsl(152, 62, 69, 0.16),
            '--blue': ink([215, 100, 79]),
            '--orange': ink([24, 100, 72]),
            '--slate': ink([215, 30, 72]),
            '--glow': '0 0 26px hsl(43 88% 70% / 0.2)',
            '--card-shadow': 'none',
        };
    }
    return {
        ...base,
        '--ink': ink([hue, 40, 10]),
        '--muted': ink([hue, 18, 31]),
        '--accent': legible([accent, 68, 46], [[0, 0, 100]], false),
        '--on-accent': 'hsl(0 0% 100%)',
        '--accent-ink': ink([accent, 72, 38]),
        '--accent-line': hsl(accent, 68, 46, 0.4),
        '--soft': hsl(accent, 68, 46, 0.1),
        '--aurora-1': hsl(accent, 80, 60, 0.14),
        '--aurora-2': hsl(hue + 30, 70, 65, 0.1),
        '--aurora-3': hsl(43, 90, 60, 0.1),
        '--gold': ink([38, 100, 25]),
        '--gold-soft': hsl(38, 100, 30, 0.13),
        '--magic-line': hsl(40, 100, 35, 0.6),
        '--red': ink([4, 70, 42]),
        '--green': ink([152, 63, 25]),
        '--green-soft': hsl(152, 63, 25, 0.12),
        '--blue': ink([218, 69, 39]),
        '--orange': ink([22, 90, 40]),
        '--slate': ink([215, 25, 42]),
        '--glow': '0 6px 24px hsl(40 100% 35% / 0.18)',
        '--card-shadow': `0 1px 2px ${hsl(hue, 40, 10, 0.08)}`,
    };
}

const radians = Math.PI / 180;

/** The sun's altitude in degrees above the horizon at a moment and place. */
export function sunAltitude(moment: Date, latitude: number, longitude: number): number {
    const days = moment.getTime() / 86400000 + 2440587.5 - 2451545;
    const anomaly = (357.529 + 0.98560028 * days) * radians;
    const meanLongitude = 280.459 + 0.98564736 * days;
    const eclipticLongitude = (meanLongitude + 1.915 * Math.sin(anomaly) + 0.02 * Math.sin(2 * anomaly)) * radians;
    const obliquity = (23.439 - 0.00000036 * days) * radians;
    const rightAscension = Math.atan2(Math.cos(obliquity) * Math.sin(eclipticLongitude), Math.cos(eclipticLongitude));
    const declination = Math.asin(Math.sin(obliquity) * Math.sin(eclipticLongitude));
    const siderealDegrees = (18.697374558 + 24.06570982441908 * days) * 15 + longitude;
    const hourAngle = siderealDegrees * radians - rightAscension;
    const altitude = Math.asin(
        Math.sin(latitude * radians) * Math.sin(declination) +
            Math.cos(latitude * radians) * Math.cos(declination) * Math.cos(hourAngle),
    );
    return altitude / radians;
}

/** Places a sun altitude on the light scale: dark levels below the horizon, light levels above it. */
export function lightFromAltitude(altitude: number): number {
    if (altitude <= -12) {
        return 0;
    }
    if (altitude < 0) {
        return ((altitude + 12) / 12) * 2;
    }
    return 3 + Math.min(altitude, 30) / 30;
}

export interface Preferences {
    family: Family;
    light: 'zon' | LightLevel;
    effects: boolean;
    previewHour: number | null;
    wand: WandKey;
}

const storageKey = 'hexcode.preferences';
const netherlands = { latitude: 52.1, longitude: 5.1 };
const fallback: Preferences = { family: 'saffier', light: 'zon', effects: true, previewHour: null, wand: defaultWand };

let preferences: Preferences = fallback;
let minute = Date.now();
const listeners = new Set<() => void>();

if (typeof window !== 'undefined') {
    try {
        preferences = {
            ...fallback,
            ...(JSON.parse(localStorage.getItem(storageKey) ?? '{}') as Partial<Preferences>),
        };
    } catch {
        preferences = fallback;
    }
    setInterval(() => {
        minute = Date.now();
        listeners.forEach((listener) => listener());
    }, 60000);
}

export function updatePreferences(change: Partial<Preferences>): void {
    preferences = { ...preferences, ...change };
    localStorage.setItem(storageKey, JSON.stringify(preferences));
    listeners.forEach((listener) => listener());
}

const subscribe = (listener: () => void) => {
    listeners.add(listener);
    return () => listeners.delete(listener);
};

let snapshot = { preferences, minute };

const read = () => {
    if (snapshot.preferences !== preferences || snapshot.minute !== minute) {
        snapshot = { preferences, minute };
    }
    return snapshot;
};

/** The moment the light is based on: now, or the hour picked to preview. */
function lightMoment(previewHour: number | null, now: number): Date {
    const moment = new Date(now);
    if (previewHour !== null) {
        moment.setHours(Math.floor(previewHour), Math.round((previewHour % 1) * 60), 0, 0);
    }
    return moment;
}

export function useTheme() {
    const current = useSyncExternalStore(subscribe, read, () => snapshot);
    const altitude = sunAltitude(
        lightMoment(current.preferences.previewHour, current.minute),
        netherlands.latitude,
        netherlands.longitude,
    );
    const light =
        current.preferences.light === 'zon'
            ? lightFromAltitude(altitude)
            : lightLevels.indexOf(current.preferences.light);
    const nearest = lightLevels[Math.round(light)];
    return {
        preferences: current.preferences,
        light,
        lightName: nearest.charAt(0).toUpperCase() + nearest.slice(1),
        altitude,
        variables: themeVariables(current.preferences.family, light),
    };
}
