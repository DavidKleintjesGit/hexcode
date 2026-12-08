//! Stand-in data for the first front-end concept. Every function here is replaced by an action
//! once its domain exists; the view structs are the props the pages already expect.

use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnView {
    pub name: &'static str,
    pub tone: &'static str,
    pub cards: Vec<CardView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardView {
    pub key: &'static str,
    pub project: &'static str,
    pub title: &'static str,
    pub status: &'static str,
    pub tone: &'static str,
    pub behind: Option<u32>,
    pub branch: &'static str,
    pub target: &'static str,
    pub copy: Option<CopyView>,
    pub checks: Vec<CheckView>,
    pub description: &'static str,
    pub next: Option<NextView>,
}

/// What has to happen next on a card, and whether that is up to the user or to someone else.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NextView {
    pub label: &'static str,
    pub tone: &'static str,
    pub mine: bool,
    pub href: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyView {
    pub folder: &'static str,
    pub site: &'static str,
    pub ready: &'static str,
    pub session: &'static str,
    pub session_age: &'static str,
    pub rules_behind: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckView {
    pub label: &'static str,
    pub tone: &'static str,
    pub action: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub name: &'static str,
    pub project: &'static str,
    pub branch: &'static str,
    pub running: bool,
    pub messages: u32,
    pub age: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScopeView {
    pub name: &'static str,
    pub path: &'static str,
    pub rules: Vec<SpellView>,
    pub skills: Vec<SpellView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpellView {
    pub name: &'static str,
    pub path: String,
    pub content: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DismissalView {
    pub key: String,
    pub project: &'static str,
    pub title: &'static str,
    pub branch: String,
    pub folder: String,
    pub steps: Vec<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummonView {
    pub key: String,
    pub project: &'static str,
    pub title: &'static str,
    pub branch: String,
    pub site: String,
    pub steps: Vec<&'static str>,
}

/// The last round of fetching from every source the board is built from.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchView {
    pub updated: &'static str,
    pub every_seconds: u32,
    pub sources: Vec<SourceView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceView {
    pub name: &'static str,
    pub connected: bool,
}

const CODE_MD: &str = "# Code\n\nGeldt in elk project, naast de regels van het project zelf.\n\n## Commentaar\n\n- Commentaar en meldingen in tests zijn Engels, net als namen.\n- Begin met het werkwoord dat zegt wat de code doet.\n- Geen spreektaal: geen \"we\", \"laten we\", \"dus\".\n- Leg niet uit wat de code zelf al zegt.\n\n## Namen\n\n- Neem bij het nabouwen van een patroon de opbouw over, niet de woorden.\n- Zet geen periode in een naam als de periode een parameter is.\n";
const ARCHITECTURE_MD: &str = "# Architecture guidelines\n\nDDD + Action + Repository + Policy.\n\nThe layer order is Handler → Action → Repository. Nothing skips a layer.\n";
const SKILL_MD: &str = "---\nname: browser-testen\ndescription: Test a change in a real browser.\n---\n\n# Browser testen\n\nAlways through the Claude in Chrome extension.\n";

fn copy(
    folder: &'static str,
    site: &'static str,
    session: &'static str,
    session_age: &'static str,
    rules_behind: u32,
) -> Option<CopyView> {
    Some(CopyView {
        folder,
        site,
        ready: "14 van 14 klaar",
        session,
        session_age,
        rules_behind,
    })
}

fn mine(label: &'static str, tone: &'static str) -> Option<NextView> {
    Some(NextView {
        label,
        tone,
        mine: true,
        href: None,
    })
}

fn mine_at(label: &'static str, tone: &'static str, href: &str) -> Option<NextView> {
    Some(NextView {
        label,
        tone,
        mine: true,
        href: Some(href.to_owned()),
    })
}

fn waiting(label: &'static str) -> Option<NextView> {
    Some(NextView {
        label,
        tone: "quiet",
        mine: false,
        href: None,
    })
}

fn check(label: &'static str, tone: &'static str, action: &'static str) -> CheckView {
    CheckView { label, tone, action }
}

pub fn board() -> Vec<ColumnView> {
    vec![
        ColumnView {
            name: "Te doen",
            tone: "quiet",
            cards: vec![
                CardView {
                    key: "CSM-3666",
                    project: "sales.consumind",
                    title: "Belscript per campagne instelbaar maken",
                    status: "Klaar om op te roepen",
                    tone: "quiet",
                    behind: None,
                    branch: "feature/CSM-3666",
                    target: "master",
                    copy: None,
                    checks: vec![],
                    description: "Een campagne krijgt een eigen belscript dat de agent naast het gesprek ziet.",
                    next: None,
                },
                CardView {
                    key: "CSM-3631",
                    project: "api.consumind",
                    title: "Webhook voor afgeronde orders",
                    status: "Klaar om op te roepen",
                    tone: "quiet",
                    behind: None,
                    branch: "feature/CSM-3631",
                    target: "master",
                    copy: None,
                    checks: vec![],
                    description: "Partners krijgen een webhook zodra een order is afgerond.",
                    next: None,
                },
            ],
        },
        ColumnView {
            name: "Bezig",
            tone: "gold",
            cards: vec![
                CardView {
                    key: "CSM-3654",
                    project: "sales.consumind",
                    title: "Agentrapportage per callcenter los aan/uit te zetten",
                    status: "Claude stelde een vraag",
                    tone: "magic",
                    behind: None,
                    branch: "feature/CSM-3654",
                    target: "master",
                    copy: copy(
                        "C:\\Sites\\sales.consumind\\.worktrees\\feature-CSM-3654",
                        "sales-csm-3654.test",
                        "CSM-3654 Agentrapportage per callcenter",
                        "zojuist",
                        0,
                    ),
                    checks: vec![
                        check("Nog niets gecommit", "quiet", ""),
                        check("Bij met master", "green", ""),
                    ],
                    description: "Per callcenter kan de agentrapportage aan of uit.",
                    next: mine("Beantwoord Claude", "magic"),
                },
                CardView {
                    key: "CSM-3630",
                    project: "partner.consumind",
                    title: "Betaal- en communicatiemethodes beheren bij energieaanbieders",
                    status: "6 commits niet gepusht",
                    tone: "waiting",
                    behind: None,
                    branch: "feature/CSM-3630",
                    target: "master",
                    copy: copy(
                        "C:\\Sites\\partner.consumind\\.worktrees\\feature-CSM-3630",
                        "partner-csm-3630.test",
                        "CSM-3630 Betaalmethodes per aanbieder",
                        "12 min geleden",
                        4,
                    ),
                    checks: vec![
                        check(
                            "6 commits niet gepusht · na een rebase",
                            "blue",
                            "Overschrijven op origin",
                        ),
                        check("Bij met master · geen conflicten", "green", "Rebase"),
                        check("Nog geen pull request", "quiet", "Maak pull request"),
                    ],
                    description: "Per energieaanbieder stel je in welke betaal- en communicatiemethodes de klant kan kiezen.",
                    next: mine("Force push na de rebase", "blue"),
                },
                CardView {
                    key: "CSM-3560",
                    project: "partner.consumind",
                    title: "Wijzigingslog per ticket in het partnerportaal, alleen voor admins",
                    status: "Gepusht · nog geen PR",
                    tone: "waiting",
                    behind: Some(357),
                    branch: "feature/CSM-3560",
                    target: "master",
                    copy: copy(
                        "C:\\Sites\\partner.consumind\\.worktrees\\feature-CSM-3560",
                        "partner-csm-3560.test",
                        "CSM-3560 Wijzigingslog per ticket",
                        "6 dagen geleden",
                        0,
                    ),
                    checks: vec![
                        check("357 commits achter op master", "gold", "Rebase"),
                        check("Alles gepusht", "green", ""),
                        check("Nog geen pull request", "quiet", "Maak pull request"),
                    ],
                    description: "Admins zien per ticket wie wat wanneer heeft gewijzigd.",
                    next: mine("Rebase op master", "gold"),
                },
            ],
        },
        ColumnView {
            name: "Pull request",
            tone: "blue",
            cards: vec![
                CardView {
                    key: "CSM-3642",
                    project: "partner.consumind",
                    title: "Stuur wijzigingen automatisch door naar leveranciers",
                    status: "0 van 3 goedgekeurd",
                    tone: "waiting",
                    behind: None,
                    branch: "feature/CSM-3642",
                    target: "master",
                    copy: copy(
                        "C:\\Sites\\partner.consumind\\.worktrees\\feature-CSM-3642",
                        "partner-csm-3642.test",
                        "CSM-3642 Wijzigingen doorsturen",
                        "3 uur geleden",
                        0,
                    ),
                    checks: vec![
                        check("Pull request open · 0 van 3 goedgekeurd", "blue", "Open op Bitbucket"),
                        check("Bij met master", "green", ""),
                    ],
                    description: "Een wijziging in een order gaat automatisch naar de leverancier.",
                    next: waiting("Wacht op review"),
                },
                CardView {
                    key: "QL-228",
                    project: "qualitylane",
                    title: "Exportknop voor gesprekscores",
                    status: "Conflict in 25 bestanden",
                    tone: "conflict",
                    behind: None,
                    branch: "feature/QL-228",
                    target: "release",
                    copy: None,
                    checks: vec![check(
                        "Conflict in 25 bestanden met release",
                        "red",
                        "Werkkopie oproepen",
                    )],
                    description: "Scores van gesprekken zijn te exporteren naar een spreadsheet.",
                    next: mine_at("Los het conflict op", "red", "/oproepen/QL-228"),
                },
                CardView {
                    key: "CSM-3649",
                    project: "api.consumind",
                    title: "Ratelimit per partner op de orders-API",
                    status: "Checks falen · 2 tests rood",
                    tone: "red",
                    behind: None,
                    branch: "feature/CSM-3649",
                    target: "master",
                    copy: copy(
                        "C:\\Sites\\api.consumind\\.worktrees\\feature-CSM-3649",
                        "api-csm-3649.test",
                        "CSM-3649 Ratelimit per partner",
                        "gisteren",
                        0,
                    ),
                    checks: vec![
                        check("Pipeline faalt · 2 tests rood", "red", "Open de build"),
                        check("Bij met master", "green", ""),
                    ],
                    description: "Elke partner krijgt een eigen limiet op het aantal orders per minuut.",
                    next: mine("Repareer de rode tests", "red"),
                },
                CardView {
                    key: "CSM-3653",
                    project: "sales.consumind",
                    title: "Inboundrapportage per dag per uur",
                    status: "3 van 3 goedgekeurd",
                    tone: "ready",
                    behind: None,
                    branch: "feature/CSM-3653",
                    target: "master",
                    copy: None,
                    checks: vec![check("3 van 3 goedgekeurd", "green", "Open op Bitbucket")],
                    description: "De inboundrapportage toont per dag en per uur hoeveel gesprekken binnenkwamen.",
                    next: mine("Mergen", "green"),
                },
            ],
        },
        ColumnView {
            name: "Klaar",
            tone: "green",
            cards: vec![
                CardView {
                    key: "CSM-3644",
                    project: "partner.consumind",
                    title: "Postcodecheck bij aanvraag",
                    status: "Gemerged in master",
                    tone: "quiet",
                    behind: None,
                    branch: "feature/CSM-3644",
                    target: "master",
                    copy: copy(
                        "C:\\Sites\\partner.consumind\\.worktrees\\feature-CSM-3644",
                        "partner-csm-3644.test",
                        "CSM-3644 Postcodecheck",
                        "2 weken geleden",
                        0,
                    ),
                    checks: vec![check("Gemerged in master", "green", "Werkkopie opruimen")],
                    description: "Bij een aanvraag wordt de postcode direct gecontroleerd.",
                    next: mine_at("Ruim de werkkopie op", "gold", "/opruimen/CSM-3644"),
                },
                CardView {
                    key: "CSM-3628",
                    project: "sales.consumind",
                    title: "Terugbelverzoek vanuit de wachtrij",
                    status: "Gemerged · opgeruimd",
                    tone: "green",
                    behind: None,
                    branch: "feature/CSM-3628",
                    target: "master",
                    copy: None,
                    checks: vec![check("Gemerged in master", "green", "")],
                    description: "Een beller in de wachtrij kan kiezen om teruggebeld te worden.",
                    next: None,
                },
            ],
        },
    ]
}

pub fn sessions() -> Vec<SessionView> {
    let session = |name, project, branch, running, messages, age| SessionView {
        name,
        project,
        branch,
        running,
        messages,
        age,
    };
    vec![
        session(
            "CSM-3630 Betaalmethodes per aanbieder",
            "partner.consumind",
            "feature/CSM-3630",
            true,
            84,
            "12 min",
        ),
        session(
            "CSM-3654 Agentrapportage per callcenter",
            "sales.consumind",
            "feature/CSM-3654",
            true,
            31,
            "40 min",
        ),
        session(
            "CSM-3642 Wijzigingen doorsturen naar leveranciers",
            "partner.consumind",
            "feature/CSM-3642",
            false,
            126,
            "3 uur",
        ),
        session(
            "CSM-3653 Inboundrapportage per uur",
            "sales.consumind",
            "feature/CSM-3653",
            false,
            58,
            "gisteren",
        ),
        session(
            "QL-228 Exportknop voor gesprekscores",
            "qualitylane",
            "feature/QL-228",
            false,
            22,
            "2 dagen",
        ),
        session("Hexcode eerste concept", "hexcode", "main", false, 212, "3 dagen"),
        session(
            "CSM-3560 Wijzigingslog per ticket",
            "partner.consumind",
            "feature/CSM-3560",
            false,
            97,
            "6 dagen",
        ),
        session("Zonder titel", "", "", false, 3, "2 weken"),
    ]
}

pub fn spellbook() -> Vec<ScopeView> {
    let spell = |root: &str, name: &'static str, content: &'static str| SpellView {
        name,
        path: format!("{root}/{name}"),
        content,
    };
    let project = |(name, skill_names): (&'static str, &[&'static str])| ScopeView {
        name,
        path: ".claude",
        rules: ["architecture.md", "code.md", "database.md", "testing.md"]
            .into_iter()
            .map(|rule_name| spell(&format!("{name}/.claude/rules"), rule_name, ARCHITECTURE_MD))
            .collect(),
        skills: skill_names
            .iter()
            .map(|skill_name| spell(&format!("{name}/.claude/skills"), skill_name, SKILL_MD))
            .collect(),
    };
    let mut scopes = vec![ScopeView {
        name: "Globaal",
        path: "~/.claude",
        rules: ["code.md", "git-en-jira.md", "samenwerking.md"]
            .into_iter()
            .map(|rule_name| spell("~/.claude/rules", rule_name, CODE_MD))
            .collect(),
        skills: [
            "browser-testen",
            "code-commentaar",
            "pr-beschrijving",
            "review-ronde",
            "sessienaam",
        ]
        .into_iter()
        .map(|skill_name| spell("~/.claude/skills", skill_name, SKILL_MD))
        .collect(),
    }];
    scopes.extend(
        [
            ("partner.consumind", &["staging-deploy"][..]),
            ("sales.consumind", &["belscript-testen", "staging-deploy"][..]),
            ("api.consumind", &[][..]),
            ("qualitylane", &["whatsapp-feedback"][..]),
            ("hexcode", &["writing-laravel-rust-apps", "inertia-frontend"][..]),
        ]
        .map(project),
    );
    scopes
}

pub fn summon(key: String) -> SummonView {
    let slug = key.to_lowercase();
    SummonView {
        branch: format!("feature/{key}"),
        site: format!("sales-{slug}.test"),
        key,
        project: "sales.consumind",
        title: "Belscript per campagne instelbaar maken",
        steps: vec![
            "Branch gemaakt vanaf master",
            "Packages geïnstalleerd",
            "Database gekopieerd",
            "Site gekoppeld",
            "Regels & skills meegegeven",
        ],
    }
}

pub fn dismissal(key: String) -> DismissalView {
    DismissalView {
        branch: format!("feature/{key}"),
        folder: format!(r"C:\Sites\partner.consumind\.worktrees\feature-{key}"),
        key,
        project: "partner.consumind",
        title: "Postcodecheck bij aanvraag",
        steps: vec![
            "Alles gepusht en gemerged",
            "Site ontkoppeld",
            "Database verwijderd",
            "Map weggehaald",
            "Branch verwijderd",
        ],
    }
}

pub fn fetch() -> FetchView {
    let source = |name, connected| SourceView { name, connected };
    FetchView {
        updated: "16:28",
        every_seconds: 15,
        sources: vec![
            source("Jira", true),
            source("Bitbucket", true),
            source("Sites", true),
            source("Sessies", true),
        ],
    }
}

/// The number of cards on the board where the next step is the user's.
pub fn waiting_on_you() -> usize {
    board()
        .iter()
        .flat_map(|column_view| &column_view.cards)
        .filter(|card_view| card_view.next.as_ref().is_some_and(|next_view| next_view.mine))
        .count()
}
