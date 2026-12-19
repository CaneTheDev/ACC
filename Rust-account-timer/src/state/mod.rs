use crate::db::Database;
use crate::models::{AccountList, SortOption};
use slint::Timer;
use std::collections::{HashMap, HashSet};

pub enum PendingConfirm {
    DeleteList(i64, String),
    DeleteSelected(Vec<i64>),
}

pub enum PendingDurationTarget {
    Global(i64),
    Account(i64),
}

pub struct AppState {
    pub db: Database,
    pub lists: Vec<AccountList>,
    pub selected_list_id: Option<i64>,
    pub selected_account_ids: HashSet<i64>,
    pub search_query: String,
    pub sort_by_list: HashMap<i64, (SortOption, bool)>,
    pub pending_confirm: Option<PendingConfirm>,
    pub pending_duration: Option<PendingDurationTarget>,
    pub toast_timer: Timer,
}

impl AppState {
    pub fn new(db: Database) -> Self {
        Self {
            db,
            lists: Vec::new(),
            selected_list_id: None,
            selected_account_ids: HashSet::new(),
            search_query: String::new(),
            sort_by_list: HashMap::new(),
            pending_confirm: None,
            pending_duration: None,
            toast_timer: Timer::default(),
        }
    }

    pub fn reload(&mut self, select_id: Option<i64>) {
        if let Ok(lists) = self.db.load_lists() {
            self.lists = lists;
        }

        let target = select_id.or(self.selected_list_id);
        self.selected_list_id = match target {
            Some(id) if self.lists.iter().any(|l| l.id == id) => Some(id),
            _ => self.lists.first().map(|l| l.id),
        };
    }

    pub fn selected_list(&self) -> Option<&AccountList> {
        let id = self.selected_list_id?;
        self.lists.iter().find(|l| l.id == id)
    }

    pub fn current_sort(&self) -> (SortOption, bool) {
        self.selected_list_id
            .and_then(|id| self.sort_by_list.get(&id).copied())
            .unwrap_or((SortOption::Default, false))
    }

    pub fn set_current_sort(&mut self, opt: SortOption, desc: bool) {
        if let Some(id) = self.selected_list_id {
            self.sort_by_list.insert(id, (opt, desc));
        }
    }

    pub fn clear_search(&mut self) {
        self.search_query.clear();
    }
}

pub fn duration_to_index(days: i64) -> i32 {
    match days {
        7 => 0,
        14 => 1,
        30 => 2,
        _ => 3,
    }
}

pub fn index_to_duration(index: i32) -> Option<i64> {
    match index {
        0 => Some(7),
        1 => Some(14),
        2 => Some(30),
        _ => None,
    }
}
