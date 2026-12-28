//! The same route definitions serve the browser and in-memory tests.

use super::{ParamError, Params, Route};
use std::num::NonZeroU32;
use ui::element::Element;

#[derive(Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Post(u32),
    NewTag,
    Tag(String),
    Search {
        q: Option<String>,
        page: Option<NonZeroU32>,
        anchor: Option<String>,
    },
}

impl Route for Page {
    fn from_segments(segments: &[&str]) -> Option<Self> {
        Some(match segments {
            [] => Self::Home,
            ["blog", id] => Self::Post(id.parse().ok()?),
            ["tags", "new"] => Self::NewTag,
            ["tags", name] => Self::Tag((*name).into()),
            ["search"] => Self::Search {
                q: None,
                page: None,
                anchor: None,
            },
            _ => return None,
        })
    }

    fn segments(&self) -> Vec<String> {
        match self {
            Self::Home => vec![],
            Self::Post(id) => vec!["blog".into(), id.to_string()],
            Self::NewTag => vec!["tags".into(), "new".into()],
            Self::Tag(name) => vec!["tags".into(), name.clone()],
            Self::Search { .. } => vec!["search".into()],
        }
    }

    fn with_params(self, params: Params<'_>) -> Result<Self, ParamError> {
        match self {
            Self::Search { .. } => Ok(Self::Search {
                q: params.query("q")?,
                page: params.query("page")?,
                anchor: params.fragment()?,
            }),
            _ => Ok(self),
        }
    }

    fn query(&self) -> Vec<(&str, String)> {
        let mut fields = Vec::new();
        if let Self::Search { q, page, .. } = self {
            if let Some(q) = q {
                fields.push(("q", q.clone()));
            }
            if let Some(page) = page {
                fields.push(("page", page.to_string()));
            }
        }
        fields
    }

    fn fragment(&self) -> Option<String> {
        match self {
            Self::Search { anchor, .. } => anchor.clone(),
            _ => None,
        }
    }

    fn view(&self) -> Element {
        match self {
            Self::Home => Element::text("Home"),
            Self::Post(id) => Element::text(&format!("Post {id}")),
            Self::NewTag => Element::text("New tag"),
            Self::Tag(name) => Element::text(&format!("Tag {name}")),
            Self::Search { q, page, anchor } => Element::text(&format!(
                "Search {} on page {} at {}",
                q.as_deref().unwrap_or(""),
                page.unwrap_or(NonZeroU32::MIN),
                anchor.as_deref().unwrap_or("top")
            )),
        }
    }

    fn not_found(path: &str) -> Element {
        Element::text(&format!("Missing {path}"))
    }
}
