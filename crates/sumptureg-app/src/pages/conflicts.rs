use std::rc::Rc;
use leptos::prelude::*;
use rustend_client::{Repository, types::{IndexRange, ObjectVersion, VersionContent}};
use rustend_core::ObjectId;
use sumptureg_core::{Expense, Category};
use wasm_bindgen_futures::spawn_local;

#[derive(Clone)]
struct ConflictedExpense {
    object_id: ObjectId,
    versions: Vec<ObjectVersion<Expense>>,
}

#[derive(Clone)]
struct ConflictedCategory {
    object_id: ObjectId,
    versions: Vec<ObjectVersion<Category>>,
}

#[derive(Clone, Default)]
struct ConflictList {
    expenses: Vec<ConflictedExpense>,
    categories: Vec<ConflictedCategory>,
}

#[component]
pub fn Conflicts() -> impl IntoView {
    let repo_signal = use_context::<RwSignal<Option<Rc<Repository>>, LocalStorage>>()
        .expect("repository context");
    let conflict_count = use_context::<RwSignal<u32, LocalStorage>>()
        .unwrap_or_else(|| RwSignal::new_local(0u32));
    let refresh = RwSignal::new(0u32);

    let conflicts = LocalResource::new(move || async move {
        let _refresh = refresh.get();
        let repo = repo_signal.get();
        let Some(repo) = repo else {
            return ConflictList::default();
        };

        // Collect expense conflicts
        let all_expenses = repo
            .query_by_index::<Expense>("expenses_by_date", IndexRange::All)
            .await
            .unwrap_or_default();
        let mut seen: std::collections::HashSet<ObjectId> = Default::default();
        let mut conflicted_expenses: Vec<ConflictedExpense> = vec![];
        for v in all_expenses {
            if seen.insert(v.object_id) {
                let versions = repo.get::<Expense>(v.object_id).await.unwrap_or_default();
                if versions.len() > 1 {
                    conflicted_expenses.push(ConflictedExpense { object_id: v.object_id, versions });
                }
            }
        }

        // Collect category conflicts
        let all_categories = repo
            .query_by_index::<Category>("categories_by_name", IndexRange::All)
            .await
            .unwrap_or_default();
        let mut seen_cats: std::collections::HashSet<ObjectId> = Default::default();
        let mut conflicted_categories: Vec<ConflictedCategory> = vec![];
        for v in all_categories {
            if seen_cats.insert(v.object_id) {
                let versions = repo.get::<Category>(v.object_id).await.unwrap_or_default();
                if versions.len() > 1 {
                    conflicted_categories.push(ConflictedCategory { object_id: v.object_id, versions });
                }
            }
        }

        ConflictList { expenses: conflicted_expenses, categories: conflicted_categories }
    });

    Effect::new(move |_| {
        if let Some(list) = conflicts.get() {
            let total = (list.expenses.len() + list.categories.len()) as u32;
            conflict_count.set(total);
        }
    });

    view! {
        <div class="conflicts">
            <h1>"Conflicts"</h1>
            <Suspense fallback=|| view! { <p>"Loading\u{2026}"</p> }>
                {move || {
                    let list = conflicts.get().unwrap_or_default();
                    let expense_items = list.expenses.clone();
                    let category_items = list.categories.clone();
                    if expense_items.is_empty() && category_items.is_empty() {
                        return view! { <p>"No conflicts. \u{2713}"</p> }.into_any();
                    }
                    let total = expense_items.len() + category_items.len();
                    view! {
                        <p class="notice">{total}" conflict(s) need resolution."</p>
                        {expense_items.into_iter().map(|conflict| {
                            let repo = repo_signal.get_untracked();
                            view! {
                                <ExpenseConflictItem
                                    conflict=conflict
                                    on_resolved=move || refresh.update(|n| *n += 1)
                                    repo=repo
                                />
                            }
                        }).collect::<Vec<_>>()}
                        {category_items.into_iter().map(|conflict| {
                            let repo = repo_signal.get_untracked();
                            view! {
                                <CategoryConflictItem
                                    conflict=conflict
                                    on_resolved=move || refresh.update(|n| *n += 1)
                                    repo=repo
                                />
                            }
                        }).collect::<Vec<_>>()}
                    }.into_any()
                }}
            </Suspense>
        </div>
    }
}

#[component]
fn ExpenseConflictItem(
    conflict: ConflictedExpense,
    on_resolved: impl Fn() + 'static + Clone,
    repo: Option<Rc<Repository>>,
) -> impl IntoView {
    let (chosen_idx, set_chosen_idx) = signal(0usize);

    let versions = conflict.versions.clone();
    let object_id = conflict.object_id;

    let resolve = {
        let versions = versions.clone();
        let repo = repo.clone();
        let on_resolved = on_resolved.clone();
        move |_| {
            let idx = chosen_idx.get_untracked();
            let chosen = &versions[idx];
            let content = match &chosen.content {
                VersionContent::Active(e) => VersionContent::Active(e.clone()),
                VersionContent::Deleted => VersionContent::Deleted,
            };
            let parents: Vec<rustend_core::RevisionId> =
                versions.iter().map(|v| v.revision_id).collect();
            let repo = repo.clone();
            let on_resolved = on_resolved.clone();
            spawn_local(async move {
                let Some(repo) = repo else { return };
                let _ = repo
                    .resolve_conflict(object_id, &parents, content)
                    .await;
                on_resolved();
            });
        }
    };

    view! {
        <div class="conflict-item">
            <h3>"Expense conflict ("{object_id.0.to_string()}")"</h3>
            <div class="versions">
                {versions.iter().enumerate().map(|(i, v)| {
                    let is_chosen = move || chosen_idx.get() == i;
                    let label = match &v.content {
                        VersionContent::Active(e) => format!(
                            "{} {} \u{2014} {} \u{2014} {}",
                            e.amount, e.currency, e.date, e.category_id
                        ),
                        VersionContent::Deleted => "(deleted)".into(),
                    };
                    view! {
                        <label class=move || if is_chosen() { "version chosen" } else { "version" }>
                            <input
                                type="radio"
                                name=object_id.0.to_string()
                                prop:checked=is_chosen
                                on:change=move |_| set_chosen_idx.set(i)
                            />
                            {label}
                        </label>
                    }
                }).collect::<Vec<_>>()}
            </div>
            <button on:click=resolve>"Resolve with chosen version"</button>
        </div>
    }
}

#[component]
fn CategoryConflictItem(
    conflict: ConflictedCategory,
    on_resolved: impl Fn() + 'static + Clone,
    repo: Option<Rc<Repository>>,
) -> impl IntoView {
    let (chosen_idx, set_chosen_idx) = signal(0usize);

    let versions = conflict.versions.clone();
    let object_id = conflict.object_id;

    let resolve = {
        let versions = versions.clone();
        let repo = repo.clone();
        let on_resolved = on_resolved.clone();
        move |_| {
            let idx = chosen_idx.get_untracked();
            let chosen = &versions[idx];
            let content = match &chosen.content {
                VersionContent::Active(c) => VersionContent::Active(c.clone()),
                VersionContent::Deleted => VersionContent::Deleted,
            };
            let parents: Vec<rustend_core::RevisionId> =
                versions.iter().map(|v| v.revision_id).collect();
            let repo = repo.clone();
            let on_resolved = on_resolved.clone();
            spawn_local(async move {
                let Some(repo) = repo else { return };
                let _ = repo
                    .resolve_conflict(object_id, &parents, content)
                    .await;
                on_resolved();
            });
        }
    };

    view! {
        <div class="conflict-item">
            <h3>"Category conflict ("{object_id.0.to_string()}")"</h3>
            <div class="versions">
                {versions.iter().enumerate().map(|(i, v)| {
                    let is_chosen = move || chosen_idx.get() == i;
                    let label = match &v.content {
                        VersionContent::Active(c) => format!("\"{}\"", c.name),
                        VersionContent::Deleted => "(deleted)".into(),
                    };
                    view! {
                        <label class=move || if is_chosen() { "version chosen" } else { "version" }>
                            <input
                                type="radio"
                                name=object_id.0.to_string()
                                prop:checked=is_chosen
                                on:change=move |_| set_chosen_idx.set(i)
                            />
                            {label}
                        </label>
                    }
                }).collect::<Vec<_>>()}
            </div>
            <button on:click=resolve>"Resolve with chosen version"</button>
        </div>
    }
}
