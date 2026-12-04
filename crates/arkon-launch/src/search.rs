use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;

use crate::apps::DesktopEntry;

pub fn filter(entries: &[DesktopEntry], query: &str) -> Vec<usize> {
    if query.is_empty() {
        return (0..entries.len()).collect();
    }

    let matcher = SkimMatcherV2::default();
    let mut scored: Vec<(usize, i64)> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let name_score = matcher.fuzzy_match(&e.name, query).unwrap_or(0);
            let comment_score = matcher.fuzzy_match(&e.comment, query).unwrap_or(0) / 2;
            let cat_score = e
                .categories
                .iter()
                .filter_map(|c| matcher.fuzzy_match(c, query))
                .max()
                .unwrap_or(0)
                / 3;

            let best = name_score.max(comment_score).max(cat_score);
            if best > 0 {
                Some((i, best))
            } else {
                None
            }
        })
        .collect();

    scored.sort_by(|a, b| b.1.cmp(&a.1));
    scored.into_iter().map(|(i, _)| i).collect()
}
