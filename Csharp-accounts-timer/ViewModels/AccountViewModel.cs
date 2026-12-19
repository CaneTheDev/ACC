using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using AccountTimer.Models;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Windows.ApplicationModel.DataTransfer;

namespace AccountTimer.ViewModels;

public partial class AccountViewModel : ObservableObject, IDisposable
{
    private readonly Account _account;
    private readonly MainViewModel _mainViewModel;
    private readonly int _listId;
    private readonly DispatcherQueueTimer? _updateTimer;

    [ObservableProperty]
    private string email;

    [ObservableProperty]
    private DateTime? timerStartedAt;

    [ObservableProperty]
    private int? resetDurationDays;

    [ObservableProperty]
    private int? effectiveDurationDays;

    [ObservableProperty]
    private bool isAvailable;

    [ObservableProperty]
    private bool isSuspended;

    [ObservableProperty]
    private string statusText = string.Empty;

    [ObservableProperty]
    private bool isSelected;

    public int Id => _account.Id;

    public bool ShowTimerActions => !IsAvailable && !IsSuspended;

    public Visibility ShowTimerActionsVisibility => ShowTimerActions ? Visibility.Visible : Visibility.Collapsed;

    public bool CanStartTimer => IsAvailable && !IsSuspended;

    public string SuspendButtonText => IsSuspended ? "Unsuspend" : "Suspend";

    public string SuspendGlyph => IsSuspended ? "\uE768" : "\uE769";

    public string StatusGlyph => IsSuspended
        ? "\uE711"
        : (IsAvailable ? "\uE73E" : "\uE916");

    public string DurationLabel => EffectiveDurationDays switch
    {
        7 => "1 Week",
        14 => "2 Weeks",
        30 => "1 Month",
        int d => $"{d} days",
        _ => "1 Week"
    };

    public AccountViewModel(Account account, MainViewModel mainViewModel, int listId, int? listDefaultDays)
    {
        _account = account;
        _mainViewModel = mainViewModel;
        _listId = listId;

        email = account.Email;
        timerStartedAt = account.TimerStartedAt;
        resetDurationDays = account.ResetDurationDays;
        effectiveDurationDays = account.ResetDurationDays ?? listDefaultDays ?? 7;
        isSuspended = account.IsSuspended;

        var dispatcherQueue = DispatcherQueue.GetForCurrentThread();
        if (dispatcherQueue != null)
        {
            _updateTimer = dispatcherQueue.CreateTimer();
            _updateTimer.Interval = TimeSpan.FromMinutes(1);
            _updateTimer.Tick += (_, _) => UpdateStatus();
            _updateTimer.Start();
        }

        UpdateStatus();
    }

    partial void OnIsSuspendedChanged(bool value)
    {
        OnPropertyChanged(nameof(SuspendButtonText));
        OnPropertyChanged(nameof(SuspendGlyph));
        OnPropertyChanged(nameof(ShowTimerActions));
        OnPropertyChanged(nameof(ShowTimerActionsVisibility));
        OnPropertyChanged(nameof(CanStartTimer));
        OnPropertyChanged(nameof(StatusGlyph));
    }

    partial void OnIsAvailableChanged(bool value)
    {
        OnPropertyChanged(nameof(ShowTimerActions));
        OnPropertyChanged(nameof(ShowTimerActionsVisibility));
        OnPropertyChanged(nameof(CanStartTimer));
        OnPropertyChanged(nameof(StatusGlyph));
    }

    partial void OnEffectiveDurationDaysChanged(int? value)
    {
        OnPropertyChanged(nameof(DurationLabel));
    }

    [RelayCommand]
    private void CopyEmail()
    {
        var dataPackage = new DataPackage();
        dataPackage.SetText(Email);
        Clipboard.SetContent(dataPackage);
        Clipboard.Flush();
        _mainViewModel.SelectedAccountList?.ClearSearch();
        _mainViewModel.Notify("Copied", $"Copied {Email} to clipboard.", NotificationSeverity.Success);
    }

    [RelayCommand]
    private Task StartTimerAsync() => _mainViewModel.StartAccountTimerAsync(_listId, Id);

    [RelayCommand]
    private Task ResetTimerAsync() => _mainViewModel.ResetAccountTimerAsync(_listId, Id);

    [RelayCommand]
    private Task CancelTimerAsync() => _mainViewModel.CancelAccountTimerAsync(_listId, Id);

    [RelayCommand]
    private Task ToggleSuspensionAsync() => _mainViewModel.ToggleAccountSuspensionAsync(_listId, Id);

    [RelayCommand]
    private Task DeleteAccountAsync() => _mainViewModel.DeleteAccountAsync(_listId, Id);

    public Task SetDurationAsync(int days) => _mainViewModel.SetAccountResetDurationAsync(_listId, Id, days);

    private void UpdateStatus()
    {
        var resetAt = TimerStartedAt?.AddDays(ResetDurationDays ?? 0);
        IsAvailable = !TimerStartedAt.HasValue || DateTime.Now >= resetAt;

        if (IsSuspended)
        {
            StatusText = "Suspended";
        }
        else if (!TimerStartedAt.HasValue)
        {
            StatusText = "Available";
        }
        else if (IsAvailable)
        {
            StatusText = "Reset complete · Available";
        }
        else
        {
            var remaining = resetAt - DateTime.Now;
            if (remaining.HasValue)
            {
                StatusText = $"{FormatTimeRemaining(remaining.Value)} remaining";
            }
        }
    }

    private static string FormatTimeRemaining(TimeSpan remaining)
    {
        var parts = new List<string>();

        int weeks = (int)(remaining.TotalDays / 7);
        int days = remaining.Days % 7;
        int hours = remaining.Hours;
        int minutes = remaining.Minutes;

        if (weeks > 0)
        {
            parts.Add($"{weeks}w");
            if (days > 0) parts.Add($"{days}d");
            if (hours > 0) parts.Add($"{hours}h");
            if (minutes > 0) parts.Add($"{minutes}m");
        }
        else if (days > 0)
        {
            parts.Add($"{days}d");
            if (hours > 0) parts.Add($"{hours}h");
            if (minutes > 0) parts.Add($"{minutes}m");
        }
        else if (hours > 0)
        {
            parts.Add($"{hours}h");
            if (minutes > 0) parts.Add($"{minutes}m");
        }
        else
        {
            parts.Add($"{Math.Max(0, minutes)}m");
        }

        return string.Join(" ", parts);
    }

    public void Dispose()
    {
        if (_updateTimer != null)
        {
            _updateTimer.Stop();
        }
    }
}
