import type { IconName } from '@/components/Icon';
export type Tone = 'quiet' | 'gold' | 'blue' | 'green' | 'red' | 'magic' | 'waiting' | 'ready' | 'conflict';

export interface Copy {
    folder: string;
    isMain: boolean;
    /** The address Herd serves the working copy at; null when it has no site yet. */
    siteUrl: string | null;
}

export interface Check {
    label: string;
    tone: Tone;
    action: string;
    href: string | null;
    claude: ClaudeLaunch | null;
}

export type CardTask =
    | 'summon'
    | 'work'
    | 'commit'
    | 'push'
    | 'rebase'
    | 'create_pull_request'
    | 'process_review'
    | 'merge'
    | 'clean_up'
    | 'review'
    | 'fix_build'
    | 'resolve_comments';

/** A prepared prompt for a new Claude Desktop session, and the card's work it is for. */
export interface ClaudeLaunch {
    prompt: string;
    task: CardTask | null;
}

export interface Next {
    label: string;
    tone: Tone;
    mine: boolean;
    claude: ClaudeLaunch | null;
}

export interface Card {
    key: string;
    /** The card's place when the board is sorted by colour; lower is more pressing. */
    urgency: number;
    project: string;
    title: string;
    status: string;
    tone: Tone;
    branch: string;
    target: string;
    copy: Copy | null;
    checks: Check[];
    description: string;
    next: Next | null;
    ticketUrl: string | null;
    pullRequestUrl: string | null;
    claude: ClaudeLaunch;
    summon: ClaudeLaunch | null;
    cleanUp: ClaudeLaunch | null;
    review: ClaudeLaunch | null;
    session: string | null;
    sessionId: string | null;
    sessionAge: string | null;
    /** Set when the card is archived; `changed` when its status moved since. */
    archive: { changed: boolean; label: string } | null;
    /** Problems besides the status, the user's own first, at most three. */
    signals: Signal[];
}

export interface LooseCopy {
    project: string;
    name: string;
    branch: string;
    folder: string;
    status: string;
    tone: Tone;
    cleanUp: ClaudeLaunch;
}

export interface Column {
    name: string;
    tone: Tone;
    empty: string;
    cards: Card[];
}

export interface Session {
    id: string;
    name: string;
    project: string;
    branch: string;
    running: boolean;
    turns: number;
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

export interface FoundCard {
    key: string;
    title: string;
    project: string;
    status: string;
    tone: Tone;
}

export interface FoundSession {
    id: string;
    name: string;
    project: string;
    age: string;
}

export interface FoundSpell {
    name: string;
    path: string;
    scope: string;
    kind: string;
}

export interface SearchIndex {
    cards: FoundCard[];
    sessions: FoundSession[];
    spells: FoundSpell[];
}

/** A problem on a card besides its status, shown as a small mark at the bottom of the card. */
export interface Signal {
    icon: IconName;
    text: string;
    label: string;
    tone: 'gold' | 'quiet';
    url: string | null;
}
