// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections.Generic;
using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

[assembly: InternalsVisibleTo("UniversalUI.WinForms.Test")]

namespace UniversalUI.WinForms
{
    /// <summary>The functions of uui.dll; what they do is in crates/uui-capi/include/uui.h.</summary>
    internal static class Native
    {
        const string Dll = "uui.dll";
        const uint Version = 1;

        [StructLayout(LayoutKind.Sequential)]
        internal struct Event { public uint Size, Component, Kind; public int Value; }

        [StructLayout(LayoutKind.Sequential)]
        struct Options { public uint Size, Flags; public IntPtr Window, Callback, User; }

        [StructLayout(LayoutKind.Sequential)]
        internal struct Pair { public int X, Y; }

        [StructLayout(LayoutKind.Sequential)]
        internal struct Box { public int Left, Top, Right, Bottom; }

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr LoadLibraryW(string file);

        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] static extern uint uui_version();
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Unicode, ExactSpelling = true)] static extern int uui_last_error([Out] char[] text, int room);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Unicode, ExactSpelling = true)] static extern int uui_themes([Out] char[] text, int room);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] static extern int uui_surface_create(ref Options options, out uint surface);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_surface_destroy(uint surface);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_surface_message(uint surface, IntPtr window, uint message, IntPtr w, IntPtr l, out IntPtr answer);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_component_create(uint surface, uint parent, uint kind);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_component_destroy(uint surface, uint component);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_set_int(uint surface, uint component, uint property, int value);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_get_int(uint surface, uint component, uint property, out int value);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Unicode, ExactSpelling = true)] static extern int uui_set_text(uint surface, uint component, uint property, string text, int length);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Unicode, ExactSpelling = true)] static extern int uui_get_text(uint surface, uint component, uint property, [Out] char[] text, int room);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Unicode, ExactSpelling = true)] internal static extern int uui_set_token(uint surface, string name, string value);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_measure(uint surface, uint component, int width, int height, out Pair size);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_rect(uint surface, uint component, out Box rect);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_color(uint surface, uint role);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_pixel(uint surface, int x, int y);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_tab(uint surface, int back);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_enter(uint surface, int back);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_popups(uint surface, [Out] IntPtr[] handles, int room);
        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)] internal static extern int uui_poll(uint surface, out Event e);

        static readonly object Gate = new object();
        static bool? available;
        static string problem = "";

        /// <summary>The DLL is there, for this processor and of this version. Without it the controls only draw their name, so
        /// that a designer that cannot find it still opens the form.</summary>
        internal static bool Available
        {
            get
            {
                lock (Gate)
                {
                    if (available == null) available = Load();
                    return available.Value;
                }
            }
        }

        /// <summary>Why it is not available.</summary>
        internal static string Problem { get { return problem; } }

        static bool Load()
        {
            string folder = IntPtr.Size == 8 ? "x64" : "x86";
            foreach (string at in Folders())
            {
                string[] names = { Path.Combine(Path.Combine(at, folder), Dll), Path.Combine(at, Dll) };
                foreach (string file in names)
                {
                    // one loaded by its path is the one the declarations above find
                    if (File.Exists(file) && LoadLibraryW(file) != IntPtr.Zero) return Check();
                }
            }
            problem = Dll + " was not found in the folder " + folder + " beside " + typeof(Native).Assembly.GetName().Name + ".dll.";
            return false;
        }

        static bool Check()
        {
            try
            {
                uint version = uui_version();
                if (version >> 16 == Version) return true;
                problem = Dll + " has version " + (version >> 16) + "." + (version & 0xFFFF) + ", and this library needs " + Version + ".";
            }
            catch (DllNotFoundException e) { problem = e.Message; }
            catch (EntryPointNotFoundException e) { problem = e.Message; }
            return false;
        }

        static IEnumerable<string> Folders()
        {
            Assembly assembly = typeof(Native).Assembly;
            var all = new List<string>();
#if NETFRAMEWORK
            // a designer copies the assembly to another place; this is where it came from
            Uri from;
            if (Uri.TryCreate(assembly.CodeBase, UriKind.Absolute, out from) && from.IsFile) all.Add(Path.GetDirectoryName(from.LocalPath));
#endif
            if (!string.IsNullOrEmpty(assembly.Location)) all.Add(Path.GetDirectoryName(assembly.Location));
            all.Add(AppDomain.CurrentDomain.BaseDirectory);
            return all;
        }

        /// <summary>A surface of a window, or of none, to measure.</summary>
        internal static uint Create(IntPtr window, bool quiet)
        {
            var o = new Options { Window = window, Flags = quiet ? 1u : 0u };
            o.Size = (uint)Marshal.SizeOf(typeof(Options));
            uint surface;
            Check(uui_surface_create(ref o, out surface));
            return surface;
        }

        internal delegate int Reader(char[] text, int room);

        internal static string Read(Reader read)
        {
            // the text may change between the two calls only in another thread
            var text = new char[64];
            int length = Check(read(text, text.Length));
            if (length >= text.Length)
            {
                text = new char[length + 1];
                length = Check(read(text, text.Length));
            }
            return new string(text, 0, length);
        }

        internal static string Themes() { return Read(uui_themes); }
        internal static string GetText(uint surface, uint component, uint property) { return Read((text, room) => uui_get_text(surface, component, property, text, room)); }
        internal static void SetText(uint surface, uint component, uint property, string text) { Check(uui_set_text(surface, component, property, text ?? "", (text ?? "").Length)); }

        /// <summary>An answer below 0 is a failure of the library, or a wrong call from here.</summary>
        internal static int Check(int answer)
        {
            if (answer >= 0) return answer;
            string[] what = { "argument", "surface", "component", "property", "busy", "broken" };
            string name = -answer <= what.Length ? what[-answer - 1] : answer.ToString();
            throw new InvalidOperationException("uui.dll: " + name + (answer == -6 ? ". " + Read(uui_last_error) : ""));
        }
    }

    /// <summary>Kinds of components (UUI_KIND_).</summary>
    internal enum Kind : uint
    {
        Button = 1, IconButton, Fab, CheckBox, RadioGroup, Switch, Slider, Progress, Label, Badge, Divider, Avatar, TextField, SearchField, TextArea, NumberField, Select, ComboBox, Chip,
        ChipField, Segmented, List, Table, Tree, Tabs, Breadcrumb, DateField, Calendar, MenuButton, MenuBar, ToolBar, StatusBar, SideBar, NavigationBar, TaskPane, Card, GroupBox, Expander,
        Column, Row, Slot, LoadingIndicator,
    }

    /// <summary>Properties of a component; those from 100 on are of the surface (UUI_SURFACE_).</summary>
    internal enum Prop : uint
    {
        Text = 1, Name, Label, Placeholder, Helper, Error, Items, Columns, Selection,
        Enabled = 32, Visible, Checked, Value, Min, Max, Step, Page, Selected, Variant, Icon, Default, Open, Busy, ReadOnly, Password, Required, MaxLength, Rows, Width, Height, Grow, Multiple,
        Horizontal, Separators, Borderless, Resizable, Toggle, Removable, Restricted, Today, TextRole, ColorRole, Wrap, Align, Heading, Sort, Focused, Gap, Pad, Clickable, FirstWeekday, Toggled,
        Theme = 100, Dark, Accent, Scale, Background, Active, Inset, Motion, PopupOpen,
    }

    /// <summary>Events (UUI_EVENT_).</summary>
    internal enum Happened : uint { Click = 1, Toggle, Value, Select, Edit, Open, Command, Dismiss }

    /// <summary>Flags of an item (UUI_ITEM_).</summary>
    [Flags]
    internal enum ItemFlags { None = 0, Disabled = 1, Separator = 2, Checkable = 4, Checked = 8, Expanded = 16, Strong = 32, NotSortable = 64, AlignEnd = 128, AlignCentre = 256, ShowText = 512, Folds = 1024 }
}
