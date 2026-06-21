use std::rc::Rc;
use leptos::prelude::*;
use sumptureg_core::{Category, Expense};
use rustend_client::{Repository, types::IndexRange};
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn Entry() -> impl IntoView {
    let repo_signal = use_context::<RwSignal<Option<Rc<Repository>>, LocalStorage>>()
        .expect("repository context");

    // Form state
    let (amount, set_amount)           = signal(String::new());
    let (currency, set_currency)       = signal("EUR".to_string());
    let (date, set_date)               = signal(today_str());
    let (category_id, set_category_id) = signal(String::new());
    let (error_msg, set_error_msg)     = signal(Option::<String>::None);
    let (saved, set_saved)             = signal(false);

    // Load categories from IndexedDB — LocalResource avoids Send/Sync bounds on Rc<Repository>
    let categories = LocalResource::new(move || async move {
        let repo = repo_signal.get();
        let Some(repo) = repo else { return vec![] };
        repo.query_by_index::<Category>("categories_by_name", IndexRange::All)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter_map(|v| {
                if let rustend_client::types::VersionContent::Active(cat) = v.content {
                    Some((v.object_id, cat.name))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let repo = repo_signal.get_untracked();
        let Some(repo) = repo else { return };

        let amount_val: f64 = match amount.get_untracked().trim().parse() {
            Ok(v) if v > 0.0 => v,
            _ => {
                set_error_msg.set(Some("Enter a valid positive amount.".into()));
                return;
            }
        };
        let cat_id = category_id.get_untracked();
        if cat_id.is_empty() {
            set_error_msg.set(Some("Select a category.".into()));
            return;
        }

        let expense = Expense {
            amount: amount_val,
            currency: currency.get_untracked(),
            date: date.get_untracked(),
            category_id: cat_id,
        };

        set_error_msg.set(None);

        spawn_local(async move {
            match repo.save("expense", &expense).await {
                Ok(_) => {
                    // Reset: amount and category clear; date and currency persist
                    set_amount.set(String::new());
                    set_category_id.set(String::new());
                    set_saved.set(true);
                    // Brief confirmation flash
                    gloo_timers::future::TimeoutFuture::new(1500).await;
                    set_saved.set(false);
                }
                Err(e) => set_error_msg.set(Some(format!("Save failed: {e:?}"))),
            }
        });
    };

    view! {
        <div class="entry-form">
            <h1>"Log Expense"</h1>
            {move || error_msg.get().map(|msg| view! { <p class="error">{msg}</p> })}
            {move || saved.get().then(|| view! { <p class="saved">"Saved!"</p> })}
            <form on:submit=on_submit>
                <label>
                    "Amount"
                    <input
                        type="number"
                        step="0.01"
                        min="0.01"
                        placeholder="0.00"
                        prop:value=amount
                        on:input=move |ev| set_amount.set(event_target_value(&ev))
                        required
                    />
                </label>
                <label>
                    "Currency"
                    <select
                        prop:value=currency
                        on:change=move |ev| set_currency.set(event_target_value(&ev))
                    >
                        <option value="EUR">"EUR"</option>
                        <option value="USD">"USD"</option>
                        <option value="GBP">"GBP"</option>
                        <option value="CHF">"CHF"</option>
                        <option value="JPY">"JPY"</option>
                    </select>
                </label>
                <label>
                    "Date"
                    <input
                        type="date"
                        prop:value=date
                        on:change=move |ev| set_date.set(event_target_value(&ev))
                        required
                    />
                </label>
                <label>
                    "Category"
                    <Suspense fallback=|| view! { <select disabled><option>"Loading…"</option></select> }>
                        {move || Suspend::new(async move {
                            let cats = categories.await;
                            if cats.is_empty() {
                                view! {
                                    <p class="notice">"Sync required to load categories."</p>
                                }.into_any()
                            } else {
                                view! {
                                    <select
                                        prop:value=category_id
                                        on:change=move |ev| set_category_id.set(event_target_value(&ev))
                                        required
                                    >
                                        <option value="">"— select —"</option>
                                        {cats.into_iter().map(|(id, name)| {
                                            let id_str = id.0.to_string();
                                            view! { <option value=id_str.clone()>{name}</option> }
                                        }).collect::<Vec<_>>()}
                                    </select>
                                }.into_any()
                            }
                        })}
                    </Suspense>
                </label>
                <button type="submit">"Save"</button>
            </form>
            <p><a href="/categories">"+ New category"</a></p>
        </div>
    }
}

fn today_str() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}
