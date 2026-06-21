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

        spawn_local(async move {
            match repository::open_repository().await {
                Ok(repo) => {
                    let repo = Rc::new(repo);
                    repo_signal.set(Some(repo.clone()));
                    // Initial sync on open
                    #[cfg(target_arch = "wasm32")]
                    {
                        let _ = sync::trigger_sync(repo.clone()).await;
                        // Register listener for reconnects
                        sync::register_online_listener(repo, move || {});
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
