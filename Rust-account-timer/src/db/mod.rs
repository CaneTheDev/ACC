use crate::models::{Account, AccountList};
use chrono::Local;
use directories::BaseDirs;
use rusqlite::{params, Connection, Result};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

pub struct Database {
    conn: Connection,
}

type MigrationFn = fn(&rusqlite::Transaction<'_>) -> Result<()>;

const MIGRATIONS: &[(i64, MigrationFn)] = &[
    (1, apply_baseline_schema),
    // Example for a future version (v0.2.0):
    // (2, |tx| add_column_if_missing(tx, "Accounts", "Notes", "TEXT NULL")),
];

pub fn database_path() -> PathBuf {
    let base = BaseDirs::new()
        .map(|d| d.data_local_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("AccountTimer");
    let _ = fs::create_dir_all(&dir);
    dir.join("rust-accounts.db")
}

fn apply_baseline_schema(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    tx.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS "AccountLists" (
            "Id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
            "Name" TEXT NOT NULL,
            "GlobalResetDurationDays" INTEGER NULL
        );

        CREATE TABLE IF NOT EXISTS "Accounts" (
            "Id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
            "Email" TEXT NOT NULL,
            "AccountListId" INTEGER NOT NULL,
            "TimerStartedAt" TEXT NULL,
            "ResetDurationDays" INTEGER NULL,
            "IsSuspended" INTEGER NOT NULL DEFAULT 0,
            "SortOrder" INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY ("AccountListId") REFERENCES "AccountLists" ("Id") ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS "IX_Accounts_AccountListId" ON "Accounts" ("AccountListId");
        "#,
    )
}

#[allow(dead_code)]
fn add_column_if_missing(
    tx: &rusqlite::Transaction<'_>,
    table: &str,
    column: &str,
    definition: &str,
) -> Result<()> {
    let mut stmt = tx.prepare(&format!("PRAGMA table_info(\"{table}\");"))?;
    let exists = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .filter_map(|r| r.ok())
        .any(|name| name.eq_ignore_ascii_case(column));
    if !exists {
        tx.execute(
            &format!("ALTER TABLE \"{table}\" ADD COLUMN \"{column}\" {definition};"),
            [],
        )?;
    }
    Ok(())
}

impl Database {
    pub fn open() -> Result<Self> {
        let path = database_path();
        let existed = path.exists() && fs::metadata(&path).map(|m| m.len() > 0).unwrap_or(false);

        let mut conn = Connection::open(&path)?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;

        let current_version: i64 =
            conn.query_row("PRAGMA user_version;", [], |row| row.get(0))?;
        let pending: Vec<_> = MIGRATIONS
            .iter()
            .filter(|(v, _)| *v > current_version)
            .collect();

        if !pending.is_empty() {
            if existed {
                let backup = path.with_extension(format!("db.v{current_version}.bak"));
                let _ = fs::copy(&path, backup);
            }
            for (version, migrate) in pending {
                let tx = conn.transaction()?;
                migrate(&tx)?;
                tx.execute_batch(&format!("PRAGMA user_version = {version};"))?;
                tx.commit()?;
            }
        }

        Ok(Self { conn })
    }

    pub fn load_lists(&self) -> Result<Vec<AccountList>> {
        let mut list_stmt = self.conn.prepare(
            "SELECT Id, Name, GlobalResetDurationDays FROM AccountLists ORDER BY Id ASC;",
        )?;
        let mut lists: Vec<AccountList> = list_stmt
            .query_map([], |row| {
                Ok(AccountList {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    global_reset_duration_days: row.get(2)?,
                    accounts: Vec::new(),
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        let mut acc_stmt = self.conn.prepare(
            "SELECT Id, Email, AccountListId, TimerStartedAt, ResetDurationDays, IsSuspended, SortOrder
             FROM Accounts
             ORDER BY SortOrder ASC;",
        )?;
        let accounts: Vec<Account> = acc_stmt
            .query_map([], |row| {
                let suspended_int: i64 = row.get(5)?;
                Ok(Account {
                    id: row.get(0)?,
                    email: row.get(1)?,
                    account_list_id: row.get(2)?,
                    timer_started_at: row.get(3)?,
                    reset_duration_days: row.get(4)?,
                    is_suspended: suspended_int != 0,
                    sort_order: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        for acc in accounts {
            if let Some(list) = lists.iter_mut().find(|l| l.id == acc.account_list_id) {
                list.accounts.push(acc);
            }
        }

        Ok(lists)
    }

    pub fn add_list(&self, name: &str) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO AccountLists (Name, GlobalResetDurationDays) VALUES (?1, 7);",
            params![name.trim()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn delete_list(&self, list_id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM AccountLists WHERE Id = ?1;", params![list_id])?;
        Ok(())
    }

    pub fn set_global_duration(&self, list_id: i64, days: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE AccountLists SET GlobalResetDurationDays = ?1 WHERE Id = ?2;",
            params![days, list_id],
        )?;
        Ok(())
    }

    pub fn add_accounts(&self, list_id: i64, raw_text: &str) -> Result<(usize, usize)> {
        let mut seen = HashSet::new();
        let mut unique_input = Vec::new();
        for line in raw_text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let key = trimmed.to_lowercase();
            if seen.insert(key) {
                unique_input.push(trimmed.to_string());
            }
        }

        let mut existing_stmt = self
            .conn
            .prepare("SELECT LOWER(Email) FROM Accounts WHERE AccountListId = ?1;")?;
        let existing: HashSet<String> = existing_stmt
            .query_map(params![list_id], |row| row.get::<_, String>(0))?
            .filter_map(|r| r.ok())
            .collect();

        let mut max_order: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(SortOrder), 0) FROM Accounts WHERE AccountListId = ?1;",
            params![list_id],
            |row| row.get(0),
        )?;

        let mut added = 0usize;
        let mut skipped = 0usize;
        for email in unique_input {
            if existing.contains(&email.to_lowercase()) {
                skipped += 1;
                continue;
            }
            max_order += 1;
            self.conn.execute(
                "INSERT INTO Accounts (Email, AccountListId, IsSuspended, SortOrder)
                 VALUES (?1, ?2, 0, ?3);",
                params![email, list_id, max_order],
            )?;
            added += 1;
        }

        Ok((added, skipped))
    }

    pub fn set_account_duration(&self, account_id: i64, days: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE Accounts SET ResetDurationDays = ?1 WHERE Id = ?2;",
            params![days, account_id],
        )?;
        Ok(())
    }

    pub fn start_timer(&self, list_id: i64, account_id: i64) -> Result<()> {
        let list_default: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(GlobalResetDurationDays, 7) FROM AccountLists WHERE Id = ?1;",
                params![list_id],
                |row| row.get(0),
            )
            .unwrap_or(7);

        let account_days: Option<i64> = self.conn.query_row(
            "SELECT ResetDurationDays FROM Accounts WHERE Id = ?1;",
            params![account_id],
            |row| row.get(0),
        )?;

        let max_order: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(SortOrder), 0) FROM Accounts WHERE AccountListId = ?1;",
            params![list_id],
            |row| row.get(0),
        )?;

        let days = account_days.unwrap_or(list_default);
        let now = Local::now().to_rfc3339();

        self.conn.execute(
            "UPDATE Accounts
             SET TimerStartedAt = ?1, ResetDurationDays = ?2, SortOrder = ?3
             WHERE Id = ?4;",
            params![now, days, max_order + 1, account_id],
        )?;
        Ok(())
    }

    pub fn reset_timer(&self, list_id: i64, account_id: i64) -> Result<()> {
        let min_order: i64 = self.conn.query_row(
            "SELECT COALESCE(MIN(SortOrder), 0) FROM Accounts WHERE AccountListId = ?1;",
            params![list_id],
            |row| row.get(0),
        )?;

        self.conn.execute(
            "UPDATE Accounts
             SET TimerStartedAt = NULL, ResetDurationDays = NULL, SortOrder = ?1
             WHERE Id = ?2;",
            params![min_order - 1, account_id],
        )?;
        Ok(())
    }

    pub fn toggle_suspension(&self, list_id: i64, account_id: i64) -> Result<()> {
        let is_suspended: i64 = self.conn.query_row(
            "SELECT IsSuspended FROM Accounts WHERE Id = ?1;",
            params![account_id],
            |row| row.get(0),
        )?;

        if is_suspended == 0 {
            let max_order: i64 = self.conn.query_row(
                "SELECT COALESCE(MAX(SortOrder), 0) FROM Accounts WHERE AccountListId = ?1;",
                params![list_id],
                |row| row.get(0),
            )?;
            self.conn.execute(
                "UPDATE Accounts
                 SET IsSuspended = 1, TimerStartedAt = NULL, ResetDurationDays = NULL, SortOrder = ?1
                 WHERE Id = ?2;",
                params![max_order + 1000, account_id],
            )?;
        } else {
            let min_order: i64 = self.conn.query_row(
                "SELECT COALESCE(MIN(SortOrder), 0) FROM Accounts WHERE AccountListId = ?1;",
                params![list_id],
                |row| row.get(0),
            )?;
            self.conn.execute(
                "UPDATE Accounts SET IsSuspended = 0, SortOrder = ?1 WHERE Id = ?2;",
                params![min_order - 1, account_id],
            )?;
        }
        Ok(())
    }

    pub fn delete_account(&self, account_id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM Accounts WHERE Id = ?1;", params![account_id])?;
        Ok(())
    }

    pub fn delete_accounts(&self, ids: &[i64]) -> Result<usize> {
        let mut deleted = 0usize;
        for id in ids {
            deleted += self
                .conn
                .execute("DELETE FROM Accounts WHERE Id = ?1;", params![id])?;
        }
        Ok(deleted)
    }
}
