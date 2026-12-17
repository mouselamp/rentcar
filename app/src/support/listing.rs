use laravel::prelude::*;
use serde::{Deserialize, Serialize};

pub const PER_PAGE_OPTIONS: [u64; 5] = [10, 15, 25, 50, 100];
const DEFAULT_PER_PAGE: u64 = 15;
const MAX_SEARCH_LENGTH: usize = 100;

/// List parameters from the URL. A broken value falls back to its default instead of failing the page.
#[laravel::query]
pub struct ListQuery {
    pub q: Option<String>,
    pub sort: Option<String>,
    pub dir: Option<SortDir>,
    pub per_page: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum SortDir {
    Asc,
    Desc,
}

#[derive(Clone, Debug, Serialize)]
pub struct ListFilters {
    pub q: Option<String>,
    pub sort: String,
    pub dir: SortDir,
    pub per_page: u64,
}

impl ListQuery {
    /// Trims `q` (blank becomes `None`, capped at 100 characters), falls back to `default_sort` for a column
    /// outside `allowed`, to ascending for a missing direction, and to 15 for an unlisted page size.
    pub fn resolve(&self, allowed: &[&str], default_sort: &str) -> ListFilters {
        let q = self
            .q
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(|text| text.chars().take(MAX_SEARCH_LENGTH).collect());
        let sort = self
            .sort
            .as_deref()
            .filter(|column| allowed.contains(column))
            .unwrap_or(default_sort)
            .to_owned();
        let per_page = self
            .per_page
            .filter(|size| PER_PAGE_OPTIONS.contains(size))
            .unwrap_or(DEFAULT_PER_PAGE);

        ListFilters {
            q,
            sort,
            dir: self.dir.unwrap_or(SortDir::Asc),
            per_page,
        }
    }
}
