using AccountTimer.ViewModels;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System.IO;
using Windows.Graphics;

namespace AccountTimer;

public sealed partial class MainWindow : Window
{
    public MainViewModel ViewModel { get; }

    private bool _suppressGlobalComboChange;
    private bool _suppressSortComboChange;
    private readonly DispatcherQueueTimer _infoBarTimer;

    public MainWindow()
    {
        App.Log("MainWindow ctor: InitializeComponent");
        InitializeComponent();
        App.Log("MainWindow ctor: InitializeComponent done");

        ViewModel = new MainViewModel();
        ViewModel.OnNotification = ShowNotification;
        ViewModel.OnConfirmAsync = ShowConfirmDialogAsync;
        ViewModel.PropertyChanged += ViewModel_PropertyChanged;

        _infoBarTimer = DispatcherQueue.CreateTimer();
        _infoBarTimer.Interval = TimeSpan.FromSeconds(3.5);
        _infoBarTimer.IsRepeating = false;
        _infoBarTimer.Tick += (_, _) => StatusInfoBar.IsOpen = false;

        App.Log("MainWindow ctor: setting title bar");
        ExtendsContentIntoTitleBar = true;
        SetTitleBar(AppTitleBar);

        var version = System.Reflection.Assembly.GetExecutingAssembly()
            .GetName().Version;
        if (version != null)
        {
            AppVersionText.Text = $"v{version.Major}.{version.Minor}.{version.Build}";
        }

        App.Log("MainWindow ctor: ConfigureWindowChrome");
        ConfigureWindowChrome();

        RootGrid.Loaded += async (_, _) =>
        {
            try
            {
                App.Log("RootGrid.Loaded: InitializeAsync starting");
                await ViewModel.InitializeAsync();
                App.Log($"RootGrid.Loaded: InitializeAsync done (lists={ViewModel.AccountLists.Count})");
                SyncActiveListUI();
                App.Log("RootGrid.Loaded: SyncActiveListUI done");
            }
            catch (Exception ex)
            {
                App.Log($"RootGrid.Loaded exception: {ex}");
            }
        };
    }

    private void ConfigureWindowChrome()
    {
        try
        {
            var appWindow = AppWindow;
            if (appWindow == null)
                return;

            appWindow.Title = "Account Timer";
            appWindow.Resize(new SizeInt32(1200, 760));

            var iconPath = Path.Combine(AppContext.BaseDirectory, "Assets", "app.ico");
            if (File.Exists(iconPath))
            {
                appWindow.SetIcon(iconPath);
            }
        }
        catch
        {
            // Safe fallback if running on an unsupported window host
        }
    }

    private void ViewModel_PropertyChanged(object? sender, System.ComponentModel.PropertyChangedEventArgs e)
    {
        if (e.PropertyName == nameof(MainViewModel.SelectedAccountList))
        {
            SyncActiveListUI();
        }
    }

    private void SyncActiveListUI()
    {
        var selected = ViewModel.SelectedAccountList;
        NoListEmptyState.Visibility = selected == null ? Visibility.Visible : Visibility.Collapsed;
        ActiveListPanel.Visibility = selected != null ? Visibility.Visible : Visibility.Collapsed;
        EmptyAccountsState.Visibility = selected != null && selected.Accounts.Count == 0
            ? Visibility.Visible
            : Visibility.Collapsed;

        if (selected != null)
        {
            AccountSearchBox.Text = selected.SearchQuery;
            SyncGlobalDurationCombo(selected.GlobalResetDurationDays ?? 7);
            SyncSortControls(selected.SortOption, selected.SortDescending);
        }
        else
        {
            AccountSearchBox.Text = string.Empty;
        }

        UpdateSearchEmptyState();
    }

    private void SyncSortControls(AccountSortOption option, bool descending)
    {
        _suppressSortComboChange = true;
        try
        {
            SortOptionCombo.SelectedIndex = option switch
            {
                AccountSortOption.Name => 1,
                AccountSortOption.Suspension => 2,
                AccountSortOption.Availability => 3,
                AccountSortOption.Status => 4,
                _ => 0
            };

            SortDirectionIcon.Glyph = descending ? "\uE74B" : "\uE74A";
            ToolTipService.SetToolTip(SortDirectionButton, descending ? "Descending order (click to switch)" : "Ascending order (click to switch)");
        }
        finally
        {
            _suppressSortComboChange = false;
        }
    }

    private void SortOptionCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_suppressSortComboChange || ViewModel?.SelectedAccountList == null)
            return;

        if (SortOptionCombo.SelectedItem is ComboBoxItem item &&
            Enum.TryParse<AccountSortOption>(item.Tag?.ToString(), out var option))
        {
            ViewModel.SelectedAccountList.SortOption = option;
        }
    }

    private void SortDirectionButton_Click(object sender, RoutedEventArgs e)
    {
        var selected = ViewModel.SelectedAccountList;
        if (selected == null)
            return;

        selected.SortDescending = !selected.SortDescending;
        SyncSortControls(selected.SortOption, selected.SortDescending);
    }

    private void AccountSearchBox_TextChanged(AutoSuggestBox sender, AutoSuggestBoxTextChangedEventArgs args)
    {
        if (ViewModel.SelectedAccountList == null)
            return;

        if (args.Reason == AutoSuggestionBoxTextChangeReason.UserInput)
        {
            ViewModel.SelectedAccountList.SearchQuery = sender.Text;
        }

        UpdateSearchEmptyState();
    }

    private void UpdateSearchEmptyState()
    {
        var selected = ViewModel.SelectedAccountList;
        NoSearchResultsState.Visibility = selected != null && selected.HasNoSearchResults
            ? Visibility.Visible
            : Visibility.Collapsed;
    }

    private void SyncGlobalDurationCombo(int days)
    {
        _suppressGlobalComboChange = true;
        try
        {
            var customItem = GlobalDurationCombo.Items
                .OfType<ComboBoxItem>()
                .FirstOrDefault(i => i.Tag?.ToString() == "custom");

            switch (days)
            {
                case 7:
                    GlobalDurationCombo.SelectedIndex = 0;
                    if (customItem != null) customItem.Content = "Custom...";
                    break;
                case 14:
                    GlobalDurationCombo.SelectedIndex = 1;
                    if (customItem != null) customItem.Content = "Custom...";
                    break;
                case 30:
                    GlobalDurationCombo.SelectedIndex = 2;
                    if (customItem != null) customItem.Content = "Custom...";
                    break;
                default:
                    if (customItem != null)
                    {
                        customItem.Content = $"Custom ({days} days)";
                        GlobalDurationCombo.SelectedItem = customItem;
                    }
                    break;
            }
        }
        finally
        {
            _suppressGlobalComboChange = false;
        }
    }

    private void ShowNotification(string title, string message, NotificationSeverity severity)
    {
        StatusInfoBar.Title = title;
        StatusInfoBar.Message = message;
        StatusInfoBar.Severity = severity switch
        {
            NotificationSeverity.Success => InfoBarSeverity.Success,
            NotificationSeverity.Warning => InfoBarSeverity.Warning,
            NotificationSeverity.Error => InfoBarSeverity.Error,
            _ => InfoBarSeverity.Informational
        };
        StatusInfoBar.IsOpen = true;
        _infoBarTimer.Stop();
        _infoBarTimer.Start();
    }

    private async Task<bool> ShowConfirmDialogAsync(string title, string content, string primaryText, string closeText)
    {
        var dialog = new ContentDialog
        {
            Title = title,
            Content = content,
            PrimaryButtonText = primaryText,
            CloseButtonText = closeText,
            DefaultButton = ContentDialogButton.Close,
            XamlRoot = RootGrid.XamlRoot
        };

        var result = await dialog.ShowAsync();
        return result == ContentDialogResult.Primary;
    }

    private void ToggleSidebar_Click(object sender, RoutedEventArgs e)
    {
        MainSplitView.IsPaneOpen = !MainSplitView.IsPaneOpen;
    }

    private void ListsView_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        SyncActiveListUI();
    }

    private async void AddListButton_Click(object sender, RoutedEventArgs e)
    {
        var textBox = new TextBox
        {
            PlaceholderText = "e.g., Work, Social, Trials",
            MinWidth = 300
        };

        var dialog = new ContentDialog
        {
            Title = "Add Account List",
            Content = textBox,
            PrimaryButtonText = "Add",
            CloseButtonText = "Cancel",
            DefaultButton = ContentDialogButton.Primary,
            XamlRoot = RootGrid.XamlRoot
        };

        var result = await dialog.ShowAsync();
        if (result == ContentDialogResult.Primary && !string.IsNullOrWhiteSpace(textBox.Text))
        {
            await ViewModel.AddAccountListCommand.ExecuteAsync(textBox.Text);
        }
    }

    private async void DeleteListButton_Click(object sender, RoutedEventArgs e)
    {
        if (sender is Button button && button.Tag is AccountListViewModel listVm)
        {
            var confirmed = await ShowConfirmDialogAsync(
                "Delete Account List",
                $"Are you sure you want to delete '{listVm.Name}' and all its accounts?",
                "Delete",
                "Cancel");

            if (confirmed)
            {
                await ViewModel.DeleteAccountListCommand.ExecuteAsync(listVm);
            }
        }
    }

    private async void AddAccountsButton_Click(object sender, RoutedEventArgs e)
    {
        if (ViewModel.SelectedAccountList == null)
            return;

        var textBox = new TextBox
        {
            PlaceholderText = "Paste one email per line...",
            AcceptsReturn = true,
            TextWrapping = TextWrapping.Wrap,
            Height = 200,
            MinWidth = 400
        };

        var dialog = new ContentDialog
        {
            Title = "Add Accounts",
            Content = textBox,
            PrimaryButtonText = "Add",
            CloseButtonText = "Cancel",
            DefaultButton = ContentDialogButton.Primary,
            XamlRoot = RootGrid.XamlRoot
        };

        var result = await dialog.ShowAsync();
        if (result == ContentDialogResult.Primary && !string.IsNullOrWhiteSpace(textBox.Text))
        {
            await ViewModel.AddAccountsCommand.ExecuteAsync((ViewModel.SelectedAccountList.Id, textBox.Text));
        }
    }

    private async void GlobalDurationCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_suppressGlobalComboChange || ViewModel.SelectedAccountList == null)
            return;

        if (GlobalDurationCombo.SelectedItem is not ComboBoxItem item)
            return;

        var tagValue = item.Tag?.ToString();
        if (tagValue == "custom")
        {
            var days = await PromptCustomDurationAsync(ViewModel.SelectedAccountList.GlobalResetDurationDays ?? 7);
            if (days.HasValue)
            {
                await ViewModel.SetGlobalResetDurationCommand.ExecuteAsync((ViewModel.SelectedAccountList.Id, days.Value));
            }
            else
            {
                SyncGlobalDurationCombo(ViewModel.SelectedAccountList.GlobalResetDurationDays ?? 7);
            }
        }
        else if (int.TryParse(tagValue, out var days))
        {
            await ViewModel.SetGlobalResetDurationCommand.ExecuteAsync((ViewModel.SelectedAccountList.Id, days));
        }
    }

    private async void AccountDurationPreset_Click(object sender, RoutedEventArgs e)
    {
        if (sender is MenuFlyoutItem item &&
            item.DataContext is AccountViewModel accountVm &&
            int.TryParse(item.Tag?.ToString(), out var days))
        {
            await accountVm.SetDurationAsync(days);
        }
    }

    private async void AccountDurationCustom_Click(object sender, RoutedEventArgs e)
    {
        if (sender is MenuFlyoutItem item && item.DataContext is AccountViewModel accountVm)
        {
            var days = await PromptCustomDurationAsync(accountVm.EffectiveDurationDays ?? 7);
            if (days.HasValue)
            {
                await accountVm.SetDurationAsync(days.Value);
            }
        }
    }

    private async Task<int?> PromptCustomDurationAsync(int initialDays)
    {
        var numberBox = new NumberBox
        {
            Header = "Number of days (1–365)",
            Minimum = 1,
            Maximum = 365,
            Value = Math.Clamp(initialDays, 1, 365),
            SpinButtonPlacementMode = NumberBoxSpinButtonPlacementMode.Inline,
            MinWidth = 220
        };

        var dialog = new ContentDialog
        {
            Title = "Custom Reset Duration",
            Content = numberBox,
            PrimaryButtonText = "Set",
            CloseButtonText = "Cancel",
            DefaultButton = ContentDialogButton.Primary,
            XamlRoot = RootGrid.XamlRoot
        };

        var result = await dialog.ShowAsync();
        if (result == ContentDialogResult.Primary && !double.IsNaN(numberBox.Value))
        {
            return (int)Math.Clamp(Math.Round(numberBox.Value), 1, 365);
        }
        return null;
    }
}
