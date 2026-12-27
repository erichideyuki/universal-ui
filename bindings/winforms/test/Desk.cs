// SPDX-License-Identifier: MPL-2.0

using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;

namespace UniversalUI.WinForms.Test
{
    /// <summary>
    /// Runs the tests on a desktop of their own, which nobody sees and which is gone after them. On that of the user, Windows
    /// brings the window of a button to the front when a client of accessibility presses it, one of Windows Forms too, and the
    /// keys the user holds down are seen by the tests. With .NET 10 some of them take ten times as long there: in parts at
    /// the same time ("1/3", "2/3", "3/3") they are as quick as before.
    /// </summary>
    static class Desk
    {
        const string Mark = "UUI_TEST_DESKTOP";

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        struct Startup
        {
            public int Size; public string Reserved, Desktop, Title;
            public int X, Y, Width, Height, Columns, Rows, Fill, Flags;
            public short Show, More; public IntPtr MoreData, In, Out, Error;
        }
        [StructLayout(LayoutKind.Sequential)]
        struct Started { public IntPtr Process, Thread; public int ProcessId, ThreadId; }

        [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern IntPtr CreateDesktopW(string name, IntPtr device, IntPtr mode, int flags, int access, IntPtr security);
        [DllImport("user32.dll")] static extern bool CloseDesktop(IntPtr desktop);
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern bool CreateProcessW(string program, StringBuilder line, IntPtr process, IntPtr thread, bool inherit, int flags, IntPtr environment, string folder, ref Startup startup, out Started started);
        [DllImport("kernel32.dll")] static extern int ResumeThread(IntPtr thread);
        [DllImport("kernel32.dll")] static extern IntPtr GetStdHandle(int which);
        [DllImport("kernel32.dll")] static extern bool SetHandleInformation(IntPtr handle, int mask, int flags);
        [DllImport("kernel32.dll")] static extern int WaitForSingleObject(IntPtr handle, int ms);
        [DllImport("kernel32.dll")] static extern bool GetExitCodeProcess(IntPtr process, out int code);
        [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
        [DllImport("kernel32.dll")] static extern IntPtr GetCommandLineW();
        [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr CreateJobObjectW(IntPtr security, IntPtr name);
        [DllImport("kernel32.dll")] static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);
        [DllImport("kernel32.dll")] static extern bool SetInformationJobObject(IntPtr job, int what, ref Limits limits, int size);
        [StructLayout(LayoutKind.Sequential)]
        struct Limits
        {
            public long ProcessTime, JobTime; public int Flags; public UIntPtr Least, Most; public int Processes; public UIntPtr Affinity; public int Priority, Scheduling;
            public ulong R1, R2, R3, R4, R5, R6; public UIntPtr M1, M2, M3, M4;
        }

        /// <summary>This is the process on that desktop.</summary>
        internal static readonly bool IsHere = Environment.GetEnvironmentVariable(Mark) != null;

        /// <summary>Starts it and waits for it; its answer.</summary>
        internal static int Run()
        {
            int code;
            string name = "uui-test-" + Process.GetCurrentProcess().Id;
            IntPtr desktop = CreateDesktopW(name, IntPtr.Zero, IntPtr.Zero, 0, 0x01FF, IntPtr.Zero);
            if (desktop == IntPtr.Zero) throw new Win32Exception();
            // with this one the other ends too, also when it is killed
            IntPtr job = CreateJobObjectW(IntPtr.Zero, IntPtr.Zero);
            var limits = new Limits { Flags = 0x2000 };
            SetInformationJobObject(job, 9, ref limits, Marshal.SizeOf(typeof(Limits)));
            try
            {
                Environment.SetEnvironmentVariable(Mark, name);
                var s = new Startup { Desktop = name, Flags = 0x100, In = GetStdHandle(-10), Out = GetStdHandle(-11), Error = GetStdHandle(-12) };
                s.Size = Marshal.SizeOf(typeof(Startup));
                foreach (IntPtr h in new[] { s.In, s.Out, s.Error }) SetHandleInformation(h, 1, 1);
                Started p;
                var line = new StringBuilder(Marshal.PtrToStringUni(GetCommandLineW()));
                // suspended until it is in the job
                if (!CreateProcessW(null, line, IntPtr.Zero, IntPtr.Zero, true, 4, IntPtr.Zero, null, ref s, out p)) throw new Win32Exception();
                AssignProcessToJobObject(job, p.Process);
                ResumeThread(p.Thread);
                WaitForSingleObject(p.Process, -1);
                GetExitCodeProcess(p.Process, out code);
                CloseHandle(p.Thread);
                CloseHandle(p.Process);
            }
            finally { Environment.SetEnvironmentVariable(Mark, null); CloseHandle(job); CloseDesktop(desktop); }
            return code;
        }
    }
}
