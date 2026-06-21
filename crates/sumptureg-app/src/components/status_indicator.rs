use leptos::prelude::*;

#[derive(Clone, PartialEq)]
pub enum SyncStatus {
    Idle,
    Pending(u32),
    Syncing,
    Error(String),
}

#[component]
pub fn StatusIndicator(status: ReadSignal<SyncStatus>) -> impl IntoView {
    let label = move || match status.get() {
        SyncStatus::Idle => "Synced".to_string(),
        SyncStatus::Pending(n) => format!("{n} pending"),
        SyncStatus::Syncing => "Syncing".to_string(),
        SyncStatus::Error(msg) => format!("Error: {msg}"),
    };
    view! { <span class="sync-status">{label}</span> }
}
