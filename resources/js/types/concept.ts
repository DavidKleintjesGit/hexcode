export type Tone = 'quiet' | 'gold' | 'blue' | 'green' | 'red' | 'magic' | 'waiting' | 'ready' | 'conflict';

export interface Copy {
    folder: string;
    site: string;
    ready: string;
    session: string;
    sessionAge: string;
    rulesBehind: number;
}

export interface Check {
    label: string;
    tone: Tone;
    action: string;
}

export interface Next {
    label: string;
    tone: Tone;
    mine: boolean;
    href: string | null;
}

export interface Card {
    key: string;
    project: string;
    title: string;
    status: string;
    tone: Tone;
    behind: number | null;
    branch: string;
    target: string;
    copy: Copy | null;
    checks: Check[];
    description: string;
    next: Next | null;
}

export interface Column {
    name: string;
    tone: Tone;
    cards: Card[];
}

export interface Session {
    name: string;
    project: string;
    branch: string;
    running: boolean;
    messages: number;
    age: string;
}

export interface Spell {
    name: string;
    path: string;
    content: string;
}

export interface Scope {
    name: string;
    path: string;
    rules: Spell[];
    skills: Spell[];
}

export interface Summon {
    key: string;
    project: string;
    title: string;
    branch: string;
    site: string;
    steps: string[];
}

export interface Dismissal {
    key: string;
    project: string;
    title: string;
    branch: string;
    folder: string;
    steps: string[];
}

export interface Source {
    name: string;
    connected: boolean;
}

export interface Fetch {
    updated: string;
    everySeconds: number;
    sources: Source[];
}
