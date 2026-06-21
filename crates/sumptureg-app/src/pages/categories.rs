use std::rc::Rc;
use leptos::prelude::*;
use sumptureg_core::Category;
use rustend_client::{Repository, types::{IndexRange, VersionContent}};
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn Categories() -> impl IntoView {
    let repo_signal = use_context::<RwSignal<Option<Rc<Repository>>, LocalStorage>>()
        .expect("repository context");

    let (new_name, set_new_name) = signal(String::new());
    let (error_msg, set_error_msg) = signal(Option::<String>::None);
    let (saved, set_saved) = signal(false);
    let refresh_counter = RwSignal::new(0u32);

    // LocalResource avoids Send/Sync bounds on Rc<Repository>
    let categories = LocalResource::new(move || {
        let repo_opt = repo_signal.get();
        let _refresh = refresh_counter.get();
        async move {
            let Some(repo) = repo_opt else { return vec![] };
            let mut cats: Vec<String> = repo
                .query_by_index::<Category>("categories_by_name", IndexRange::All)
                .await
                .unwrap_or_default()
                .into_iter()
                .filter_map(|v| {
                    if let VersionContent::Active(c) = v.content {
                        Some(c.name)
                    } else {
                        None
                    }
                })
                .collect();
            cats.sort();
            cats
        }
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let name = new_name.get_untracked().trim().to_string();
        if name.is_empty() {
            set_error_msg.set(Some("Name cannot be empty.".into()));
            return;
        }
        let repo = repo_signal.get_untracked();
        let Some(repo) = repo else { return };
        let category = Category { name };
        set_error_msg.set(None);

        spawn_local(async move {
            match repo.save("category", &category).await {
                Ok(_) => {
                    set_new_name.set(String::new());
                    set_saved.set(true);
                    refresh_counter.update(|n| *n += 1);
                    gloo_timers::future::TimeoutFuture::new(1500).await;
                    set_saved.set(false);
                }
                Err(e) => set_error_msg.set(Some(format!("Save failed: {e:?}"))),
            }
        });
    };

    view! {
        <div class="categories">
            <h1>"Categories"</h1>
            {move || error_msg.get().map(|msg| view! { <p class="error">{msg}</p> })}
            {move || saved.get().then(|| view! { <p class="saved">"Category added!"</p> })}
            <form on:submit=on_submit>
                <label>
                    "New category"
                    <input
                        type="text"
                        placeholder="Category name"
                        prop:value=new_name
                        on:input=move |ev| set_new_name.set(event_target_value(&ev))
                        required
                    />
                </label>
                <button type="submit">"Add"</button>
            </form>
            <Suspense fallback=|| view! { <p>"Loading…"</p> }>
                {move || Suspend::new(async move {
                    let cats = categories.await;
                    if cats.is_empty() {
                        view! { <p class="notice">"No categories yet."</p> }.into_any()
                    } else {
                        view! {
                            <ul>
                                {cats.into_iter()
                                    .map(|name| view! { <li>{name}</li> })
                                    .collect::<Vec<_>>()}
                            </ul>
                        }.into_any()
                    }
                })}
            </Suspense>
        </div>
    }
}
