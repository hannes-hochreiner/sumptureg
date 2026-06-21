use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes, A},
    path,
};
use crate::{
    components::status_indicator::{StatusIndicator, SyncStatus},
    pages::{categories::Categories, conflicts::Conflicts, entry::Entry, summary::Summary},
};

#[component]
pub fn App() -> impl IntoView {
    let (sync_status, set_sync_status) = signal(SyncStatus::Idle);
    provide_context(set_sync_status);

    let conflict_count = use_context::<RwSignal<u32, LocalStorage>>()
        .unwrap_or_else(|| RwSignal::new_local(0u32));

    view! {
        <Router>
            <nav class="bottom-nav">
                <A href="/">"Entry"</A>
                <A href="/summary">"Summary"</A>
                <A href="/conflicts">
                    "Conflicts"
                    {move || (conflict_count.get() > 0).then(|| view! {
                        <span class="badge">{conflict_count.get()}</span>
                    })}
                </A>
                <StatusIndicator status=sync_status />
            </nav>
            <main>
                <Routes fallback=|| view! { <p>"Not found"</p> }>
                    <Route path=path!("/") view=Entry />
                    <Route path=path!("/summary") view=Summary />
                    <Route path=path!("/categories") view=Categories />
                    <Route path=path!("/conflicts") view=Conflicts />
                </Routes>
            </main>
        </Router>
    }
}
