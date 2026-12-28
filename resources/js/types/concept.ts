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
    /** The page the step is taken on, for a step outside Claude. */
    url: string | null;
}

export interface Card {
    key: string;
    /** The card's place when the board is sorted by colour; lower is more pressing. */
    urgency: number;
    /** The project's own folder, where the branch is checked out when the card has no working copy. */
    projectFolder: string | null;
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
    /** Whether the card offers a summoning: nothing of its work is on disk yet. */
    summon: boolean;
    /** Whether a working copy can be summoned at all, from the card's panel. */
    canSummon: boolean;
    /** The Jira priority, from 5 (highest) down to 1 (lowest). */
    priority: { level: number; label: string } | null;
    cleanUp: ClaudeLaunch | null;
    review: ClaudeLaunch | null;
    session: string | null;
    sessionId: string | null;
    sessionAge: string | null;
    /** Set when the card is archived; `changed` when its status moved since. */
    archive: { changed: boolean; label: string } | null;
    /** Problems besides the status, the user's own first, at most three. */
    signals: Signal[];
    /** What blocks the pull request, when more than one thing does; mirrors `ProblemView`. */
    problems: { source: string; label: string; url: string | null }[];
}

/** A database of no working copy and no card on the board. */
export interface LooseDatabase {
    /** The database with its server, as `host:port/name`. */
    key: string;
    name: string;
    server: string;
    megabytes: number;
    /** Whether it is a test database rather than one named with a ticket's code. */
    test: boolean;
    /** Whether it is chosen when the board opens. */
    chosen: boolean;
}

export interface LooseCopy {
    project: string;
    name: string;
    branch: string;
    folder: string;
    status: string;
    tone: Tone;
    cleanUpUrl: string;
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

export type SummonKind = 'copy' | 'branch';

/** The summon page of a card: what can be brought to disk, and the pieces its prompt is built from. */
export interface Summon {
    key: string;
    project: string;
    title: string;
    branch: string;
    fromPullRequest: boolean;
    branchExists: boolean;
    site: string;
    copyHeading: string;
    branchPrompt: string;
    context: string[];
    options: { option: string; group: string; label: string; instruction: string }[];
    sessionId: string | null;
    session: string | null;
}

/** The clean-up page of a card: everything of its work that was found, with what removing it would cost. */
export interface Dismissal {
    key: string;
    project: string;
    title: string;
    heading: string;
    closing: string;
    context: string[];
    items: {
        item: string;
        label: string;
        name: string;
        warning: string;
        tone: string;
        chosen: boolean;
        instruction: string;
    }[];
    sessionId: string | null;
    session: string | null;
    found: string;
    nothingFound: string;
    looseCopy: string | null;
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
    tone: 'gold' | 'quiet' | 'invite' | 'invite-stale';
    url: string | null;
    task: CardTask | null;
}

/** How the user last left the board: project filter, toggles, sort keys and narrow-screen column. */
export interface BoardPreference {
    project: string;
    sort: string[];
    onlyMine: boolean;
    showArchived: boolean;
    column: string;
}
export interface TokenCounts {
    inputTokens: number;
    outputTokens: number;
    cacheCreationInputTokens: number;
    cacheReadInputTokens: number;
}

export interface SessionUsage {
    total: number;
    week: number;
    models: Record<string, TokenCounts>;
}

export interface PersonalTask {
    code: string;
    project: string;
    title: string;
    description: string | null;
    branch: string | null;
}

const tokenFormat = new Intl.NumberFormat('nl-NL', { notation: 'compact', maximumFractionDigits: 1 });

export function formatTokens(count: number) {
    return tokenFormat.format(count);
}

export type UsageTone = 'green' | 'gold' | 'red' | 'quiet';

export interface UsageSegment {
    name: string;
    width: number;
    tone: number;
}

export interface UsageMeter {
    name: string;
    leftLabel: string;
    leftSuffix: string;
    reachLabel: string | null;
    usedLabel: string;
    resetLabel: string;
    percent: number | null;
    segments: UsageSegment[];
    paceLabel: string;
    tone: UsageTone;
}

/** One line of a list: its tokens and its share of the cost; mirrors `UsageShareView`. */
export interface UsageShare {
    name: string;
    tokensLabel: string;
    costShareLabel: string;
    width: number;
    tone: number;
}

/** One kind of token beside its share of the cost; mirrors `TokenKindRowView`. */
export interface TokenKindRow {
    label: string;
    tone: number;
    tokensLabel: string;
    tokenShareLabel: string;
    factorLabel: string;
    costShareLabel: string;
    tokenWidth: number;
    costWidth: number;
}

/** Mirrors `TokenKindsView`. */
export interface TokenKinds {
    tokensLabel: string;
    rows: TokenKindRow[];
}

/** What one token of each kind counts as per model; mirrors `TokenFactorTableView`. */
export interface TokenFactorTable {
    models: string[];
    rows: { label: string; tone: number; factors: string[] }[];
}

export interface UsageChartPoint {
    x: number;
    y: number;
}

export interface UsageChartTokens {
    x: number;
    tokens: number;
}

/** An earlier week or day on the same time axis; mirrors `UsageCompareLineView`. */
export interface UsageCompareLine {
    key: string;
    label: string;
    points: UsageChartTokens[];
}

/** A week from reset to reset, or today from midnight; mirrors `UsageWeekChartView`. */
export interface UsageWeekChart {
    title: string;
    start: number;
    end: number;
    used: UsageChartTokens[];
    now: UsageChartTokens;
    nowLabel: string;
    limit: number | null;
    limitLabel: string;
    projection: UsageChartTokens | null;
    projectionLabel: string;
    projectionOver: boolean;
    paceLabel: string;
    ahead: boolean;
    ticks: { x: number; label: string }[];
    compare: UsageCompareLine[];
    axisBudget: number | null;
    resetX: number | null;
}

/** A stretch dragged out on the usage chart with its sessions; mirrors `UsageRangeView`. */
export interface UsageRange {
    start: number;
    end: number;
    label: string;
    tokensLabel: string;
    weekShareLabel: string;
    sessions: {
        id: string | null;
        name: string;
        project: string;
        tokensLabel: string;
        costShareLabel: string;
        width: number;
    }[];
}

/** Everything the usage page shows; mirrors `UsageView`. */
export interface UsageWeekBar {
    weeksBack: number;
    label: string;
    tokensLabel: string;
    height: number;
    chosen: boolean;
}

export interface Usage {
    weekLabel: string;
    older: number | null;
    newer: number | null;
    strip: UsageWeekBar[];
    past: boolean;
    measuredLabel: string;
    measuringWarning: string;
    confidenceLabel: string;
    reliable: boolean;
    fiveHour: UsageMeter;
    week: UsageMeter;
    projects: UsageShare[];
    tickets: UsageShare[];
    models: UsageShare[];
    weekChart: UsageWeekChart;
    dayChart: UsageWeekChart | null;
    kinds: TokenKinds;
    factors: TokenFactorTable;
    limitHistory: UsageLimitHistory | null;
}

export interface UsageReleaseValue {
    label: string;
    height: number;
    low: number;
    high: number;
}

export interface UsageReleaseBar {
    label: string;
    day: string | null;
    resetLabel: string | null;
    current: boolean;
    released: UsageReleaseValue | null;
}

export interface UsageAxisTick {
    label: string;
    height: number;
}

export interface UsageReleaseStrip {
    changeLabel: string;
    changeTone: 'muted' | 'green' | 'red';
    axis: UsageAxisTick[];
    bars: UsageReleaseBar[];
}

export interface UsageLimitHistory {
    weeks: UsageReleaseStrip;
    fiveHours: UsageReleaseStrip;
}

/** The two meters in the sidebar; mirrors `UsageSummaryView`. */
export interface UsageSummary {
    weekLeftLabel: string;
    weekPercent: number | null;
    weekTone: UsageTone;
    fiveHourLeftLabel: string;
    fiveHourPercent: number | null;
    fiveHourTone: UsageTone;
}

export interface SessionTile {
    label: string;
    value: string;
    sub: string;
}

export interface SessionShare {
    name: string;
    tokensLabel: string;
    costShareLabel: string;
    width: number;
    tone: number;
}

/** The MCP servers of a session; mirrors `SessionServersView`. */
export interface SessionServers {
    usedLabel: string;
    rows: { name: string; sizeLabel: string; statusLabel: string; used: boolean }[];
    idle: string[];
    idleLabel: string;
}

export interface SessionSizeChart {
    points: UsageChartPoint[];
    yTicks: { y: number; label: string }[];
    peak: UsageChartPoint;
    peakLabel: string;
    limitY: number;
    limitLabel: string;
    compactions: number[];
    overLabel: string;
    over: boolean;
    startLabel: string;
    middleLabel: string;
    endLabel: string;
}

export interface SessionStep {
    timeLabel: string;
    actions: string[];
    tokensLabel: string;
}

/** What the context held at one step; mirrors `SessionContextMomentView`. */
export interface SessionContextMoment {
    name: string;
    stepLabel: string;
    layers: {
        group: 'Vaste basis' | 'Gesprek';
        name: string;
        sizeLabel: string;
        width: number;
        tone: number;
        estimated: boolean;
    }[];
    pieces: { label: string; sizeLabel: string; stayLabel: string; flags: string[] }[];
}

export interface SessionPrompt {
    text: string;
    momentLabel: string;
    stepsLabel: string;
    tokens: number;
    tokensLabel: string;
    costShareLabel: string;
    from: number | null;
    until: number | null;
    steps: SessionStep[];
}

/** The tokens of a session over the stretch shown; mirrors `SessionTimelineView`. */
export interface SessionTimeline {
    start: number;
    end: number;
    startLabel: string;
    endLabel: string;
    bars: { x: number; width: number; height: number; tokens: number; label: string }[];
}

export interface SessionOther {
    id: string;
    name: string;
    running: boolean;
    meta: string;
    tokensLabel: string;
    costShareLabel: string;
}

export interface SessionUsageDetail {
    session: Session;
    task: string | null;
    period: 'alles' | 'vandaag' | 'laatste' | 'gekozen';
    rangeLabel: string;
    timeline: SessionTimeline | null;
    total: number;
    totalLabel: string;
    context: SessionContextMoment[];
    tiles: SessionTile[];
    kinds: TokenKinds;
    servers: SessionServers;
    chart: SessionSizeChart | null;
    fills: SessionShare[];
    prompts: SessionPrompt[];
    others: SessionOther[];
}
