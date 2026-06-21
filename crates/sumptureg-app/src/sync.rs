use chrono::{Datelike, NaiveDate, Utc};
use rustend_core::{CreatedAtFilter, FilterCondition, FilterOperator, PullRequest};

/// Returns the first day of the month N months ago as "YYYY-MM-DD".
pub fn months_ago_start(n: u32) -> String {
    let today = Utc::now().date_naive();
    let mut year = today.year();
    let mut month = today.month() as i32 - n as i32;
    while month <= 0 {
        month += 12;
        year -= 1;
    }
    NaiveDate::from_ymd_opt(year, month as u32, 1)
        .unwrap()
        .format("%Y-%m-%d")
        .to_string()
}

/// Returns the last day of the given "YYYY-MM" month as "YYYY-MM-DD".
pub fn month_end(year: i32, month: u32) -> String {
    let next_month_start = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
    };
    let last_day = next_month_start.pred_opt().unwrap();
    last_day.format("%Y-%m-%d").to_string()
}

/// PullRequest for all categories (no date filter — categories may be old).
pub fn categories_pull_request() -> PullRequest {
    PullRequest {
        since: None,
        object_types: Some(vec!["category".into()]),
        created_at: None,
        filter: None,
    }
}

/// PullRequest for initial expense sync: expenses from the last 3 months.
pub fn initial_pull_request() -> PullRequest {
    let since = months_ago_start(3);
    PullRequest {
        since: None,
        object_types: Some(vec!["expense".into()]),
        created_at: Some(vec![CreatedAtFilter::Gte(
            chrono::DateTime::parse_from_rfc3339(&format!("{since}T00:00:00Z"))
                .unwrap()
                .with_timezone(&chrono::Utc),
        )]),
        filter: None,
    }
}

/// PullRequest for a specific historical month (date filter on expense content).
pub fn historical_pull_request(year: i32, month: u32) -> PullRequest {
    let start = format!("{year}-{month:02}-01");
    let end = month_end(year, month);
    PullRequest {
        since: None,
        object_types: Some(vec!["expense".into()]),
        created_at: None,
        filter: Some(vec![vec![
            FilterCondition {
                path: "date".into(),
                operator: FilterOperator::Gte(serde_json::json!(start)),
            },
            FilterCondition {
                path: "date".into(),
                operator: FilterOperator::Lte(serde_json::json!(end)),
            },
        ]]),
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm_impl::*;

#[cfg(target_arch = "wasm32")]
mod wasm_impl {
    use std::rc::Rc;
    use rustend_client::Repository;
    use wasm_bindgen::{closure::Closure, JsCast};

    pub async fn trigger_sync(
        repo: Rc<Repository>,
    ) -> Result<rustend_client::types::SyncResult, String> {
        // Pull categories first (no created_at filter — seed categories are old).
        // repo.sync() auto-injects the stored cursor as `since` when since is None,
        // so on incremental syncs only new/updated categories are fetched.
        let cat_req = super::categories_pull_request();
        repo.sync("/api", cat_req)
            .await
            .map_err(|e| format!("{e:?}"))?;

        // Pull expenses with a 3-month created_at guard for the initial sync.
        // On subsequent syncs repo.sync() injects the cursor, making created_at redundant.
        let pull_req = super::initial_pull_request();
        repo.sync("/api", pull_req)
            .await
            .map_err(|e| format!("{e:?}"))
    }

    pub fn register_online_listener(repo: Rc<Repository>, on_sync: impl Fn() + 'static) {
        let window = web_sys::window().expect("no window");
        let closure = Closure::<dyn Fn()>::new(move || {
            let repo = repo.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = trigger_sync(repo).await;
            });
            on_sync();
        });
        window
            .add_event_listener_with_callback("online", closure.as_ref().unchecked_ref())
            .expect("failed to add online listener");
        closure.forget();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_end_january() {
        assert_eq!(month_end(2026, 1), "2026-01-31");
    }

    #[test]
    fn month_end_february_non_leap() {
        assert_eq!(month_end(2026, 2), "2026-02-28");
    }

    #[test]
    fn month_end_february_leap() {
        assert_eq!(month_end(2024, 2), "2024-02-29");
    }

    #[test]
    fn month_end_december() {
        assert_eq!(month_end(2026, 12), "2026-12-31");
    }

    #[test]
    fn historical_pull_has_date_filter() {
        let req = historical_pull_request(2025, 3);
        assert!(req.since.is_none());
        assert_eq!(req.object_types.as_deref(), Some(&["expense".to_string()][..]));
        let filter = req.filter.unwrap();
        assert_eq!(filter[0].len(), 2);
        assert!(matches!(filter[0][0].operator, FilterOperator::Gte(_)));
        assert!(matches!(filter[0][1].operator, FilterOperator::Lte(_)));
    }

    #[test]
    fn initial_pull_covers_expenses_only() {
        let req = initial_pull_request();
        let types = req.object_types.unwrap();
        assert!(types.contains(&"expense".to_string()));
        assert!(!types.contains(&"category".to_string()));
        // Must have a created_at filter to limit initial expense pull to 3 months.
        assert!(req.created_at.is_some());
    }

    #[test]
    fn categories_pull_has_no_date_filter() {
        let req = categories_pull_request();
        let types = req.object_types.unwrap();
        assert_eq!(types, vec!["category".to_string()]);
        assert!(req.created_at.is_none());
        assert!(req.since.is_none());
        assert!(req.filter.is_none());
    }
}
