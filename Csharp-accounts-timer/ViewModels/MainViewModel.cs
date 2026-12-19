using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using AccountTimer.Data;
using AccountTimer.Models;
using Microsoft.EntityFrameworkCore;
using System.Collections.ObjectModel;

namespace AccountTimer.ViewModels;

public enum NotificationSeverity
{
    Informational,
    Success,
    Warning,
    Error
}

public partial class MainViewModel : ObservableObject
{
    [ObservableProperty]
    private ObservableCollection<AccountListViewModel> accountLists = new();

    [ObservableProperty]
    private AccountListViewModel? selectedAccountList;

    public Action<string, string, NotificationSeverity>? OnNotification { get; set; }
    public Func<string, string, string, string, Task<bool>>? OnConfirmAsync { get; set; }

    public void Notify(string title, string message, NotificationSeverity severity = NotificationSeverity.Informational)
    {
        OnNotification?.Invoke(title, message, severity);
    }

    public async Task InitializeAsync()
    {
        try
        {
            App.Log("InitializeAsync: running DatabaseMigrator.Migrate");
            await Task.Run(DatabaseMigrator.Migrate);
            App.Log("InitializeAsync: DatabaseMigrator complete, calling LoadAccountListsAsync");
            await LoadAccountListsAsync();
            App.Log("InitializeAsync: LoadAccountListsAsync done");
        }
        catch (Exception ex)
        {
            App.Log($"InitializeAsync exception: {ex}");
            Notify("Startup Error", $"Failed to initialize database: {ex.Message}", NotificationSeverity.Error);
        }
    }

    public async Task LoadAccountListsAsync(int? selectListId = null)
    {
        var previousSelectedId = selectListId ?? SelectedAccountList?.Id;
        var previousSortByList = AccountLists.ToDictionary(l => l.Id, l => (l.SortOption, l.SortDescending));

        App.Log("LoadAccountListsAsync: querying SQLite");
        using var db = new AppDbContext();
        var lists = await db.AccountLists
            .Include(al => al.Accounts)
            .ToListAsync();
        App.Log($"LoadAccountListsAsync: loaded {lists.Count} list(s)");

        foreach (var existing in AccountLists)
        {
            existing.Dispose();
        }

        AccountLists.Clear();
        foreach (var list in lists)
        {
            var sort = previousSortByList.TryGetValue(list.Id, out var saved)
                ? saved
                : (AccountSortOption.Default, false);
            AccountLists.Add(new AccountListViewModel(list, this, sort.Item1, sort.Item2));
        }

        if (AccountLists.Count > 0)
        {
            SelectedAccountList = previousSelectedId.HasValue
                ? AccountLists.FirstOrDefault(l => l.Id == previousSelectedId.Value) ?? AccountLists.First()
                : AccountLists.First();
            App.Log($"LoadAccountListsAsync: selected '{SelectedAccountList?.Name}' ({SelectedAccountList?.Accounts.Count} accounts)");
        }
        else
        {
            SelectedAccountList = null;
        }
    }

    [RelayCommand]
    private async Task AddAccountListAsync(string listName)
    {
        if (string.IsNullOrWhiteSpace(listName))
            return;

        using var db = new AppDbContext();
        var newList = new AccountList { Name = listName.Trim() };
        db.AccountLists.Add(newList);
        await db.SaveChangesAsync();

        await LoadAccountListsAsync(newList.Id);
        Notify("List Added", $"Created list \"{newList.Name}\".", NotificationSeverity.Success);
    }

    [RelayCommand]
    private async Task DeleteAccountListAsync(AccountListViewModel listVm)
    {
        using var db = new AppDbContext();
        var list = await db.AccountLists.FindAsync(listVm.Id);
        if (list != null)
        {
            db.AccountLists.Remove(list);
            await db.SaveChangesAsync();
        }

        await LoadAccountListsAsync();
        Notify("List Deleted", $"Deleted list \"{listVm.Name}\".", NotificationSeverity.Informational);
    }

    [RelayCommand]
    private async Task AddAccountsAsync((int listId, string accountsText) args)
    {
        if (string.IsNullOrWhiteSpace(args.accountsText))
            return;

        var emails = args.accountsText
            .Split(new[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries)
            .Select(e => e.Trim())
            .Where(e => !string.IsNullOrWhiteSpace(e))
            .Distinct(StringComparer.OrdinalIgnoreCase)
            .ToList();

        using var db = new AppDbContext();
        var list = await db.AccountLists
            .Include(al => al.Accounts)
            .FirstAsync(al => al.Id == args.listId);

        var existingEmails = list.Accounts.Select(a => a.Email.ToLowerInvariant()).ToHashSet();
        var newEmails = emails.Where(e => !existingEmails.Contains(e.ToLowerInvariant())).ToList();

        if (newEmails.Count == 0)
        {
            Notify("No New Accounts", "All entered accounts already exist in this list.", NotificationSeverity.Informational);
            return;
        }

        var maxOrder = list.Accounts.Any() ? list.Accounts.Max(a => a.SortOrder) : 0;

        foreach (var email in newEmails)
        {
            maxOrder++;
            list.Accounts.Add(new Account
            {
                Email = email,
                AccountListId = list.Id,
                SortOrder = maxOrder
            });
        }

        await db.SaveChangesAsync();

        var skipped = emails.Count - newEmails.Count;
        var message = skipped > 0
            ? $"Added {newEmails.Count} new account(s). {skipped} duplicate(s) skipped."
            : $"Added {newEmails.Count} new account(s).";

        await LoadAccountListsAsync(args.listId);
        Notify("Accounts Added", message, NotificationSeverity.Success);
    }

    [RelayCommand]
    private async Task SetGlobalResetDurationAsync((int listId, int days) args)
    {
        using var db = new AppDbContext();
        var list = await db.AccountLists.FindAsync(args.listId);
        if (list != null)
        {
            list.GlobalResetDurationDays = args.days;
            await db.SaveChangesAsync();
        }

        await LoadAccountListsAsync(args.listId);
    }

    public async Task SetAccountResetDurationAsync(int listId, int accountId, int days)
    {
        using var db = new AppDbContext();
        var account = await db.Accounts.FindAsync(accountId);
        if (account != null)
        {
            account.ResetDurationDays = days;
            await db.SaveChangesAsync();
        }

        await LoadAccountListsAsync(listId);
    }

    public async Task StartAccountTimerAsync(int listId, int accountId)
    {
        using var db = new AppDbContext();
        var list = await db.AccountLists
            .Include(al => al.Accounts)
            .FirstAsync(al => al.Id == listId);

        var account = list.Accounts.First(a => a.Id == accountId);
        var resetDays = account.ResetDurationDays ?? list.GlobalResetDurationDays ?? 7;

        account.TimerStartedAt = DateTime.Now;
        account.ResetDurationDays = resetDays;

        var maxOrder = list.Accounts.Max(a => a.SortOrder);
        account.SortOrder = maxOrder + 1;

        await db.SaveChangesAsync();
        await LoadAccountListsAsync(listId);
    }

    public async Task ResetAccountTimerAsync(int listId, int accountId)
    {
        using var db = new AppDbContext();
        var list = await db.AccountLists
            .Include(al => al.Accounts)
            .FirstAsync(al => al.Id == listId);

        var account = list.Accounts.First(a => a.Id == accountId);

        account.TimerStartedAt = null;
        account.ResetDurationDays = null;

        var minOrder = list.Accounts.Min(a => a.SortOrder);
        account.SortOrder = minOrder - 1;

        await db.SaveChangesAsync();
        await LoadAccountListsAsync(listId);
    }

    public async Task CancelAccountTimerAsync(int listId, int accountId)
    {
        await ResetAccountTimerAsync(listId, accountId);
    }

    public async Task ToggleAccountSuspensionAsync(int listId, int accountId)
    {
        using var db = new AppDbContext();
        var list = await db.AccountLists
            .Include(al => al.Accounts)
            .FirstAsync(al => al.Id == listId);

        var account = list.Accounts.First(a => a.Id == accountId);
        account.IsSuspended = !account.IsSuspended;

        if (account.IsSuspended)
        {
            var maxOrder = list.Accounts.Max(a => a.SortOrder);
            account.SortOrder = maxOrder + 1000;
            account.TimerStartedAt = null;
            account.ResetDurationDays = null;
        }
        else
        {
            var minOrder = list.Accounts.Min(a => a.SortOrder);
            account.SortOrder = minOrder - 1;
        }

        await db.SaveChangesAsync();
        await LoadAccountListsAsync(listId);
    }

    public async Task DeleteAccountAsync(int listId, int accountId)
    {
        using var db = new AppDbContext();
        var account = await db.Accounts.FindAsync(accountId);
        if (account != null)
        {
            db.Accounts.Remove(account);
            await db.SaveChangesAsync();
        }

        await LoadAccountListsAsync(listId);
    }

    [RelayCommand]
    private async Task DeleteSelectedAccountsAsync(AccountListViewModel? listVm)
    {
        if (listVm == null)
            return;

        var selectedAccounts = listVm.Accounts.Where(a => a.IsSelected).ToList();
        if (selectedAccounts.Count == 0)
        {
            Notify("No Selection", "Select at least one account to delete.", NotificationSeverity.Informational);
            return;
        }

        bool confirmed = true;
        if (OnConfirmAsync != null)
        {
            confirmed = await OnConfirmAsync(
                "Delete Selected Accounts",
                $"Are you sure you want to delete {selectedAccounts.Count} selected account(s)?",
                "Delete",
                "Cancel");
        }

        if (!confirmed)
            return;

        using var db = new AppDbContext();
        var accountIds = selectedAccounts.Select(a => a.Id).ToList();
        var accountsToDelete = await db.Accounts.Where(a => accountIds.Contains(a.Id)).ToListAsync();

        db.Accounts.RemoveRange(accountsToDelete);
        await db.SaveChangesAsync();

        await LoadAccountListsAsync(listVm.Id);
        Notify("Accounts Deleted", $"Deleted {accountsToDelete.Count} account(s).", NotificationSeverity.Informational);
    }
}
