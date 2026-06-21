# Final Fixes Review Report

Date: 2026-06-21

## Fix 1 — Categories never reach the client on initial sync

**Root cause confirmed:** `initial_pull_request()` applied a `created_at >= 3 months ago` filter to both `expense` and `category` object types. Seed categories timestamped `2026-01-01` are ~6 months old and were silently excluded.

**Changes made (`crates/sumptureg-app/src/sync.rs`):**

- Added `categories_pull_request()`: pulls `category` objects with no `created_at` filter and `since: None`. The `Repository::sync()` method auto-injects the stored transaction cursor as `since` on subsequent calls, so this is both a correct initial pull and a correct incremental pull.
- Modified `initial_pull_request()`: now pulls `expense` only (removed `"category"` from `object_types`), keeping the 3-month `created_at` filter for the initial expense pull.
- Modified `trigger_sync()` in `wasm_impl`: now calls `repo.sync("/api", categories_pull_request())` first, then `repo.sync("/api", initial_pull_request())`. Both `lib.rs` sync invocations (startup and online-listener) go through `trigger_sync`, so no changes were needed in `lib.rs`.
- Updated tests: renamed `initial_pull_covers_both_types` to `initial_pull_covers_expenses_only` (now asserts categories absent, `created_at` present); added `categories_pull_has_no_date_filter`.

## Fix 2 — Incremental sync cursor never used

**API investigation:** `rustend_client::Repository` does NOT expose a public method to read the stored sync cursor (no `get_sync_cursor()`, `sync_state()`, or similar). The cursor is stored in IndexedDB under `sync_state` and is only read internally.

**However**, `Repository::sync()` already auto-injects the cursor (lines 359-362 of `repository.rs`):

```rust
if pull_params.since.is_none() {
    let (_, _, last_txn) = sync_state::read_sync_state(&self.db).await?;
    pull_params.since = last_txn;
}
```

This means any `PullRequest` with `since: None` automatically becomes an incremental pull on subsequent calls once a `up_to_transaction` has been stored. No workaround was needed — the split into two `repo.sync()` calls in Fix 1 already achieves correct incremental behavior for both categories and expenses.

**No workaround implemented** — the existing `sync()` cursor injection is sufficient. The `created_at` filter on `initial_pull_request()` becomes redundant (but harmless) on incremental syncs because `since` takes precedence in server-side filtering.

## Fix 3 — Remove unused direct dependencies

**Verification:**
- `grep -r "gloo_net" crates/sumptureg-app/src/` → no results
- `grep -r "js_sys" crates/sumptureg-app/src/` → no results

**Changes made (`crates/sumptureg-app/Cargo.toml`):**
- Removed `gloo-net = { version = "0.7", features = ["http", "json"] }`
- Removed `js-sys = "0.3"`

Note: `rustend-client` itself depends on `gloo-net` internally; removing it from `sumptureg-app`'s direct dependencies does not break the build.

## Test Results

```
cargo test -p sumptureg-app
running 7 tests
test sync::tests::categories_pull_has_no_date_filter ... ok
test sync::tests::month_end_december ... ok
test sync::tests::month_end_february_non_leap ... ok
test sync::tests::historical_pull_has_date_filter ... ok
test sync::tests::month_end_february_leap ... ok
test sync::tests::initial_pull_covers_expenses_only ... ok
test sync::tests::month_end_january ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

```
trunk build
✅ success
```
