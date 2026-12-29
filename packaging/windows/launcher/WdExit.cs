// The single-file WD.exe. It carries the whole program as a zip, unpacks
// it and starts it. TUN mode needs a Windows service, which has to live under
// Program Files, so the first run asks for administrator rights once. Without
// them the program still runs from LocalAppData, with the system proxy only.
// Compiled by the csc.exe that ships with Windows, so C# 5 only.
using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Security.Cryptography;
using System.Security.Principal;
using System.ServiceProcess;
using System.Windows.Forms;
using Microsoft.Win32;

static class Launcher
{
    const string Service = "WdExitAgent";
    const string Title = "WD";

    static readonly string Installed = Path.Combine(
        Environment.GetEnvironmentVariable("ProgramW6432")
            ?? Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),
        "WdExit");
    static readonly string Local = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "WdExit");

    [STAThread]
    static int Main(string[] args)
    {
        try
        {
            if (args.Length == 1 && args[0] == "--install-service") { InstallService(); return 0; }
            if (args.Length == 1 && args[0] == "--uninstall") { return Uninstall(); }
            Run(args);
            return 0;
        }
        catch (Exception e)
        {
            MessageBox.Show(e.Message, Title, MessageBoxButtons.OK, MessageBoxIcon.Error);
            return 1;
        }
    }

    static void Run(string[] args)
    {
        string hash = PayloadHash();
        bool running = Process.GetProcessesByName("wd-exit").Length > 0;
        string declined = Path.Combine(Local, "service-declined");
        // Another version is still running: its files cannot be replaced, and
        // this one has nothing unpacked to start.
        if (running && !IsInstalled(hash) && Read(Path.Combine(Local, "app", ".payload")) != hash)
        {
            MessageBox.Show("旧版本的 WD 正在运行。请先在托盘图标里退出它，再打开新版本。", Title);
            return;
        }
        if (!running && !IsInstalled(hash) && Read(declined) != hash)
        {
            try
            {
                if (Elevate("--install-service") != 0) Write(declined, hash);
            }
            catch (Win32Exception e)
            {
                if (e.NativeErrorCode != 1223) throw; // 1223: the prompt was refused
                Write(declined, hash);
            }
        }

        string dir = Installed;
        if (!IsInstalled(hash))
        {
            dir = Path.Combine(Local, "app");
            // A running program holds its files; its own window comes forward.
            if (!running && Read(Path.Combine(dir, ".payload")) != hash) Extract(dir, hash);
        }

        InstallWebView2(dir);

        var start = new ProcessStartInfo(Path.Combine(dir, "wd-exit.exe"));
        start.WorkingDirectory = dir;
        start.UseShellExecute = false;
        start.Arguments = args.Length == 0 ? "" : "\"" + string.Join("\" \"", args) + "\"";
        Process.Start(start);
    }

    // The interface is a web page shown by the WebView2 runtime. Windows 11 and
    // most Windows 10 machines have it. On the others, Microsoft's bootstrapper,
    // shipped with the program, downloads it and installs it for this user.
    static void InstallWebView2(string dir)
    {
        if (HasWebView2()) return;
        string setup = Path.Combine(dir, "MicrosoftEdgeWebview2Setup.exe");
        if (!File.Exists(setup)) return;
        var start = new ProcessStartInfo(setup, "/install");
        start.UseShellExecute = true;
        try
        {
            using (var process = Process.Start(start)) process.WaitForExit();
        }
        catch (Win32Exception)
        {
            // Refused or blocked: the program still starts and says what is missing.
        }
    }

    static bool HasWebView2()
    {
        const string client = @"Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
        return HasVersion(RegistryHive.LocalMachine, @"SOFTWARE\" + client)
            || HasVersion(RegistryHive.CurrentUser, @"Software\" + client);
    }

    // The machine-wide entry is in the 32-bit view; the per-user one is shared.
    static bool HasVersion(RegistryHive hive, string path)
    {
        using (var root = RegistryKey.OpenBaseKey(hive, RegistryView.Registry32))
        using (var key = root.OpenSubKey(path))
        {
            var version = key == null ? null : key.GetValue("pv") as string;
            return !string.IsNullOrEmpty(version) && version != "0.0.0.0";
        }
    }

    static bool IsInstalled(string hash)
    {
        return Read(Path.Combine(Installed, ".payload")) == hash && FindService() != null;
    }

    static ServiceController FindService()
    {
        foreach (var service in ServiceController.GetServices())
            if (service.ServiceName == Service) return service;
        return null;
    }

    static void StopService()
    {
        var service = FindService();
        if (service == null || service.Status == ServiceControllerStatus.Stopped) return;
        if (service.Status != ServiceControllerStatus.StopPending) service.Stop();
        service.WaitForStatus(ServiceControllerStatus.Stopped, TimeSpan.FromSeconds(40));
    }

    // Runs elevated. It unpacks from this exe straight into Program Files, so
    // nothing the service runs ever passes through a folder a user can write.
    static void InstallService()
    {
        string agent = Path.Combine(Installed, "wd-agent.exe");
        if (FindService() != null)
        {
            StopService();
            // The old service's network changes are undone before an upgrade.
            if (File.Exists(agent)) Check(agent, "--recover-state");
        }
        Extract(Installed, PayloadHash());
        string verb = FindService() == null ? "create " : "config ";
        string command = verb + Service + " binPath= \"\\\"" + agent + "\\\" --service\"";
        if (verb == "create ") command += " start= demand DisplayName= \"WD 网络服务\"";
        Check("sc.exe", command);
        // SYSTEM and administrators: full control. Signed-in users: query and start.
        Check("sc.exe", "sdset " + Service + " D:P(A;;0xF01FF;;;SY)(A;;0xF01FF;;;BA)(A;;0x14;;;IU)");
        Check(agent, "--validate-only");
    }

    static int Uninstall()
    {
        if (!new WindowsPrincipal(WindowsIdentity.GetCurrent()).IsInRole(WindowsBuiltInRole.Administrator))
        {
            int code = Elevate("--uninstall");
            // The administrator may be another account: clean this one here.
            if (code == 0) RemoveUserData();
            return code;
        }
        if (Process.GetProcessesByName("wd-exit").Length > 0)
            throw new Exception("请先退出 WD 再卸载。");
        string agent = Path.Combine(Installed, "wd-agent.exe");
        if (FindService() != null)
        {
            StopService();
            if (File.Exists(agent))
            {
                // Kill switch first, then the network settings.
                Check(agent, "--emergency-remove-kill-switch");
                Check(agent, "--recover-state");
                Check(agent, "--finalize-uninstall");
            }
            Check("sc.exe", "delete " + Service);
        }
        if (Directory.Exists(Installed)) Directory.Delete(Installed, true);
        RemoveUserData();
        MessageBox.Show("已卸载。", Title);
        return 0;
    }

    // What this user's copy left behind: the unpacked program, the web view
    // profile (earlier builds kept it under wd\web) and the sign-in entry.
    static void RemoveUserData()
    {
        string local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        foreach (string dir in new[] {
            Path.Combine(Local, "app"), Path.Combine(Local, "web"), Path.Combine(local, "wd", "web") })
        {
            // A file still held by the closing web view must not stop the rest.
            try { if (Directory.Exists(dir)) Directory.Delete(dir, true); }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }
        string declined = Path.Combine(Local, "service-declined");
        if (File.Exists(declined)) File.Delete(declined);
        using (var run = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Run", true))
            if (run != null) run.DeleteValue("WdExit", false);
    }

    static int Elevate(string argument)
    {
        var start = new ProcessStartInfo(Assembly.GetExecutingAssembly().Location, argument);
        start.UseShellExecute = true;
        start.Verb = "runas";
        using (var process = Process.Start(start))
        {
            process.WaitForExit();
            return process.ExitCode;
        }
    }

    static void Check(string file, string arguments)
    {
        var start = new ProcessStartInfo(file, arguments);
        start.UseShellExecute = false;
        start.CreateNoWindow = true;
        using (var process = Process.Start(start))
        {
            process.WaitForExit();
            if (process.ExitCode != 0)
                throw new Exception(Path.GetFileName(file) + " " + arguments + " 失败，退出码 " + process.ExitCode);
        }
    }

    static Stream Payload()
    {
        return Assembly.GetExecutingAssembly().GetManifestResourceStream("payload.zip");
    }

    static string PayloadHash()
    {
        using (var sha = SHA256.Create())
        using (var payload = Payload())
            return BitConverter.ToString(sha.ComputeHash(payload)).Replace("-", "");
    }

    static void Extract(string dir, string hash)
    {
        string root = Path.GetFullPath(dir) + Path.DirectorySeparatorChar;
        string stamp = Path.Combine(root, ".payload");
        Directory.CreateDirectory(root);
        // Written last: an interrupted extraction is done again next time.
        File.Delete(stamp);
        using (var payload = Payload())
        using (var zip = new ZipArchive(payload, ZipArchiveMode.Read))
        {
            foreach (var entry in zip.Entries)
            {
                string target = Path.GetFullPath(Path.Combine(root, entry.FullName.Replace('\\', '/')));
                if (!target.StartsWith(root, StringComparison.OrdinalIgnoreCase))
                    throw new Exception("安装包内容无效。");
                if (entry.Name.Length == 0) continue;
                Directory.CreateDirectory(Path.GetDirectoryName(target));
                using (var input = entry.Open())
                using (var output = File.Create(target))
                    input.CopyTo(output);
            }
        }
        File.WriteAllText(stamp, hash);
    }

    static string Read(string path)
    {
        return File.Exists(path) ? File.ReadAllText(path) : null;
    }

    static void Write(string path, string text)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(path));
        File.WriteAllText(path, text);
    }
}
