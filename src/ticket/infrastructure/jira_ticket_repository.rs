use std::sync::OnceLock;

use async_trait::async_trait;
use laravel::cache;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::http::client;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::config::services::Jira;
use crate::ticket::entities::{TicketEntity, TicketEntityCollection, TicketKey, TicketPriorityEnum};
use crate::ticket::repositories::TicketRepository;

const SEARCH_JQL: &str = "assignee = currentUser() AND statusCategory != Done ORDER BY updated DESC";

/// Reads tickets from Jira Cloud's REST API.
pub struct JiraTicketRepository {
    site: Option<String>,
    email: Option<String>,
    token: Option<String>,
    /// The address the token answers on: the site itself, or Atlassian's gateway for a scoped token.
    api_base: OnceLock<String>,
}

#[singleton(as = dyn TicketRepository)]
async fn jira_ticket_repository(jira: Section<Jira>) -> laravel::Result<JiraTicketRepository> {
    Ok(JiraTicketRepository {
        site: jira
            .base_url
            .as_ref()
            .map(|base_url| base_url.trim_end_matches('/').to_owned()),
        email: jira.email.clone(),
        token: jira.token.clone().filter(|token| !token.is_empty()),
        api_base: OnceLock::new(),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchPage {
    #[serde(default)]
    issues: Vec<Issue>,
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
struct BulkFetchPage {
    #[serde(default)]
    issues: Vec<StatusIssue>,
}

#[derive(Deserialize)]
struct StatusIssue {
    key: String,
    fields: StatusFields,
}

#[derive(Deserialize)]
struct StatusFields {
    status: Option<Status>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BulkFetchRequest<'a> {
    issue_ids_or_keys: &'a [String],
    fields: [&'static str; 1],
}

#[derive(Deserialize)]
struct Issue {
    key: String,
    fields: IssueFields,
}

#[derive(Deserialize)]
struct IssueFields {
    summary: Option<String>,
    status: Option<Status>,
    description: Option<DocumentNode>,
    #[serde(default)]
    labels: Vec<String>,
    priority: Option<Priority>,
}

#[derive(Deserialize)]
struct Priority {
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    name: String,
    status_category: Option<StatusCategory>,
}

/// Jira's grouping of statuses: `new`, `indeterminate` (in progress) or `done`.
#[derive(Deserialize)]
struct StatusCategory {
    key: String,
}

/// A node of Atlassian's document format, the tree Jira keeps a description in.
#[derive(Deserialize)]
struct DocumentNode {
    #[serde(rename = "type")]
    kind: String,
    text: Option<String>,
    #[serde(default)]
    content: Vec<DocumentNode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TenantInfo {
    cloud_id: String,
}

#[async_trait]
impl TicketRepository for JiraTicketRepository {
    fn is_connected(&self) -> bool {
        self.site.is_some() && self.email.is_some() && self.token.is_some()
    }

    async fn assigned_open(&self) -> laravel::Result<TicketEntityCollection> {
        let (Some(email), Some(token)) = (&self.email, &self.token) else {
            return Ok(TicketEntityCollection(Vec::new()));
        };
        let Some(api_base) = self.api_base().await? else {
            return Ok(TicketEntityCollection(Vec::new()));
        };
        let site = self.site.clone().unwrap_or_default();

        let mut ticket_entities = Vec::new();
        let mut page_token: Option<String> = None;
        loop {
            let mut request = client::get(format!("{api_base}/rest/api/3/search/jql"))
                .basic_auth(email, token)
                .query([
                    ("jql", SEARCH_JQL),
                    ("fields", "summary,description,status,labels,priority"),
                    ("maxResults", "100"),
                ]);
            if let Some(next_page_token) = &page_token {
                request = request.query([("nextPageToken", next_page_token.as_str())]);
            }
            let search_page: SearchPage = request.await?.ensure_successful()?.json()?;

            for issue in search_page.issues {
                ticket_entities.push(TicketEntity {
                    url: format!("{site}/browse/{}", issue.key),
                    summary: issue.fields.summary.unwrap_or_else(|| issue.key.clone()),
                    key: TicketKey(issue.key),
                    in_progress: issue
                        .fields
                        .status
                        .as_ref()
                        .and_then(|status| status.status_category.as_ref())
                        .is_some_and(|status_category| status_category.key == "indeterminate"),
                    status: issue.fields.status.map(|status| status.name).unwrap_or_default(),
                    description: issue
                        .fields
                        .description
                        .map(|document| plain_text(&document).trim().to_owned())
                        .unwrap_or_default(),
                    labels: issue.fields.labels,
                    priority: issue.fields.priority.and_then(|priority| match priority.name.as_str() {
                        "Highest" => Some(TicketPriorityEnum::Highest),
                        "High" => Some(TicketPriorityEnum::High),
                        "Medium" => Some(TicketPriorityEnum::Medium),
                        "Low" => Some(TicketPriorityEnum::Low),
                        "Lowest" => Some(TicketPriorityEnum::Lowest),
                        _ => None,
                    }),
                });
            }

            match search_page.next_page_token {
                Some(next_page_token) => page_token = Some(next_page_token),
                None => break,
            }
        }

        Ok(TicketEntityCollection(ticket_entities))
    }

    async fn done_among(&self, ticket_keys: &[TicketKey]) -> laravel::Result<Vec<TicketKey>> {
        let (Some(email), Some(token)) = (&self.email, &self.token) else {
            return Err(laravel::Error::msg("Jira is not connected"));
        };
        let Some(api_base) = self.api_base().await? else {
            return Err(laravel::Error::msg("Jira is not connected"));
        };
        let mut keys: Vec<String> = ticket_keys.iter().map(|key| key.0.clone()).collect();
        keys.sort();
        keys.dedup();

        let mut done = Vec::new();
        for chunk in keys.chunks(100) {
            let cache_key = format!("jira:done:{}", chunk.join(","));
            let done_keys: Vec<String> = cache::remember(&cache_key, 10.minutes(), async || {
                let page: BulkFetchPage = client::post(format!("{api_base}/rest/api/3/issue/bulkfetch"))
                    .basic_auth(email, token)
                    .json(BulkFetchRequest {
                        issue_ids_or_keys: chunk,
                        fields: ["status"],
                    })
                    .await?
                    .ensure_successful()?
                    .json()?;
                Ok(page
                    .issues
                    .into_iter()
                    .filter(|issue| {
                        issue
                            .fields
                            .status
                            .as_ref()
                            .and_then(|status| status.status_category.as_ref())
                            .is_some_and(|status_category| status_category.key == "done")
                    })
                    .map(|issue| issue.key)
                    .collect())
            })
            .await?;
            done.extend(done_keys.into_iter().map(TicketKey));
        }
        Ok(done)
    }
}

impl JiraTicketRepository {
    /// The address that answers to this token, found once: the site, or the gateway by the site's cloud id.
    async fn api_base(&self) -> laravel::Result<Option<String>> {
        if let Some(api_base) = self.api_base.get() {
            return Ok(Some(api_base.clone()));
        }
        let (Some(site), Some(email), Some(token)) = (&self.site, &self.email, &self.token) else {
            return Ok(None);
        };

        let on_site = client::get(format!("{site}/rest/api/3/myself"))
            .basic_auth(email, token)
            .await?;
        let api_base = if on_site.successful() {
            site.clone()
        } else {
            let tenant_info: TenantInfo = client::get(format!("{site}/_edge/tenant_info"))
                .await?
                .ensure_successful()?
                .json()?;
            format!("https://api.atlassian.com/ex/jira/{}", tenant_info.cloud_id)
        };

        Ok(Some(self.api_base.get_or_init(|| api_base).clone()))
    }
}

/// The text of a document, with a blank line after each block and a dash before each list item.
fn plain_text(node: &DocumentNode) -> String {
    let inner: String = node.content.iter().map(plain_text).collect();
    match node.kind.as_str() {
        "text" => node.text.clone().unwrap_or_default(),
        "hardBreak" => "\n".to_owned(),
        "paragraph" | "heading" | "codeBlock" => format!("{inner}\n\n"),
        "listItem" => format!("- {}\n", inner.trim_end()),
        "bulletList" | "orderedList" => format!("{inner}\n"),
        _ => inner,
    }
}
