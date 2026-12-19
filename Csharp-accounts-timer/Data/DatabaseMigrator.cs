using Microsoft.Data.Sqlite;
using System.IO;

namespace AccountTimer.Data;

/// <summary>
/// Safe, additive SQLite schema migrator using PRAGMA user_version.
/// Never drops tables or deletes user data, and creates a backup before upgrading.
/// </summary>
public static class DatabaseMigrator
{
    private record SchemaMigration(int Version, string Description, Action<SqliteConnection, SqliteTransaction> Apply);

    /// <summary>
    /// Append new migrations here when future app versions add tables or columns.
    /// Existing users' data is preserved and automatically upgraded on startup.
    /// </summary>
    private static readonly IReadOnlyList<SchemaMigration> Migrations =
    [
        new(1, "Baseline AccountLists and Accounts tables", ApplyBaselineSchema),

        // Example for a future version (v0.2.0):
        // new(2, "Add Notes column to Accounts", (conn, tx) =>
        // {
        //     AddColumnIfMissing(conn, tx, "Accounts", "Notes", "TEXT NULL");
        // }),
    ];

    public static void Migrate()
    {
        SQLitePCL.Batteries_V2.Init();

        var dbPath = AppDbContext.GetDatabasePath();
        var dbExistedBefore = File.Exists(dbPath) && new FileInfo(dbPath).Length > 0;

        using var connection = new SqliteConnection($"Data Source={dbPath}");
        connection.Open();

        var currentVersion = GetUserVersion(connection);
        var pending = Migrations.Where(m => m.Version > currentVersion).OrderBy(m => m.Version).ToList();

        if (pending.Count == 0)
        {
            App.Log($"DatabaseMigrator: schema is up to date (v{currentVersion})");
            return;
        }

        // Back up existing database before applying any upgrade
        if (dbExistedBefore)
        {
            var backupPath = $"{dbPath}.v{currentVersion}.bak";
            File.Copy(dbPath, backupPath, overwrite: true);
            App.Log($"DatabaseMigrator: backed up database to {backupPath}");
        }

        foreach (var migration in pending)
        {
            App.Log($"DatabaseMigrator: applying v{migration.Version} ({migration.Description})");
            using var transaction = connection.BeginTransaction();
            migration.Apply(connection, transaction);
            SetUserVersion(connection, transaction, migration.Version);
            transaction.Commit();
            App.Log($"DatabaseMigrator: applied v{migration.Version}");
        }
    }

    private static void ApplyBaselineSchema(SqliteConnection connection, SqliteTransaction transaction)
    {
        // Safe for both brand-new databases and existing databases created by EnsureCreated()
        ExecuteNonQuery(connection, transaction, """
            CREATE TABLE IF NOT EXISTS "AccountLists" (
                "Id" INTEGER NOT NULL CONSTRAINT "PK_AccountLists" PRIMARY KEY AUTOINCREMENT,
                "Name" TEXT NOT NULL,
                "GlobalResetDurationDays" INTEGER NULL
            );
            """);

        ExecuteNonQuery(connection, transaction, """
            CREATE TABLE IF NOT EXISTS "Accounts" (
                "Id" INTEGER NOT NULL CONSTRAINT "PK_Accounts" PRIMARY KEY AUTOINCREMENT,
                "Email" TEXT NOT NULL,
                "AccountListId" INTEGER NOT NULL,
                "TimerStartedAt" TEXT NULL,
                "ResetDurationDays" INTEGER NULL,
                "IsSuspended" INTEGER NOT NULL,
                "SortOrder" INTEGER NOT NULL,
                CONSTRAINT "FK_Accounts_AccountLists_AccountListId"
                    FOREIGN KEY ("AccountListId") REFERENCES "AccountLists" ("Id") ON DELETE CASCADE
            );
            """);

        ExecuteNonQuery(connection, transaction, """
            CREATE INDEX IF NOT EXISTS "IX_Accounts_AccountListId" ON "Accounts" ("AccountListId");
            """);
    }

    /// <summary>
    /// Helper for future migrations: adds a column only if it does not already exist.
    /// </summary>
    public static void AddColumnIfMissing(
        SqliteConnection connection,
        SqliteTransaction transaction,
        string tableName,
        string columnName,
        string columnDefinition)
    {
        using var checkCmd = connection.CreateCommand();
        checkCmd.Transaction = transaction;
        checkCmd.CommandText = $"PRAGMA table_info(\"{tableName}\");";

        using var reader = checkCmd.ExecuteReader();
        while (reader.Read())
        {
            if (string.Equals(reader.GetString(1), columnName, StringComparison.OrdinalIgnoreCase))
            {
                return;
            }
        }

        ExecuteNonQuery(connection, transaction,
            $"ALTER TABLE \"{tableName}\" ADD COLUMN \"{columnName}\" {columnDefinition};");
    }

    private static int GetUserVersion(SqliteConnection connection)
    {
        using var cmd = connection.CreateCommand();
        cmd.CommandText = "PRAGMA user_version;";
        var result = cmd.ExecuteScalar();
        return result is long v ? (int)v : 0;
    }

    private static void SetUserVersion(SqliteConnection connection, SqliteTransaction transaction, int version)
    {
        ExecuteNonQuery(connection, transaction, $"PRAGMA user_version = {version};");
    }

    private static void ExecuteNonQuery(SqliteConnection connection, SqliteTransaction transaction, string sql)
    {
        using var cmd = connection.CreateCommand();
        cmd.Transaction = transaction;
        cmd.CommandText = sql;
        cmd.ExecuteNonQuery();
    }
}
