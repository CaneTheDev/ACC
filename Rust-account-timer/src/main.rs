#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;
mod models;
mod state;

use arboard::Clipboard;
use db::Database;
use models::{format_duration_label, sort_accounts, SortOption};
use slint::{ModelRc, RenderingState, Timer, TimerMode, VecModel, Weak};
use state::{duration_to_index, index_to_duration, AppState, PendingConfirm, PendingDurationTarget};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

slint::include_modules!();

fn show_toast(ui: &MainWindow, state: &AppState, title: &str, msg: &str, kind: i32) {
    ui.set_toast_title(title.into());
    ui.set_toast_message(msg.into());
    ui.set_toast_kind(kind);
    ui.set_toast_visible(true);

    let ui_weak: Weak<MainWindow> = ui.as_weak();
    state.toast_timer.start(
        TimerMode::SingleShot,
        Duration::from_millis(3500),
        move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_toast_visible(false);
            }
        },
    );
}

fn sync_ui(ui: &MainWindow, state: &AppState) {
    // Sidebar lists
    let list_items: Vec<AccountListItem> = state
        .lists
        .iter()
        .map(|l| {
            let count = l.accounts.len();
            AccountListItem {
                id: l.id as i32,
                name: l.name.clone().into(),
                account_count_text: if count == 1 {
                    "1 account".into()
                } else {
                    format!("{count} accounts").into()
                },
                selected: Some(l.id) == state.selected_list_id,
            }
        })
        .collect();
    ui.set_lists(ModelRc::new(VecModel::from(list_items)));

    ui.set_search_query(state.search_query.clone().into());
    let query = state.search_query.trim().to_lowercase();
    let is_filtering = !query.is_empty();
    ui.set_is_filtering(is_filtering);

    let (sort_opt, sort_desc) = state.current_sort();
    ui.set_sort_index(sort_opt as i32);
    ui.set_sort_descending(sort_desc);

    if let Some(list) = state.selected_list() {
        ui.set_has_selected_list(true);
        ui.set_selected_list_id(list.id as i32);
        ui.set_selected_list_name(list.name.clone().into());
        let total = list.accounts.len();
        ui.set_selected_list_count_text(if total == 1 {
            "1 account".into()
        } else {
            format!("{total} accounts").into()
        });
        ui.set_total_account_count(total as i32);

        let global_days = list.global_reset_duration_days.unwrap_or(7);
        let global_idx = duration_to_index(global_days);
        ui.set_global_duration_index(global_idx);
        ui.set_global_custom_label(if global_idx == 3 {
            format!("Custom ({global_days} days)").into()
        } else {
            "Custom...".into()
        });

        let mut filtered: Vec<_> = list
            .accounts
            .iter()
            .filter(|a| !is_filtering || a.email.to_lowercase().contains(&query))
            .collect();

        sort_accounts(&mut filtered, sort_opt, sort_desc);

        ui.set_search_status_text(if is_filtering {
            format!("{} of {} matching", filtered.len(), total).into()
        } else {
            "".into()
        });

        let account_items: Vec<AccountItem> = filtered
            .into_iter()
            .map(|a| {
                let eff_days = a.effective_duration_days(list.global_reset_duration_days);
                AccountItem {
                    id: a.id as i32,
                    email: a.email.clone().into(),
                    status_text: a.status_text().into(),
                    status_kind: a.status_rank(),
                    duration_label: format_duration_label(eff_days).into(),
                    duration_index: duration_to_index(eff_days),
                    is_available: a.is_available(),
                    is_suspended: a.is_suspended,
                    is_selected: state.selected_account_ids.contains(&a.id),
                }
            })
            .collect();
        ui.set_accounts(ModelRc::new(VecModel::from(account_items)));
    } else {
        ui.set_has_selected_list(false);
        ui.set_selected_list_id(-1);
        ui.set_selected_list_name("".into());
        ui.set_selected_list_count_text("".into());
        ui.set_total_account_count(0);
        ui.set_search_status_text("".into());
        ui.set_accounts(ModelRc::new(VecModel::from(Vec::<AccountItem>::new())));
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    ui.set_app_version(format!("v{}", env!("APP_VERSION")).into());
    ui.set_db_path_text(db::database_path().display().to_string().into());

    // Optional FPS counter (disabled by default, zero overhead when off)
    let fps_enabled = Arc::new(AtomicBool::new(false));
    let frame_count = Arc::new(AtomicU32::new(0));
    {
        let fps_enabled = Arc::clone(&fps_enabled);
        let frame_count = Arc::clone(&frame_count);
        let _ = ui.window().set_rendering_notifier(move |state, _graphics_api| {
            if matches!(state, RenderingState::BeforeRendering)
                && fps_enabled.load(Ordering::Relaxed)
            {
                frame_count.fetch_add(1, Ordering::Relaxed);
            }
        });
    }
    let fps_timer = Rc::new(Timer::default());
    let fps_last_tick = Rc::new(RefCell::new(Instant::now()));

    let db = match Database::open() {
        Ok(db) => db,
        Err(err) => {
            eprintln!("Failed to open database: {err}");
            std::process::exit(1);
        }
    };

    let state = Rc::new(RefCell::new(AppState::new(db)));
    {
        let mut s = state.borrow_mut();
        s.reload(None);
        sync_ui(&ui, &s);
    }

    // Periodic timer to refresh countdown strings every 60 seconds
    let refresh_timer = Timer::default();
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        refresh_timer.start(TimerMode::Repeated, Duration::from_secs(60), move || {
            if let Some(ui) = ui_weak.upgrade() {
                sync_ui(&ui, &state.borrow());
            }
        });
    }

    // Sidebar toggle
    {
        let ui_weak = ui.as_weak();
        ui.on_toggle_sidebar(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_sidebar_open(!ui.get_sidebar_open());
            }
        });
    }

    // Settings page toggle
    {
        let ui_weak = ui.as_weak();
        ui.on_toggle_settings(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_show_settings(!ui.get_show_settings());
            }
        });
    }

    // FPS counter toggle (disabled by default)
    {
        let ui_weak = ui.as_weak();
        let fps_enabled = Arc::clone(&fps_enabled);
        let frame_count = Arc::clone(&frame_count);
        let fps_timer = Rc::clone(&fps_timer);
        let fps_last_tick = Rc::clone(&fps_last_tick);
        ui.on_toggle_fps(move |enabled| {
            fps_enabled.store(enabled, Ordering::Relaxed);
            frame_count.store(0, Ordering::Relaxed);
            *fps_last_tick.borrow_mut() = Instant::now();

            if let Some(ui) = ui_weak.upgrade() {
                ui.set_fps_enabled(enabled);
                if enabled {
                    ui.set_fps_text("-- FPS".into());
                    let ui_weak = ui.as_weak();
                    let frame_count = Arc::clone(&frame_count);
                    let fps_last_tick = Rc::clone(&fps_last_tick);
                    fps_timer.start(TimerMode::Repeated, Duration::from_millis(500), move || {
                        let frames = frame_count.swap(0, Ordering::Relaxed);
                        let now = Instant::now();
                        let elapsed = {
                            let mut last = fps_last_tick.borrow_mut();
                            let dt = now.duration_since(*last).as_secs_f64();
                            *last = now;
                            dt
                        };
                        if let Some(ui) = ui_weak.upgrade() {
                            if elapsed > 0.0 {
                                let fps = (frames as f64 / elapsed).round() as u32;
                                ui.set_fps_text(format!("{fps} FPS").into());
                            }
                        }
                    });
                } else {
                    fps_timer.stop();
                }
            }
        });
    }

    // Toast dismiss
    {
        let ui_weak = ui.as_weak();
        ui.on_dismiss_toast(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_toast_visible(false);
            }
        });
    }

    // Close modal
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_close_modal(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                s.pending_confirm = None;
                s.pending_duration = None;
                ui.set_modal_kind(0);
                sync_ui(&ui, &s);
            }
        });
    }

    // Open Add List modal
    {
        let ui_weak = ui.as_weak();
        ui.on_open_add_list(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_modal_title("Add Account List".into());
                ui.set_modal_confirm_label("Add".into());
                ui.set_modal_input_text("".into());
                ui.set_modal_kind(1);
            }
        });
    }

    // Submit Add List
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_submit_add_list(move |name| {
            let trimmed = name.trim().to_string();
            if let Some(ui) = ui_weak.upgrade() {
                if trimmed.is_empty() {
                    return;
                }
                let mut s = state.borrow_mut();
                match s.db.add_list(&trimmed) {
                    Ok(new_id) => {
                        s.clear_search();
                        s.selected_account_ids.clear();
                        s.reload(Some(new_id));
                        ui.set_modal_kind(0);
                        sync_ui(&ui, &s);
                        show_toast(&ui, &s, "List Added", &format!("Created \"{trimmed}\"."), 1);
                    }
                    Err(e) => show_toast(&ui, &s, "Error", &e.to_string(), 3),
                }
            }
        });
    }

    // Select list
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_select_list(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                s.selected_list_id = Some(id as i64);
                s.selected_account_ids.clear();
                s.clear_search();
                ui.set_show_settings(false);
                sync_ui(&ui, &s);
            }
        });
    }

    // Request delete list
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_request_delete_list(move |id, name| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                s.pending_confirm = Some(PendingConfirm::DeleteList(id as i64, name.to_string()));
                ui.set_modal_title("Delete Account List".into());
                ui.set_modal_message(
                    format!("Are you sure you want to delete '{name}' and all its accounts?").into(),
                );
                ui.set_modal_confirm_label("Delete".into());
                ui.set_modal_kind(4);
            }
        });
    }

    // Open Add Accounts modal
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_open_add_accounts(move || {
            if let Some(ui) = ui_weak.upgrade() {
                if state.borrow().selected_list_id.is_none() {
                    return;
                }
                ui.set_modal_title("Add Accounts (one per line)".into());
                ui.set_modal_confirm_label("Add".into());
                ui.set_modal_input_text("".into());
                ui.set_modal_kind(2);
            }
        });
    }

    // Submit Add Accounts
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_submit_add_accounts(move |raw| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                let Some(list_id) = s.selected_list_id else {
                    return;
                };
                match s.db.add_accounts(list_id, &raw) {
                    Ok((0, _)) => {
                        ui.set_modal_kind(0);
                        show_toast(
                            &ui,
                            &s,
                            "No New Accounts",
                            "All entered accounts already exist in this list.",
                            0,
                        );
                    }
                    Ok((added, skipped)) => {
                        s.clear_search();
                        s.reload(Some(list_id));
                        ui.set_modal_kind(0);
                        sync_ui(&ui, &s);
                        let msg = if skipped > 0 {
                            format!("Added {added} new account(s). {skipped} duplicate(s) skipped.")
                        } else {
                            format!("Added {added} new account(s).")
                        };
                        show_toast(&ui, &s, "Accounts Added", &msg, 1);
                    }
                    Err(e) => show_toast(&ui, &s, "Error", &e.to_string(), 3),
                }
            }
        });
    }

    // Request delete selected accounts
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_request_delete_selected(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                let ids: Vec<i64> = s.selected_account_ids.iter().copied().collect();
                if ids.is_empty() {
                    show_toast(
                        &ui,
                        &s,
                        "No Selection",
                        "Select at least one account to delete.",
                        0,
                    );
                    return;
                }
                let count = ids.len();
                s.pending_confirm = Some(PendingConfirm::DeleteSelected(ids));
                ui.set_modal_title("Delete Selected Accounts".into());
                ui.set_modal_message(
                    format!("Are you sure you want to delete {count} selected account(s)?").into(),
                );
                ui.set_modal_confirm_label("Delete".into());
                ui.set_modal_kind(4);
            }
        });
    }

    // Confirm modal (delete list / delete selected)
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_confirm_modal(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                let action = s.pending_confirm.take();
                ui.set_modal_kind(0);
                match action {
                    Some(PendingConfirm::DeleteList(id, name)) => {
                        if let Err(e) = s.db.delete_list(id) {
                            show_toast(&ui, &s, "Error", &e.to_string(), 3);
                            return;
                        }
                        s.selected_account_ids.clear();
                        s.clear_search();
                        s.reload(None);
                        sync_ui(&ui, &s);
                        show_toast(&ui, &s, "List Deleted", &format!("Deleted \"{name}\"."), 0);
                    }
                    Some(PendingConfirm::DeleteSelected(ids)) => match s.db.delete_accounts(&ids) {
                        Ok(count) => {
                            s.selected_account_ids.clear();
                            s.clear_search();
                            s.reload(None);
                            sync_ui(&ui, &s);
                            show_toast(
                                &ui,
                                &s,
                                "Accounts Deleted",
                                &format!("Deleted {count} account(s)."),
                                0,
                            );
                        }
                        Err(e) => show_toast(&ui, &s, "Error", &e.to_string(), 3),
                    },
                    None => {}
                }
            }
        });
    }

    // Global duration change
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_global_duration_changed(move |index| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                let Some(list_id) = s.selected_list_id else {
                    return;
                };
                if let Some(days) = index_to_duration(index) {
                    if let Err(e) = s.db.set_global_duration(list_id, days) {
                        show_toast(&ui, &s, "Error", &e.to_string(), 3);
                        return;
                    }
                    s.reload(Some(list_id));
                    sync_ui(&ui, &s);
                } else {
                    let initial = s
                        .selected_list()
                        .and_then(|l| l.global_reset_duration_days)
                        .unwrap_or(7)
                        .clamp(1, 365);
                    s.pending_duration = Some(PendingDurationTarget::Global(list_id));
                    ui.set_modal_title("Custom Reset Duration".into());
                    ui.set_modal_days_value(initial as i32);
                    ui.set_modal_confirm_label("Set".into());
                    ui.set_modal_kind(3);
                }
            }
        });
    }

    // Per-account duration change
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_account_duration_changed(move |account_id, index| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                let acc_id = account_id as i64;
                if let Some(days) = index_to_duration(index) {
                    if let Err(e) = s.db.set_account_duration(acc_id, days) {
                        show_toast(&ui, &s, "Error", &e.to_string(), 3);
                        return;
                    }
                    s.clear_search();
                    s.reload(None);
                    sync_ui(&ui, &s);
                } else {
                    let initial = s
                        .selected_list()
                        .and_then(|l| l.accounts.iter().find(|a| a.id == acc_id))
                        .map(|a| {
                            let def = s.selected_list().and_then(|l| l.global_reset_duration_days);
                            a.effective_duration_days(def)
                        })
                        .unwrap_or(7)
                        .clamp(1, 365);
                    s.pending_duration = Some(PendingDurationTarget::Account(acc_id));
                    ui.set_modal_title("Custom Reset Duration".into());
                    ui.set_modal_days_value(initial as i32);
                    ui.set_modal_confirm_label("Set".into());
                    ui.set_modal_kind(3);
                }
            }
        });
    }

    // Unused helper callbacks kept for UI completeness
    ui.on_open_custom_duration_global(|| {});
    ui.on_open_custom_duration_account(|_| {});

    // Submit custom duration
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_submit_custom_duration(move |days| {
            if let Some(ui) = ui_weak.upgrade() {
                let clamped = (days as i64).clamp(1, 365);
                let mut s = state.borrow_mut();
                let target = s.pending_duration.take();
                ui.set_modal_kind(0);
                match target {
                    Some(PendingDurationTarget::Global(list_id)) => {
                        let _ = s.db.set_global_duration(list_id, clamped);
                        s.reload(Some(list_id));
                    }
                    Some(PendingDurationTarget::Account(acc_id)) => {
                        let _ = s.db.set_account_duration(acc_id, clamped);
                        s.clear_search();
                        s.reload(None);
                    }
                    None => {}
                }
                sync_ui(&ui, &s);
            }
        });
    }

    // Search
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_search_changed(move |text| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                s.search_query = text.to_string();
                sync_ui(&ui, &s);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_clear_search(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                s.clear_search();
                sync_ui(&ui, &s);
            }
        });
    }

    // Sort
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_sort_changed(move |index| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                let (_, desc) = s.current_sort();
                s.set_current_sort(SortOption::from_index(index), desc);
                sync_ui(&ui, &s);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_toggle_sort_direction(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                let (opt, desc) = s.current_sort();
                s.set_current_sort(opt, !desc);
                sync_ui(&ui, &s);
            }
        });
    }

    // Account checkbox selection
    {
        let state = Rc::clone(&state);
        ui.on_toggle_account_selected(move |id, checked| {
            let mut s = state.borrow_mut();
            if checked {
                s.selected_account_ids.insert(id as i64);
            } else {
                s.selected_account_ids.remove(&(id as i64));
            }
        });
    }

    // Copy email (clears search & returns to main list)
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_copy_email(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                let email = s
                    .selected_list()
                    .and_then(|l| l.accounts.iter().find(|a| a.id == id as i64))
                    .map(|a| a.email.clone());
                if let Some(email) = email {
                    if let Ok(mut cb) = Clipboard::new() {
                        let _ = cb.set_text(email.clone());
                    }
                    s.clear_search();
                    sync_ui(&ui, &s);
                    show_toast(&ui, &s, "Copied", &format!("Copied {email} to clipboard."), 1);
                }
            }
        });
    }

    // Start timer
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_start_timer(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                if let Some(list_id) = s.selected_list_id {
                    let _ = s.db.start_timer(list_id, id as i64);
                    s.clear_search();
                    s.reload(Some(list_id));
                    sync_ui(&ui, &s);
                }
            }
        });
    }

    // Reset timer
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_reset_timer(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                if let Some(list_id) = s.selected_list_id {
                    let _ = s.db.reset_timer(list_id, id as i64);
                    s.clear_search();
                    s.reload(Some(list_id));
                    sync_ui(&ui, &s);
                }
            }
        });
    }

    // Cancel timer
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_cancel_timer(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                if let Some(list_id) = s.selected_list_id {
                    let _ = s.db.reset_timer(list_id, id as i64);
                    s.clear_search();
                    s.reload(Some(list_id));
                    sync_ui(&ui, &s);
                }
            }
        });
    }

    // Toggle suspension
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_toggle_suspension(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                if let Some(list_id) = s.selected_list_id {
                    let _ = s.db.toggle_suspension(list_id, id as i64);
                    s.clear_search();
                    s.reload(Some(list_id));
                    sync_ui(&ui, &s);
                }
            }
        });
    }

    // Delete single account
    {
        let ui_weak = ui.as_weak();
        let state = Rc::clone(&state);
        ui.on_delete_account(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                let _ = s.db.delete_account(id as i64);
                s.selected_account_ids.remove(&(id as i64));
                s.clear_search();
                s.reload(None);
                sync_ui(&ui, &s);
            }
        });
    }

    ui.run()
}
