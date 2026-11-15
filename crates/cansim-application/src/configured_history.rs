//! Read-only predicates over the bounded, original configured-run observations.
use crate::ConfiguredNodeObservation;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConfiguredHistoryFilter {
    pub source: Option<String>,
    pub can_id: Option<u16>,
    pub from_ns: Option<u64>,
    pub to_ns: Option<u64>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct ConfiguredHistoryPage {
    pub rows: Vec<ConfiguredNodeObservation>,
    pub matched: usize,
    pub next_offset: usize,
    pub has_more: bool,
}
pub fn query_configured_history(
    rows: &[ConfiguredNodeObservation],
    filter: &ConfiguredHistoryFilter,
    offset: usize,
    limit: usize,
) -> Result<ConfiguredHistoryPage, String> {
    if rows.len() > 1024 || !(1..=128).contains(&limit) {
        return Err("history bound is 1024 observations; page limit must be 1..128".into());
    }
    if filter
        .source
        .as_ref()
        .is_some_and(|s| s.is_empty() || s.len() > 64)
        || filter.can_id.is_some_and(|id| id > 0x7ff)
        || matches!((filter.from_ns, filter.to_ns), (Some(a), Some(b)) if a > b)
    {
        return Err("invalid history source, standard CAN ID or time range".into());
    }
    // Offset applies to matches, not the source array. Never renumber evidence.
    let matches: Vec<_> = rows
        .iter()
        .filter(|o| {
            filter.source.as_ref().is_none_or(|s| s == &o.source)
                && filter.can_id.is_none_or(|id| id == o.can_id)
                && filter.from_ns.is_none_or(|t| o.time_ns >= t)
                && filter.to_ns.is_none_or(|t| o.time_ns <= t)
        })
        .collect();
    if offset > matches.len() {
        return Err("page offset beyond matching history".into());
    }
    let end = offset.saturating_add(limit).min(matches.len());
    Ok(ConfiguredHistoryPage {
        rows: matches[offset..end].iter().map(|o| (*o).clone()).collect(),
        matched: matches.len(),
        next_offset: end,
        has_more: end < matches.len(),
    })
}
