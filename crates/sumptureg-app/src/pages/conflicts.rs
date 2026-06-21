use std::rc::Rc;
use leptos::prelude::*;
use rustend_client::{Repository, types::{IndexRange, ObjectVersion, VersionContent}};
use rustend_core::ObjectId;
use sumptureg_core::Expense;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone)]
struct ConflictedExpense {
    object_id: ObjectId,
    versions: Vec<ObjectVersion<Expense>>,
}

#[component]
pub fn Conflicts() -> impl IntoView {
    let repo_signal = use_context::<RwSignal<Option<Rc<Repository>>, LocalStorage>>()
        .expect("repository context");
    let conflict_count_setter = use_context::<WriteSignal<u32>>();
    let refresh = RwSignal::new(0u32);

    let conflicts = LocalResource::new(move || async move {
        let repo = repo_signal.get();
        let Some(repo) = repo else { return vec![] };
        let all = repo
            .query_by_index::<Expense>("expenses_by_date", IndexRange::All)
            .await
            .unwrap_or_default();

        // Collect unique object_ids, then re-fetch each to get all heads
        let mut seen: std::collections::HashSet<ObjectId> = Default::default();
        let mut conflicted: Vec<ConflictedExpense> = vec![];
        for v in all {
            if seen.insert(v.object_id) {
                let versions = repo.get::<Expense>(v.object_id).await.unwrap_or_default();
                if versions.len() > 1 {
                    conflicted.push(ConflictedExpense { object_id: v.object_id, versions });
                }
            }
        }
        conflicted
    });

    // Update the conflict count badge in the nav whenever we load conflicts
    Effect::new(move |_| {
        if let Some(setter) = conflict_count_setter {
            if let Some(items) = conflicts.get() {
                setter.set(items.len() as u32);
            }
        }
    });

    view! {
        <div class="conflicts">
            <h1>"Conflicts"</h1>
            <Suspense fallback=|| view! { <p>"Loading\u{2026}"</p> }>
                {move || {
                    let items = conflicts.get().unwrap_or_default();
                    if items.is_empty() {
                        return view! { <p>"No conflicts. \u{2713}"</p> }.into_any();
                    }
                    view! {
                        <p class="notice">{items.len()}" conflict(s) need resolution."</p>
                        {items.into_iter().map(|conflict| {
                            let repo = repo_signal.get_untracked();
                            view! {
                                <ConflictItem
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
fn ConflictItem(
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
