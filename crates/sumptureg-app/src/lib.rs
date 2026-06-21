pub mod app;
pub mod components;
pub mod pages;
pub mod repository;
pub mod sync;

use std::rc::Rc;
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;
use app::App;

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(move || {
        // Repository is opened async after mount; provided via context signal.
        // Uses LocalStorage because Rc<Repository> is not Send + Sync.
        let repo_signal: RwSignal<Option<Rc<rustend_client::Repository>>, LocalStorage> =
            RwSignal::new_local(None);
        provide_context(repo_signal);

        let conflict_count: RwSignal<u32, LocalStorage> = RwSignal::new_local(0u32);
        provide_context(conflict_count);

        spawn_local(async move {
            match repository::open_repository().await {
                Ok(repo) => {
                    let repo = Rc::new(repo);
                    repo_signal.set(Some(repo.clone()));
                    // Initial sync on open
                    #[cfg(target_arch = "wasm32")]
                    {
                        let _ = sync::trigger_sync(repo.clone()).await;
                        // Count conflicts after sync and update badge
                        let count = count_conflicts(repo.clone()).await;
                        conflict_count.set(count);
                        // Register listener for reconnects
                        sync::register_online_listener(repo.clone(), move || {
                            let repo2 = repo.clone();
                            spawn_local(async move {
                                let _ = sync::trigger_sync(repo2.clone()).await;
                                let count = count_conflicts(repo2).await;
                                conflict_count.set(count);
                            });
                        });
                    }
                }
                Err(e) => {
                    leptos::logging::error!("Failed to open repository: {:?}", e);
                }
            }
        });

        view! { <App /> }
    });
}

#[cfg(target_arch = "wasm32")]
async fn count_conflicts(repo: Rc<rustend_client::Repository>) -> u32 {
    use rustend_client::types::IndexRange;
    use rustend_core::ObjectId;
    use std::collections::HashSet;

    let mut count = 0u32;

    // Count expense conflicts
    if let Ok(expenses) = repo
        .query_by_index::<sumptureg_core::Expense>("expenses_by_date", IndexRange::All)
        .await
    {
        let mut seen: HashSet<ObjectId> = HashSet::new();
        for v in expenses {
            if seen.insert(v.object_id) {
                let versions = repo
                    .get::<sumptureg_core::Expense>(v.object_id)
                    .await
                    .unwrap_or_default();
                if versions.len() > 1 {
                    count += 1;
                }
            }
        }
    }

    // Count category conflicts
    if let Ok(categories) = repo
        .query_by_index::<sumptureg_core::Category>("categories_by_name", IndexRange::All)
        .await
    {
        let mut seen: HashSet<ObjectId> = HashSet::new();
        for v in categories {
            if seen.insert(v.object_id) {
                let versions = repo
                    .get::<sumptureg_core::Category>(v.object_id)
                    .await
                    .unwrap_or_default();
                if versions.len() > 1 {
                    count += 1;
                }
            }
        }
    }

    count
}
