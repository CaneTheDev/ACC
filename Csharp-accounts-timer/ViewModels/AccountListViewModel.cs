using CommunityToolkit.Mvvm.ComponentModel;
using AccountTimer.Models;
using System.Collections.ObjectModel;

namespace AccountTimer.ViewModels;

public enum AccountSortOption
{
    Default,
    Name,
    Suspension,
    Availability,
    Status
}

public partial class AccountListViewModel : ObservableObject, IDisposable
{
    private readonly AccountList _accountList;
    private readonly MainViewModel _mainViewModel;

    [ObservableProperty]
    private string name;

    [ObservableProperty]
    private int? globalResetDurationDays;

    [ObservableProperty]
    private ObservableCollection<AccountViewModel> accounts = new();

    [ObservableProperty]
    private ObservableCollection<AccountViewModel> filteredAccounts = new();

    [ObservableProperty]
    private string searchQuery = string.Empty;

    [ObservableProperty]
    private AccountSortOption sortOption = AccountSortOption.Default;

    [ObservableProperty]
    private bool sortDescending;

    public int Id => _accountList.Id;

    public string AccountCountText => Accounts.Count == 1 ? "1 account" : $"{Accounts.Count} accounts";

    public bool IsFiltering => !string.IsNullOrWhiteSpace(SearchQuery);

    public string SearchStatusText => IsFiltering
        ? $"{FilteredAccounts.Count} of {Accounts.Count} matching"
        : string.Empty;

    public bool HasNoSearchResults => IsFiltering && FilteredAccounts.Count == 0;

    public int AvailableCount => Accounts.Count(a => a.IsAvailable && !a.IsSuspended);

    public int InUseCount => Accounts.Count(a => !a.IsAvailable && !a.IsSuspended);

    public int SuspendedCount => Accounts.Count(a => a.IsSuspended);

    public AccountListViewModel(
        AccountList accountList,
        MainViewModel mainViewModel,
        AccountSortOption initialSortOption = AccountSortOption.Default,
        bool initialSortDescending = false)
    {
        _accountList = accountList;
        _mainViewModel = mainViewModel;

        name = accountList.Name;
        globalResetDurationDays = accountList.GlobalResetDurationDays;
        sortOption = initialSortOption;
        sortDescending = initialSortDescending;

        LoadAccounts();
    }

    partial void OnSearchQueryChanged(string value)
    {
        ApplyFilter();
    }

    partial void OnSortOptionChanged(AccountSortOption value)
    {
        ApplyFilter();
    }

    partial void OnSortDescendingChanged(bool value)
    {
        ApplyFilter();
    }

    public void ClearSearch()
    {
        SearchQuery = string.Empty;
    }

    public void ApplyFilter()
    {
        var query = SearchQuery?.Trim() ?? string.Empty;
        FilteredAccounts.Clear();

        IEnumerable<AccountViewModel> items = string.IsNullOrEmpty(query)
            ? Accounts
            : Accounts.Where(a => a.Email.Contains(query, StringComparison.OrdinalIgnoreCase));

        items = SortOption switch
        {
            AccountSortOption.Name => SortDescending
                ? items.OrderByDescending(a => a.Email, StringComparer.OrdinalIgnoreCase)
                : items.OrderBy(a => a.Email, StringComparer.OrdinalIgnoreCase),

            AccountSortOption.Suspension => SortDescending
                ? items.OrderByDescending(a => a.IsSuspended).ThenBy(a => a.Email, StringComparer.OrdinalIgnoreCase)
                : items.OrderBy(a => a.IsSuspended).ThenBy(a => a.Email, StringComparer.OrdinalIgnoreCase),

            AccountSortOption.Availability => SortDescending
                ? items.OrderByDescending(a => a.IsAvailable && !a.IsSuspended).ThenBy(a => a.Email, StringComparer.OrdinalIgnoreCase)
                : items.OrderBy(a => a.IsAvailable && !a.IsSuspended).ThenBy(a => a.Email, StringComparer.OrdinalIgnoreCase),

            AccountSortOption.Status => SortDescending
                ? items.OrderByDescending(GetStatusSortRank)
                    .ThenByDescending(a => GetRemainingSortKey(a))
                    .ThenByDescending(a => a.Email, StringComparer.OrdinalIgnoreCase)
                : items.OrderBy(GetStatusSortRank)
                    .ThenBy(a => GetRemainingSortKey(a))
                    .ThenBy(a => a.Email, StringComparer.OrdinalIgnoreCase),

            _ => SortDescending
                ? items.Reverse()
                : items
        };

        foreach (var account in items)
        {
            FilteredAccounts.Add(account);
        }

        OnPropertyChanged(nameof(IsFiltering));
        OnPropertyChanged(nameof(SearchStatusText));
        OnPropertyChanged(nameof(HasNoSearchResults));
    }

    private static int GetStatusSortRank(AccountViewModel a)
    {
        if (a.IsSuspended) return 2;
        if (a.IsAvailable) return 0;
        return 1;
    }

    private static DateTime GetRemainingSortKey(AccountViewModel a)
    {
        if (a.IsSuspended || a.IsAvailable || !a.TimerStartedAt.HasValue)
            return DateTime.MinValue;
        return a.TimerStartedAt.Value.AddDays(a.ResetDurationDays ?? 0);
    }

    private void LoadAccounts()
    {
        foreach (var existing in Accounts)
        {
            existing.Dispose();
        }
        Accounts.Clear();

        // Sort: Available first, then in-use, suspended last
        var sortedAccounts = _accountList.Accounts
            .OrderBy(a => a.IsSuspended ? 2 : (a.IsAvailable ? 0 : 1))
            .ThenBy(a => a.SortOrder);

        foreach (var account in sortedAccounts)
        {
            Accounts.Add(new AccountViewModel(account, _mainViewModel, Id, GlobalResetDurationDays));
        }

        ApplyFilter();
        OnPropertyChanged(nameof(AccountCountText));
        OnPropertyChanged(nameof(AvailableCount));
        OnPropertyChanged(nameof(InUseCount));
        OnPropertyChanged(nameof(SuspendedCount));
    }

    public void Dispose()
    {
        foreach (var account in Accounts)
        {
            account.Dispose();
        }
    }
}
