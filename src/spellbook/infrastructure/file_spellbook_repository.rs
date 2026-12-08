use std::path::{Path, PathBuf};

use async_trait::async_trait;
use laravel::config::Section;
use laravel::container::singleton;

use crate::config::services::Sources;
use crate::disk::{file_name, files_in, folders_in, read_if_present, relative_label};
use crate::spellbook::entities::{ScopeEntity, ScopeEntityCollection, SpellEntity};
use crate::spellbook::repositories::SpellbookRepository;

/// Reads rules and skills from Claude's own folder and from each project's `.claude` folder.
pub struct FileSpellbookRepository {
    sites_path: PathBuf,
    claude_home: Option<PathBuf>,
}

#[singleton(as = dyn SpellbookRepository)]
async fn file_spellbook_repository(sources: Section<Sources>) -> laravel::Result<FileSpellbookRepository> {
    Ok(FileSpellbookRepository {
        sites_path: PathBuf::from(&sources.sites_path),
        claude_home: sources.claude_home.as_ref().map(PathBuf::from),
    })
}

#[async_trait]
impl SpellbookRepository for FileSpellbookRepository {
    async fn all(&self) -> laravel::Result<ScopeEntityCollection> {
        let mut scope_entities = Vec::new();

        if let Some(claude_home) = &self.claude_home {
            scope_entities.push(ScopeEntity {
                name: "Globaal".to_owned(),
                path: "~/.claude".to_owned(),
                rules: rules_in(claude_home, &claude_home.join("rules"), "~/.claude").await?,
                skills: skills_in(&claude_home.join("skills"), "~/.claude/skills").await?,
            });
        }

        for project_path in folders_in(&self.sites_path).await? {
            if !tokio::fs::try_exists(project_path.join(".git")).await? {
                continue;
            }
            let project_name = file_name(&project_path);
            let rules = rules_in(
                &project_path,
                &project_path.join(".claude").join("rules"),
                &project_name,
            )
            .await?;
            let skills = skills_in(
                &project_path.join(".claude").join("skills"),
                &format!("{project_name}/.claude/skills"),
            )
            .await?;
            if rules.is_empty() && skills.is_empty() {
                continue;
            }
            scope_entities.push(ScopeEntity {
                name: project_name,
                path: project_path.display().to_string().replace('\\', "/"),
                rules,
                skills,
            });
        }

        Ok(ScopeEntityCollection(scope_entities))
    }
}

/// The `CLAUDE.md` files at the root, then every Markdown file under its rules folder, nested ones included.
async fn rules_in(root: &Path, rules_path: &Path, label: &str) -> laravel::Result<Vec<SpellEntity>> {
    let mut spell_entities = Vec::new();

    for root_file_name in ["CLAUDE.md", "CLAUDE.local.md"] {
        if let Some(content) = read_if_present(&root.join(root_file_name)).await? {
            spell_entities.push(SpellEntity {
                name: root_file_name.to_owned(),
                path: format!("{label}/{root_file_name}"),
                content,
            });
        }
    }

    let mut pending_folders = vec![rules_path.to_path_buf()];
    let mut rule_paths = Vec::new();
    while let Some(folder_path) = pending_folders.pop() {
        rule_paths.extend(
            files_in(&folder_path)
                .await?
                .into_iter()
                .filter(|file_path| file_path.extension().is_some_and(|extension| extension == "md")),
        );
        pending_folders.extend(folders_in(&folder_path).await?);
    }
    rule_paths.sort();

    for rule_path in rule_paths {
        spell_entities.push(SpellEntity {
            name: relative_label(&rule_path, rules_path),
            path: format!("{label}/{}", relative_label(&rule_path, root)),
            content: tokio::fs::read_to_string(&rule_path).await?,
        });
    }

    Ok(spell_entities)
}

/// Every direct subfolder that holds a `SKILL.md`, named after the folder.
async fn skills_in(skills_path: &Path, label: &str) -> laravel::Result<Vec<SpellEntity>> {
    let mut spell_entities = Vec::new();
    for skill_path in folders_in(skills_path).await? {
        if let Some(content) = read_if_present(&skill_path.join("SKILL.md")).await? {
            let skill_name = file_name(&skill_path);
            spell_entities.push(SpellEntity {
                path: format!("{label}/{skill_name}/SKILL.md"),
                name: skill_name,
                content,
            });
        }
    }
    Ok(spell_entities)
}
