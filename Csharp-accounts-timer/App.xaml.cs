using Microsoft.UI.Xaml;
using System.IO;

namespace AccountTimer;

public partial class App : Application
{
    private Window? _window;

    public static string LogPath { get; } = Path.Combine(
        Directory.GetCurrentDirectory(),
        "logs",
        "error.log");

    public static void Log(string message)
    {
        try
        {
            var dir = Path.GetDirectoryName(LogPath)!;
            Directory.CreateDirectory(dir);
            File.AppendAllText(LogPath, $"[{DateTime.Now:O}] {message}{Environment.NewLine}");
        }
        catch
        {
            // Ignore logging failures
        }
    }

    public App()
    {
        AppDomain.CurrentDomain.UnhandledException += (_, e) =>
            Log($"AppDomain.UnhandledException: {e.ExceptionObject}");
        TaskScheduler.UnobservedTaskException += (_, e) =>
            Log($"TaskScheduler.UnobservedTaskException: {e.Exception}");
        UnhandledException += OnUnhandledException;

        try
        {
            Log("App ctor starting");
            InitializeComponent();
            Log("App InitializeComponent complete");
        }
        catch (Exception ex)
        {
            Log($"App ctor exception: {ex}");
            throw;
        }
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        try
        {
            Log("OnLaunched starting");
            _window = new MainWindow();
            Log("MainWindow created, activating");
            _window.Activate();
            Log("MainWindow activated");
        }
        catch (Exception ex)
        {
            Log($"OnLaunched exception: {ex}");
            throw;
        }
    }

    private void OnUnhandledException(object sender, Microsoft.UI.Xaml.UnhandledExceptionEventArgs e)
    {
        Log($"Xaml UnhandledException: {e.Message}\n{e.Exception}");
    }
}
