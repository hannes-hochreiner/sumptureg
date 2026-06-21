# Task 10 Report: Conflict Resolution UI

## Status: DONE

## Commits
- `821f458` feat: implement conflict resolution UI with manual version selection
- (fix commit — see below)

## Tests
`trunk build` — success, no warnings (0 errors, 0 warnings in app code)
`cargo test -p sumptureg-app` — 6 passed, 0 failed

## What was done (original)

### conflicts.rs (full rewrite)
- Implemented `Conflicts` component using `LocalResource::new` (matching the established non-Send/Rc pattern from `entry.rs`)
- Loads all expenses via `query_by_index`, deduplicates object IDs, fetches each via `repo.get()`, filters those with `len() > 1` (conflicts)
- Uses `Effect::new` to update the nav badge count (`WriteSignal<u32>` from context) whenever the local resource resolves
- Refresh trigger: `RwSignal<u32>` incremented after each resolve causes the `LocalResource` to re-run

### ConflictItem component
- Radio buttons for each version head, label shows `amount currency — date — category_id` (or "(deleted)")
- "Resolve with chosen version" button calls `repo.resolve_conflict(object_id, &all_parent_revision_ids, chosen_content)` via `spawn_local`
- Calls `on_resolved()` callback after async resolution, triggering list refresh

### app.rs
- Added `let (conflict_count, set_conflict_count) = signal(0u32);`
- `provide_context(set_conflict_count)` makes `WriteSignal<u32>` available to `Conflicts`
- Nav "Conflicts" link conditionally renders `<span class="badge">{count}</span>` when count > 0

### lib.rs
- No functional changes; a draft `count_conflicts` helper was added then removed (unused — badge is driven reactively from the ConflictsPage itself)

## Fixes applied (Task 10 follow-up)

### Fix 1: `refresh` signal not tracked inside `LocalResource`
- Added `let _refresh = refresh.get();` as the first line of the `LocalResource::new` closure in `conflicts.rs`
- This registers `refresh` as a reactive dependency so the resource re-fetches after each resolve

### Fix 2: Category conflicts not detected
- Extended the `LocalResource` closure in `conflicts.rs` to also query `categories_by_name`
- Added `ConflictedCategory` struct and `CategoryConflictItem` component (radio-button resolution, same pattern as expenses)
- `ConflictList` struct groups `expenses: Vec<ConflictedExpense>` and `categories: Vec<ConflictedCategory>`
- Total `conflict_count` includes both expense and category conflicts
- UI renders expense conflicts then category conflicts, each with their own section heading

### Fix 3: Badge count wiring for post-sync
- `lib.rs`: created `RwSignal<u32, LocalStorage>` (`conflict_count`) before mounting and provided as context
- `app.rs`: removed `signal(0u32)` / `WriteSignal` approach; reads `RwSignal<u32, LocalStorage>` from context instead
- `conflicts.rs`: uses `use_context::<RwSignal<u32, LocalStorage>>()` and calls `.set(total)` after computing conflicts
- `lib.rs`: added `#[cfg(target_arch = "wasm32")] async fn count_conflicts(repo)` helper that queries both expense and category indices; called after initial sync and after each reconnect-triggered sync to keep the badge live

### Fix 4: Minor cleanup
- Removed spurious blank line from `lib.rs` between module declarations and use block
- Removed comment from `Effect::new` line in `conflicts.rs`
