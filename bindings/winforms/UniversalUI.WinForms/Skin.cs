// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Windows.Forms;

namespace UniversalUI.WinForms
{
    /// <summary>A control of Windows Forms drawn by uui.dll.</summary>
    internal interface ISkinned { Skin Skin { get; } }

    /// <summary>
    /// A component of uui.dll under a control of Windows Forms. The control descends from the original one (TextBox, Button...),
    /// which does all it does by messages to its window. Where the procedure of the control of Windows would be, under all of
    /// Windows Forms, is uui.dll, and it answers them in the same way: so the properties, the methods and the events are those of
    /// the original. The classes are in Generated.cs, made from bindings/components.json.
    /// </summary>
    internal sealed class Skin
    {
        internal const int WM_GETOBJECT = 0x3D, WM_PRINT = 0x317;
        const int WM_CREATE = 0x01, WM_DESTROY = 0x02, WM_PAINT = 0x0F, WM_NCDESTROY = 0x82, WM_LBUTTONUP = 0x202, WM_PRINTCLIENT = 0x318, WM_DPICHANGED_AFTERPARENT = 0x2E3;

        // those with a window, to change their theme
        static readonly List<Skin> Living = new List<Skin>();

        readonly Control owner;
        readonly Kind kind;
        readonly Dictionary<Prop, object> given = new Dictionary<Prop, object>();
        readonly Dictionary<string, string> tokens = new Dictionary<string, string>();
        uint surface, component;
        string theme = "";
        bool? dark;
        Color accent = Color.Empty;
        Form form;
        Size measured, measuredFor;
        // the themes in use when it was measured: one without a window is not told that they changed
        int measuredIn;
        static int themes;

        internal Skin(Control owner, Kind kind)
        {
            this.owner = owner;
            this.kind = kind;
            owner.ParentChanged += delegate { Moved(); };
            owner.Disposed += delegate { Detach(); };
        }

        internal uint Surface { get { return surface; } }
        internal uint Component { get { return component; } }
        internal event EventHandler ThemeChanged;
        /// <summary>Something that says how large it is changed.</summary>
        internal event EventHandler Resized;

        internal string Theme
        {
            get { return theme; }
            set
            {
                value = value ?? "";
                if (theme == value) return;
                if (value != "" && Native.Available && Array.IndexOf(UniversalTheme.Names, value) < 0) throw new ArgumentException("There is no theme \"" + value + "\"; see UniversalTheme.Names.");
                theme = value;
                Changed();
            }
        }
        internal bool? Dark { get { return dark; } set { if (dark != value) { dark = value; Changed(); } } }
        internal Color Accent { get { return accent; } set { if (accent != value) { accent = value; Changed(); } } }

        void Changed()
        {
            if (surface != 0) Dress(surface);
            Forget();
            if (ThemeChanged != null) ThemeChanged(owner, EventArgs.Empty);
        }

        internal void Forget()
        {
            measured = Size.Empty;
            if (!owner.IsDisposed && !owner.Disposing && Resized != null) Resized(owner, EventArgs.Empty);
        }

        internal string GetText(Prop prop) { object v; return given.TryGetValue(prop, out v) ? (string)v : ""; }
        internal int GetInt(Prop prop) { object v; return given.TryGetValue(prop, out v) ? (int)v : 0; }

        internal void Set(Prop prop, string value)
        {
            given[prop] = value ?? "";
            if (surface != 0) Native.SetText(surface, component, (uint)prop, value);
            Forget();
        }

        internal void Set(Prop prop, int value)
        {
            given[prop] = value;
            if (surface != 0) Native.Check(Native.uui_set_int(surface, component, (uint)prop, value));
            Forget();
        }

        /// <summary>The window is one of ours, and not that of the control of Windows; the theme draws the border, inside it.</summary>
        internal static void Prepare(CreateParams p)
        {
            p.ClassName = null;
            p.Style &= ~0x00800000;
            p.ExStyle &= ~0x00000200;
        }

        /// <summary>A message that nobody in Windows Forms took; true when it is answered.</summary>
        internal bool Answer(ref Message m)
        {
            // the place to paint in comes along with some
            if (m.Msg == WM_PAINT && m.WParam != IntPtr.Zero) m = Message.Create(m.HWnd, WM_PRINTCLIENT, m.WParam, (IntPtr)4);
            if (surface == 0) return false;
            IntPtr answer;
            Released = m.Msg == WM_LBUTTONUP ? m.LParam : (IntPtr?)null;
            int done;
            try { done = Native.Check(Native.uui_surface_message(surface, m.HWnd, (uint)m.Msg, m.WParam, m.LParam, out answer)); }
            finally { Released = null; }
            if (done > 0) m.Result = answer;
            if (m.Msg == WM_DPICHANGED_AFTERPARENT) Forget();
            return done > 0;
        }

        // where the mouse is being released
        IntPtr? Released;

        /// <summary>What Click brings: that of the original has the place of the mouse, when it was the mouse.</summary>
        internal EventArgs OfClick(EventArgs e)
        {
            if (Released == null || e is MouseEventArgs) return e;
            long at = Released.Value.ToInt64();
            return new MouseEventArgs(MouseButtons.Left, 1, (short)at, (short)(at >> 16), 0);
        }

        /// <summary>After the system saw it.</summary>
        internal void After(ref Message m)
        {
            if (m.Msg == WM_CREATE && m.Result != (IntPtr)(-1)) Attach(m.HWnd);
            else if (m.Msg == WM_DESTROY || m.Msg == WM_NCDESTROY) Detach();
        }

        void Attach(IntPtr window)
        {
            surface = Native.Create(window, UniversalControl.Quiet, true);
            Dress(surface);
            component = (uint)Native.Check(Native.uui_component_create(surface, 0, (uint)kind));
            Give(surface, component);
            GiveBackground();
            lock (Living) Living.Add(this);
            Watch(owner.FindForm());
            if (measuredIn != themes) Forget();
        }

        void Detach()
        {
            if (surface == 0) return;
            uint s = surface;
            surface = component = 0;
            tokens.Clear();
            Native.uui_surface_destroy(s);
            lock (Living) Living.Remove(this);
            Watch(null);
        }

        void Give(uint s, uint c)
        {
            foreach (KeyValuePair<Prop, object> v in given)
            {
                var text = v.Value as string;
                if (text != null) Native.SetText(s, c, (uint)v.Key, text);
                else Native.Check(Native.uui_set_int(s, c, (uint)v.Key, (int)v.Value));
            }
            Native.SetText(s, c, (uint)Prop.Name, SpokenName());
        }

        /// <summary>The name for assistive technology: the one given or, for a field, the label before it.</summary>
        string SpokenName()
        {
            if (!string.IsNullOrEmpty(owner.AccessibleName)) return owner.AccessibleName;
            if (kind != Kind.TextField || owner.Parent == null || GetText(Prop.Label) != "") return "";
            Control before = owner.Parent.GetNextControl(owner, false);
            return before is Label || before is UniversalLabel ? UniversalControl.WithoutMnemonic(before.Text) : "";
        }

        void Dress(uint s)
        {
            UniversalTheme t = UniversalTheme.For(owner);
            foreach (string name in new List<string>(tokens.Keys))
            {
                if (s != surface || t.Tokens.ContainsKey(name)) continue;
                Native.uui_set_token(s, name, null);
                tokens.Remove(name);
            }
            Measuring.Dress(s, theme == "" ? t.Theme : theme, dark ?? t.Dark, accent.IsEmpty ? t.Accent : accent, t.Tokens);
            if (s == surface) foreach (KeyValuePair<string, string> k in t.Tokens) tokens[k.Key] = k.Value;
        }

        internal void GiveBackground()
        {
            if (surface == 0) return;
            Color c = Color.Transparent;
            for (Control at = owner.Parent; c.A < 255 && at != null; at = at.Parent) c = at.BackColor;
            Native.uui_set_int(surface, 0, (uint)Prop.Background, Measuring.ToNumber(c.A < 255 ? SystemColors.Control : c));
        }

        void Moved()
        {
            if (surface != 0 && owner.Parent != null)
            {
                Watch(owner.FindForm());
                GiveBackground();
            }
            // the theme may be another there
            if (owner.Parent != null) Changed();
        }

        /// <summary>How large the theme wants it, no wider than <paramref name="width"/>; 0 is as wide as it wants.</summary>
        internal Size Natural(int width)
        {
            var max = new Size(width >= short.MaxValue ? 0 : Math.Max(0, width), 0);
            if (measured.IsEmpty || measuredFor != max || measuredIn != themes)
            {
                measuredIn = themes;
                measuredFor = max;
                measured = Measuring.With(UniversalTheme.For(owner).Tokens, owner.DeviceDpi, s =>
                {
                    Dress(s);
                    uint c = (uint)Native.Check(Native.uui_component_create(s, 0, (uint)kind));
                    // the text of a field does not say how large it is
                    if (kind != Kind.TextField) Native.SetText(s, c, (uint)Prop.Text, UniversalControl.WithoutMnemonic(owner.Text));
                    Give(s, c);
                    Native.Pair size;
                    Native.Check(Native.uui_measure(s, c, max.Width, max.Height, out size));
                    Native.uui_component_destroy(s, c);
                    return new Size(size.X, size.Y);
                });
            }
            return measured;
        }

        // some themes look different in a window that is not the active one
        void Watch(Form next)
        {
            if (form == next) return;
            if (form != null) { form.Activated -= FormActivated; form.Deactivate -= FormDeactivate; }
            form = next;
            if (form != null) { form.Activated += FormActivated; form.Deactivate += FormDeactivate; }
        }
        void FormActivated(object sender, EventArgs e) { if (surface != 0) Native.uui_set_int(surface, 0, (uint)Prop.Active, 1); }
        void FormDeactivate(object sender, EventArgs e) { if (surface != 0) Native.uui_set_int(surface, 0, (uint)Prop.Active, 0); }

        /// <summary>The theme of a container changed, or the default one for null.</summary>
        internal static void RefreshThemes(Control container)
        {
            System.Threading.Interlocked.Increment(ref themes);
            Skin[] all;
            lock (Living) all = Living.ToArray();
            foreach (Skin s in all)
            {
                if (container != null && s.owner != container && !container.Contains(s.owner)) continue;
                // a form of another thread
                if (s.owner.InvokeRequired) s.owner.BeginInvoke(new MethodInvoker(s.Refresh));
                else s.Refresh();
            }
        }
        void Refresh() { GiveBackground(); Changed(); }
    }
}
