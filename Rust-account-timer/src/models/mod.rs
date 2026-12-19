use chrono::{DateTime, Duration, Local, NaiveDateTime, TimeZone};

#[derive(Debug, Clone)]
pub struct AccountList {
    pub id: i64,
    pub name: String,
    pub global_reset_duration_days: Option<i64>,
    pub accounts: Vec<Account>,
}

#[derive(Debug, Clone)]
pub struct Account {
    pub id: i64,
    pub email: String,
    pub account_list_id: i64,
    pub timer_started_at: Option<String>,
    pub reset_duration_days: Option<i64>,
    pub is_suspended: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOption {
    Default = 0,
    Name = 1,
    Suspension = 2,
    Availability = 3,
    Status = 4,
}

impl SortOption {
    pub fn from_index(index: i32) -> Self {
        match index {
            1 => Self::Name,
            2 => Self::Suspension,
            3 => Self::Availability,
            4 => Self::Status,
            _ => Self::Default,
        }
    }
}

impl Account {
    pub fn started_datetime(&self) -> Option<DateTime<Local>> {
        let raw = self.timer_started_at.as_deref()?;
        if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
            return Some(dt.with_timezone(&Local));
        }
        if let Ok(naive) = NaiveDateTime::parse_from_str(raw, "%Y-%m-%d %H:%M:%S%.f") {
            return Local.from_local_datetime(&naive).single();
        }
        if let Ok(naive) = NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S%.f") {
            return Local.from_local_datetime(&naive).single();
        }
        None
    }

    pub fn reset_at(&self) -> Option<DateTime<Local>> {
        let start = self.started_datetime()?;
        let days = self.reset_duration_days.unwrap_or(0);
        Some(start + Duration::days(days))
    }

    pub fn is_available(&self) -> bool {
        if self.is_suspended {
            return false;
        }
        match self.reset_at() {
            None => true,
            Some(reset) => Local::now() >= reset,
        }
    }

    pub fn effective_duration_days(&self, list_default: Option<i64>) -> i64 {
        self.reset_duration_days.or(list_default).unwrap_or(7)
    }

    pub fn status_rank(&self) -> i32 {
        if self.is_suspended {
            2
        } else if self.is_available() {
            0
        } else {
            1
        }
    }

    pub fn status_text(&self) -> String {
        if self.is_suspended {
            return "Suspended".to_string();
        }
        if self.timer_started_at.is_none() {
            return "Available".to_string();
        }
        if self.is_available() {
            return "Reset complete · Available".to_string();
        }
        if let Some(reset) = self.reset_at() {
            let remaining = reset.signed_duration_since(Local::now());
            return format!("{} remaining", format_remaining(remaining));
        }
        "Available".to_string()
    }
}

pub fn format_duration_label(days: i64) -> String {
    match days {
        7 => "1 Week".to_string(),
        14 => "2 Weeks".to_string(),
        30 => "1 Month".to_string(),
        d => format!("{d} days"),
    }
}

pub fn format_remaining(remaining: Duration) -> String {
    let total_minutes = remaining.num_minutes().max(0);
    let total_hours = total_minutes / 60;
    let total_days = total_hours / 24;

    let weeks = total_days / 7;
    let days = total_days % 7;
    let hours = total_hours % 24;
    let minutes = total_minutes % 60;

    let mut parts = Vec::new();
    if weeks > 0 {
        parts.push(format!("{weeks}w"));
        if days > 0 {
            parts.push(format!("{days}d"));
        }
        if hours > 0 {
            parts.push(format!("{hours}h"));
        }
        if minutes > 0 {
            parts.push(format!("{minutes}m"));
        }
    } else if days > 0 {
        parts.push(format!("{days}d"));
        if hours > 0 {
            parts.push(format!("{hours}h"));
        }
        if minutes > 0 {
            parts.push(format!("{minutes}m"));
        }
    } else if hours > 0 {
        parts.push(format!("{hours}h"));
        if minutes > 0 {
            parts.push(format!("{minutes}m"));
        }
    } else {
        parts.push(format!("{minutes}m"));
    }

    parts.join(" ")
}

pub fn sort_accounts(
    accounts: &mut Vec<&Account>,
    option: SortOption,
    descending: bool,
) {
    match option {
        SortOption::Default => {
            accounts.sort_by(|a, b| {
                a.status_rank()
                    .cmp(&b.status_rank())
                    .then_with(|| a.sort_order.cmp(&b.sort_order))
            });
            if descending {
                accounts.reverse();
            }
        }
        SortOption::Name => {
            accounts.sort_by(|a, b| a.email.to_lowercase().cmp(&b.email.to_lowercase()));
            if descending {
                accounts.reverse();
            }
        }
        SortOption::Suspension => {
            accounts.sort_by(|a, b| {
                a.is_suspended
                    .cmp(&b.is_suspended)
                    .then_with(|| a.email.to_lowercase().cmp(&b.email.to_lowercase()))
            });
            if descending {
                accounts.reverse();
            }
        }
        SortOption::Availability => {
            accounts.sort_by(|a, b| {
                a.is_available()
                    .cmp(&b.is_available())
                    .then_with(|| a.email.to_lowercase().cmp(&b.email.to_lowercase()))
            });
            if descending {
                accounts.reverse();
            }
        }
        SortOption::Status => {
            accounts.sort_by(|a, b| {
                a.status_rank()
                    .cmp(&b.status_rank())
                    .then_with(|| {
                        let ka = a.reset_at().map(|d| d.timestamp()).unwrap_or(i64::MIN);
                        let kb = b.reset_at().map(|d| d.timestamp()).unwrap_or(i64::MIN);
                        ka.cmp(&kb)
                    })
                    .then_with(|| a.email.to_lowercase().cmp(&b.email.to_lowercase()))
            });
            if descending {
                accounts.reverse();
            }
        }
    }
}
