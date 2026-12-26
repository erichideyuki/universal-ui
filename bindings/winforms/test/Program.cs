// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;
using UniversalUI.Demo;

namespace UniversalUI.WinForms.Test
{
    // UniversalUI.WinForms.Test.exe [shots FOLDER [THEME] | NAME OF A TEST...]
    //
    // The windows are far from the screen and never active, and messages go only to their handles: nothing here is seen, takes the
    // keyboard or uses the clipboard. Exits with 1 when something failed.
    static partial class Program
    {
        const int WM_KEYDOWN = 0x100, WM_CHAR = 0x102, WM_MOUSEMOVE = 0x200, WM_LBUTTONDOWN = 0x201, WM_LBUTTONUP = 0x202, WM_MOUSEWHEEL = 0x20A;

        [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h, int m, IntPtr w, IntPtr l);
        [DllImport("user32.dll")] static extern IntPtr SendMessageW(IntPtr h, int m, IntPtr w, IntPtr l);
        [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
        [DllImport("user32.dll")] static extern int GetWindowThreadProcessId(IntPtr h, out int process);
        [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out Native.Box r);
        [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
        [DllImport("user32.dll")] static extern int GetWindowLongW(IntPtr h, int what);
        [DllImport("user32.dll")] static extern IntPtr GetClassLongW(IntPtr h, int what);
        [DllImport("user32.dll")] static extern IntPtr GetClassLongPtrW(IntPtr h, int what);
        static IntPtr ModuleOfClass(IntPtr h) { return IntPtr.Size == 8 ? GetClassLongPtrW(h, -16) : GetClassLongW(h, -16); }
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern IntPtr GetModuleHandleW(string name);
        [DllImport("user32.dll")] static extern int GetGuiResources(IntPtr process, int which);
        [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, int flags);

        static int checks, failures;
        static bool stole;
        internal static void Check(bool ok, string what)
        {
            checks++;
            if (ok) return;
            failures++;
            Console.WriteLine("  FAIL " + what);
        }
        internal static void Same(object got, object wanted, string what) { Check(Equals(got, wanted), what + ": " + (got ?? "null") + ", wanted " + (wanted ?? "null")); }

        /// <summary>Handles the messages for a while, or until something is so.</summary>
        internal static bool Pump(int ms = 30, Func<bool> until = null)
        {
            Stopwatch t = Stopwatch.StartNew();
            do
            {
                Application.DoEvents();
                if (until != null && until()) return true;
                // a client of accessibility waits for each answer
                Thread.Sleep(until == null ? 1 : 0);
            } while (t.ElapsedMilliseconds < ms);
            int process;
            GetWindowThreadProcessId(GetForegroundWindow(), out process);
            stole |= process == Process.GetCurrentProcess().Id;
            return until == null || until();
        }

        /// <summary>A form nobody sees.</summary>
        class Far : Form
        {
            public Far()
            {
                AutoScaleDimensions = new SizeF(96, 96);
                AutoScaleMode = AutoScaleMode.Dpi;
                FormBorderStyle = FormBorderStyle.None;
                ShowInTaskbar = false;
                StartPosition = FormStartPosition.Manual;
                Location = new Point(-32000, -32000);
                ClientSize = new Size(700, 500);
            }
            protected override bool ShowWithoutActivation { get { return true; } }
            protected override CreateParams CreateParams { get { CreateParams p = base.CreateParams; p.ExStyle |= 0x08000080; return p; } }
        }
        class FarDemo : DemoForm
        {
            public FarDemo() { ShowInTaskbar = false; StartPosition = FormStartPosition.Manual; Location = new Point(-32000, -32000); }
            protected override bool ShowWithoutActivation { get { return true; } }
            protected override CreateParams CreateParams { get { CreateParams p = base.CreateParams; p.ExStyle |= 0x08000080; return p; } }
        }

        static IntPtr At(int x, int y) { return (IntPtr)((y << 16) | (x & 0xFFFF)); }
        internal static void Click(Control c, int x, int y)
        {
            PostMessageW(c.Handle, WM_MOUSEMOVE, IntPtr.Zero, At(x, y));
            PostMessageW(c.Handle, WM_LBUTTONDOWN, (IntPtr)1, At(x, y));
            PostMessageW(c.Handle, WM_LBUTTONUP, IntPtr.Zero, At(x, y));
            Pump();
        }
        internal static void Click(Control c) { Click(c, c.Width / 2, c.Height / 2); }
        internal static void Key(Control c, Keys key) { PostMessageW(c.Handle, WM_KEYDOWN, (IntPtr)(int)key, (IntPtr)1); Pump(10); }
        /// <summary>The key goes down and up: a button of Windows Forms acts when it goes up.</summary>
        internal static void Stroke(Control c, Keys key) { PostMessageW(c.Handle, WM_KEYDOWN, (IntPtr)(int)key, (IntPtr)1); PostMessageW(c.Handle, 0x101, (IntPtr)(int)key, unchecked((IntPtr)(int)0xC0000001)); Pump(10); }
        internal static void Type(Control c, string text) { foreach (char k in text) PostMessageW(c.Handle, WM_CHAR, (IntPtr)k, (IntPtr)1); Pump(10); }

        /// <summary>The keyboard comes to it, which in a window that is never active only a message tells.</summary>
        internal static void Focus(Control c) { SendMessageW(c.Handle, 0x07, IntPtr.Zero, IntPtr.Zero); Pump(5); }

        static Bitmap Picture(Control c)
        {
            var b = new Bitmap(c.Width, c.Height, PixelFormat.Format32bppRgb);
            c.DrawToBitmap(b, new Rectangle(Point.Empty, c.Size));
            return b;
        }
        /// <summary>A window that is not of a control: a popup.</summary>
        static Bitmap Picture(IntPtr window)
        {
            Native.Box r;
            GetWindowRect(window, out r);
            var b = new Bitmap(Math.Max(1, r.Right - r.Left), Math.Max(1, r.Bottom - r.Top), PixelFormat.Format32bppRgb);
            using (Graphics g = Graphics.FromImage(b))
            {
                IntPtr dc = g.GetHdc();
                SendMessageW(window, 0x318, dc, (IntPtr)4);
                g.ReleaseHdc(dc);
            }
            return b;
        }
        static int Colors(Bitmap b)
        {
            var all = new HashSet<int>();
            for (int y = 0; y < b.Height; y += 2) for (int x = 0; x < b.Width; x += 2) all.Add(b.GetPixel(x, y).ToArgb());
            return all.Count;
        }

        /// <summary>A popup as the compositor has it, with its transparency.</summary>
        static Bitmap Composed(IntPtr window)
        {
            Native.Box r;
            GetWindowRect(window, out r);
            var b = new Bitmap(Math.Max(1, r.Right - r.Left), Math.Max(1, r.Bottom - r.Top), PixelFormat.Format32bppArgb);
            using (Graphics g = Graphics.FromImage(b))
            {
                IntPtr dc = g.GetHdc();
                PrintWindow(window, dc, 2);
                g.ReleaseHdc(dc);
            }
            return b;
        }

        static void PopupShots(string folder)
        {
            foreach (string theme in new[] { "winui", "w9x", "material", "macos" })
            {
                var select = new UniversalSelect { Theme = theme, Width = 200 };
                select.Items.AddRange("Belém", "Curitiba", "Manaus");
                var menu = new UniversalMenuButton { Text = "Menu", Theme = theme, Width = 120 };
                menu.Items.AddRange(new UniversalItem("Cut", UniversalIcon.Cut) { Trailing = "Ctrl+X" }, new UniversalItem { Separator = true }, new UniversalItem("Paste"));
                var date = new UniversalDatePicker { Theme = theme };
                using (With(select, menu, date))
                {
                    int i = 0;
                    foreach (UniversalControl c in new UniversalControl[] { select, menu, date })
                    {
                        c.Set(Prop.Open, true);
                        Pump(400);
                        foreach (IntPtr w in c.Popups())
                        {
                            using (Bitmap b = Picture(w)) b.Save(Path.Combine(folder, "popup-" + theme + "-" + i + ".png"));
                            using (Bitmap b = Composed(w)) b.Save(Path.Combine(folder, "layer-" + theme + "-" + i + ".png"));
                        }
                        c.Set(Prop.Open, false);
                        Pump(100);
                        i++;
                    }
                }
            }
        }

        static void Shots(string folder, string only)
        {
            Directory.CreateDirectory(folder);
            PopupShots(folder);
            foreach (string theme in only == null ? new[] { "winui", "w9x", "material", "macos" } : new[] { only })
            {
                using (var form = new FarDemo())
                {
                    form.Show();
                    form.Choose(theme);
                    if (theme == "material") form.Choose("dark");
                    for (int i = 1; i <= form.PageCount; i++)
                    {
                        form.Choose(i.ToString());
                        Pump(60);
                        using (Bitmap b = Picture(form)) b.Save(Path.Combine(folder, theme + "-" + i + ".png"));
                    }
                }
            }
        }

        [STAThread]
        static int Main(string[] args)
        {
#if NET
            Application.SetHighDpiMode(HighDpiMode.PerMonitorV2);
#endif
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Application.SetUnhandledExceptionMode(UnhandledExceptionMode.ThrowException);
            UniversalControl.Quiet = true;
            if (!Native.Available) { Console.WriteLine(Native.Problem); return 1; }
            if (args.Length > 1 && args[0] == "shots") { Shots(args[1], args.Length > 2 ? args[2] : null); return 0; }
            Stopwatch all = Stopwatch.StartNew();
            // the tests look at where things end; the one of movement asks for it
            UniversalTheme.Default.Motion = UniversalMotion.Off;
            foreach (var test in Tests())
            {
                if (args.Length > 0 && !args.Contains(test.Key)) continue;
                int before = failures;
                Stopwatch t = Stopwatch.StartNew();
                try { test.Value(); }
                catch (Exception e) { failures++; Console.WriteLine("  FAIL " + test.Key + ": " + e); }
                Console.WriteLine((failures == before ? "ok   " : "FAIL ") + test.Key + ", " + t.ElapsedMilliseconds + " ms");
            }
            Check(!stole, "a window of the test was in the foreground");
            Console.WriteLine((IntPtr.Size == 8 ? "x64 " : "x86 ") + Environment.Version + ": " + failures + " failures in " + checks + " checks, " + all.ElapsedMilliseconds + " ms");
            return failures == 0 ? 0 : 1;
        }

    }
}
