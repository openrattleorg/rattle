//! Tabs: a row of tabs, each showing its own panel. Left and Right go
//! round the tabs and Home and End jump, selecting the tab they reach, so
//! its panel shows at once. Only the selected tab takes Tab; from it, Tab
//! goes into the panel. Disabled tabs are skipped.

use crate::part::{bool_text, Part};
use crate::roving::{first, step, Orientation};
use crate::{Key, Reply, Target};
use ui::element::{BuildError, Element};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tabs {
    id: String,
    labels: Vec<String>,
    disabled: Vec<bool>,
    selected: usize,
}

impl Tabs {
    /// Tabs with `labels` and whether each is disabled; the first enabled one selected.
    pub fn new(id: &str, tabs: &[(&str, bool)]) -> Tabs {
        let disabled: Vec<bool> = tabs.iter().map(|(_, disabled)| *disabled).collect();
        Tabs {
            id: id.to_string(),
            labels: tabs.iter().map(|(label, _)| label.to_string()).collect(),
            selected: first(&disabled).unwrap_or(0),
            disabled,
        }
    }

    /// The selected index, or `0` when no tab is enabled.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// A tab was clicked: selected unless disabled.
    pub fn select(&mut self, tab: usize) -> Reply {
        if self.disabled.get(tab) != Some(&false) {
            return Reply::default();
        }
        self.selected = tab;
        Reply { focus: Some(Target::Item(tab)), chose: Some(tab) }
    }

    pub fn key(&mut self, key: Key) -> Reply {
        match step(&self.disabled, self.selected, key, Orientation::Horizontal, true) {
            Some(tab) => self.select(tab),
            None => Reply::default(),
        }
    }

    /// The tab list, named `label`, and `panels` (one per tab). Panels of
    /// tabs not selected are `hidden`.
    pub fn view(&self, label: &str, panels: Vec<Element>) -> Result<Element, BuildError> {
        let tab_id = |at: usize| format!("{}-tab-{at}", self.id);
        let panel_id = |at: usize| format!("{}-panel-{at}", self.id);
        let selected = (self.disabled.get(self.selected) == Some(&false)).then_some(self.selected);
        let tabs = self.labels.iter().enumerate().map(|(at, text)| {
            let selected = selected == Some(at);
            Part::new("button", "tab")
                .attr("type", "button")
                .attr("role", "tab")
                .attr("id", tab_id(at))
                .attr("aria-selected", bool_text(selected))
                .attr("aria-controls", panel_id(at))
                .attr("tabindex", if selected { "0" } else { "-1" })
                .attr_if(self.disabled[at], "aria-disabled", "true")
                .attr("data-state", if selected { "active" } else { "inactive" })
                .text(text)
                .build()
        });
        let panels = panels.into_iter().enumerate().map(|(at, body)| {
            let selected = selected == Some(at);
            Part::new("div", "panel")
                .attr("role", "tabpanel")
                .attr("id", panel_id(at))
                .attr("aria-labelledby", tab_id(at))
                .attr("tabindex", "0")
                .attr_if(!selected, "hidden", "")
                .child(Ok(body))
                .build()
        });
        Part::new("div", "root")
            .child(Part::new("div", "list").attr("role", "tablist").attr("aria-label", label).children(tabs).build())
            .children(panels)
            .build()
    }
}
