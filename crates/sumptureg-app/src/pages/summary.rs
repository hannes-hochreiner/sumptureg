use std::rc::Rc;
use std::collections::HashMap;
use leptos::prelude::*;
use rustend_client::{Repository, types::{IndexRange, VersionContent}};
use sumptureg_core::{Category, Expense};

/// Returns (year, month) for the month 2 full months before today,
/// i.e. the oldest month that is within the 3-month offline window.
fn window_cutoff() -> (i32, u32) {
    let today = chrono::Utc::now().date_naive();
    let mut year = today.year() as i32;
    let mut month = today.month() as i32 - 2;
    while month <= 0 {
        month += 12;
        year -= 1;
    }
    (year, month as u32)
}

fn is_within_window(year: i32, month: u32) -> bool {
    let (cy, cm) = window_cutoff();
    (year, month) >= (cy, cm)
}

use chrono::Datelike;

#[component]
pub fn Summary() -> impl IntoView {
    let repo_signal = use_context::<RwSignal<Option<Rc<Repository>>, LocalStorage>>()
        .expect("repository context");

    let today = chrono::Utc::now().date_naive();
    let (view_year, set_view_year)   = signal(today.year() as i32);
    let (view_month, set_view_month) = signal(today.month());

    let go_prev = move |_| {
        let y = view_year.get_untracked();
        let m = view_month.get_untracked();
        if m == 1 {
            set_view_year.set(y - 1);
            set_view_month.set(12);
        } else {
            set_view_month.set(m - 1);
        }
    };

    let go_next = move |_| {
        let y = view_year.get_untracked();
        let m = view_month.get_untracked();
        if m == 12 {
            set_view_year.set(y + 1);
            set_view_month.set(1);
        } else {
            set_view_month.set(m + 1);
        }
    };

    // Load expenses for the viewed month — uses LocalResource to avoid Send bounds on Rc<Repository>
    let expenses = LocalResource::new(move || {
        let repo_opt = repo_signal.get();
        let year = view_year.get();
        let month = view_month.get();
        async move {
            let Some(repo) = repo_opt else { return vec![] };

            // If the month is outside the 3-month window, fetch it first.
            if !is_within_window(year, month) {
                let pull = crate::sync::historical_pull_request(year, month);
                let _ = repo.sync("/api", pull).await;
            }

            let start = format!("{year}-{month:02}-01");
            let end   = crate::sync::month_end(year, month);
            repo.query_by_index::<Expense>(
                "expenses_by_date",
                IndexRange::Bounds {
                    lower:           serde_json::json!(start),
                    lower_inclusive: true,
                    upper:           serde_json::json!(end),
                    upper_inclusive: true,
                },
            )
            .await
            .unwrap_or_default()
        }
    });

    // Load categories for name lookup — refreshes whenever the repo changes
    let categories = LocalResource::new(move || {
        let repo_opt = repo_signal.get();
        async move {
            let Some(repo) = repo_opt else { return HashMap::new() };
            repo.query_by_index::<Category>("categories_by_name", IndexRange::All)
                .await
                .unwrap_or_default()
                .into_iter()
                .filter_map(|v| {
                    if let VersionContent::Active(cat) = v.content {
                        Some((v.object_id.0.to_string(), cat.name))
                    } else {
                        None
                    }
                })
                .collect::<HashMap<_, _>>()
        }
    });

    view! {
        <div class="summary">
            <div class="month-nav">
                <button on:click=go_prev>"◀"</button>
                <h2>{move || format!("{}-{:02}", view_year.get(), view_month.get())}</h2>
                <button on:click=go_next>"▶"</button>
            </div>
            <Suspense fallback=|| view! { <p>"Loading…"</p> }>
                {move || Suspend::new(async move {
                    let exps = expenses.await;
                    let cats = categories.await;

                    // Group: currency → category_name → total
                    let mut by_currency: HashMap<String, HashMap<String, f64>> = HashMap::new();
                    for v in exps.iter() {
                        if let VersionContent::Active(exp) = &v.content {
                            let cat_name = cats
                                .get(&exp.category_id)
                                .cloned()
                                .unwrap_or_else(|| exp.category_id.clone());
                            *by_currency
                                .entry(exp.currency.clone())
                                .or_default()
                                .entry(cat_name)
                                .or_default() += exp.amount;
                        }
                    }

                    if by_currency.is_empty() {
                        return view! { <p>"No expenses this month."</p> }.into_any();
                    }

                    let mut currencies: Vec<_> = by_currency.into_iter().collect();
                    currencies.sort_by_key(|(c, _)| c.clone());

                    view! {
                        <div class="currency-sections">
                            {currencies.into_iter().map(|(currency, cat_totals)| {
                                let mut rows: Vec<_> = cat_totals.into_iter().collect();
                                rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                                let total: f64 = rows.iter().map(|(_, v)| v).sum();
                                let cur = currency.clone();
                                view! {
                                    <section>
                                        <h3>{currency.clone()}</h3>
                                        <table>
                                            {rows.into_iter().map(|(cat, amt)| {
                                                let cur2 = cur.clone();
                                                view! {
                                                    <tr>
                                                        <td>{cat}</td>
                                                        <td class="amount">{format!("{:.2}", amt)}" "{cur2}</td>
                                                    </tr>
                                                }
                                            }).collect::<Vec<_>>()}
                                            <tr class="total">
                                                <td>"Total"</td>
                                                <td class="amount">{format!("{:.2}", total)}" "{cur.clone()}</td>
                                            </tr>
                                        </table>
                                    </section>
                                }
                            }).collect::<Vec<_>>()}
                        </div>
                    }.into_any()
                })}
            </Suspense>
        </div>
    }
}
