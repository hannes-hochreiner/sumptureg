pub mod app;
pub mod components;
pub mod pages;
pub mod repository;
pub mod sync;

use app::App;

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
