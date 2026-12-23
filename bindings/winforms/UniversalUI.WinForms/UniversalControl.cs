// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections.Generic;
using System.Collections;
using System.ComponentModel;
using System.Drawing;
using System.Text;
using System.Windows.Forms;

namespace UniversalUI.WinForms
{
    /// <summary>
    /// A component of universal-ui as a control. The window and the focus are of WinForms; the pixels, the keys inside the
    /// component and the accessibility are of uui.dll, which receives the messages of the window.
    /// </summary>
    /// <remarks>RightToLeft is kept and has no effect: the components are laid out from left to right.</remarks>
    [ToolboxItemFilter("System.Windows.Forms")]
    public abstract class UniversalControl : Control
    {
        const int WM_DESTROY = 0x02, WM_SIZE = 0x05, WM_SETFOCUS = 0x07, WM_KILLFOCUS = 0x08, WM_PAINT = 0x0F, WM_SETCURSOR = 0x20, WM_KEYFIRST = 0x100, WM_KEYLAST = 0x109, WM_MOUSEMOVE = 0x200,
            WM_LBUTTONDOWN = 0x201, WM_LBUTTONUP = 0x202, WM_LBUTTONDBLCLK = 0x203, WM_RBUTTONDOWN = 0x204, WM_RBUTTONDBLCLK = 0x206, WM_CAPTURECHANGED = 0x215, WM_DPICHANGED_AFTERPARENT = 0x2E3;

        // those with a window, to change their theme; a control leaves the list with its window
        static readonly List<UniversalControl> Living = new List<UniversalControl>();

        /// <summary>For tests: the surfaces do not look at the keyboard of the user.</summary>
        internal static bool Quiet;

        readonly Kind kind;
        readonly Dictionary<Prop, object> given = new Dictionary<Prop, object>();
        readonly Dictionary<string, string> tokens = new Dictionary<string, string>();
        uint surface, component;
        Message current;
        Form form;
        string theme = "";
        bool? dark;
        Color accent = Color.Empty;
        bool autoHeight, stale, mayGo;
        // what was chosen before the items changed: the things, because their places change
        HashSet<object> kept;
        Size measuredFor, measured;

        internal UniversalControl(Kind kind)
        {
            this.kind = kind;
            autoHeight = NaturalHeight;
            SetStyle(ControlStyles.Selectable, TakesFocus);
            SetStyle(ControlStyles.StandardClick | ControlStyles.StandardDoubleClick, !ClicksByItself);
            SetStyle(ControlStyles.ResizeRedraw, false);
            SetStyle(ControlStyles.SupportsTransparentBackColor, true);
            SetAutoSizeMode(AutoSizeMode.GrowAndShrink);
            // the ring of the focus is painted around the component
            Padding = DefaultPadding;
            Size = DefaultSize;
        }

        // ----- what each control says of itself -----

        /// <summary>It can have the keyboard.</summary>
        protected virtual bool TakesFocus { get { return true; } }
        /// <summary>The theme says how high it is.</summary>
        protected virtual bool NaturalHeight { get { return true; } }
        /// <summary>A press of the mouse brings the keyboard to it.</summary>
        internal virtual bool FocusOnPress { get { return TakesFocus; } }
        /// <summary>Its Click comes from the component, also by the keyboard, and not from the mouse.</summary>
        protected virtual bool ClicksByItself { get { return false; } }
        /// <summary>What the user changes, to be kept when the window is made again.</summary>
        internal virtual Prop[] State { get { return new Prop[0]; } }
        /// <summary>It uses this key itself, before the form does (arrows, Home, Page Up...).</summary>
        protected virtual bool UsesKey(Keys key)
        {
            switch (key)
            {
                case Keys.Left: case Keys.Right: case Keys.Up: case Keys.Down: case Keys.Home: case Keys.End: case Keys.PageUp: case Keys.PageDown: return true;
            }
            return false;
        }
        /// <summary>Typed characters are for it, and not for the mnemonics of the form.</summary>
        protected virtual bool UsesCharacters { get { return true; } }
        /// <summary>Something happened in the component.</summary>
        internal virtual void On(Happened what, int value) { }

        protected override Padding DefaultPadding { get { return new Padding(3); } }
        protected override Size DefaultSize { get { return new Size(120, 32); } }

        // ----- properties -----

        internal uint Surface { get { return surface; } }
        internal uint Component { get { return component; } }
        internal UniversalTheme Source { get { return UniversalTheme.For(this); } }
        internal int Dpi { get { return DeviceDpi; } }

        [DefaultValue(""), Category("Appearance"), TypeConverter(typeof(ThemeNames)), Description("Theme of this control; empty is that of the form.")]
        public string Theme
        {
            get { return theme; }
            set
            {
                value = value ?? "";
                if (theme == value) return;
                if (value != "" && Native.Available && Array.IndexOf(UniversalTheme.Names, value) < 0) throw new ArgumentException("There is no theme \"" + value + "\"; see UniversalTheme.Names.");
                theme = value;
                OnThemeChanged(EventArgs.Empty);
            }
        }

        [DefaultValue(null), Category("Appearance"), Description("The dark version for this control; empty is as in the form.")]
        public bool? Dark { get { return dark; } set { if (dark != value) { dark = value; OnThemeChanged(EventArgs.Empty); } } }

        [DefaultValue(typeof(Color), ""), Category("Appearance"), Description("Accent colour of this control; empty is that of the form.")]
        public Color Accent { get { return accent; } set { if (accent != value) { accent = value; OnThemeChanged(EventArgs.Empty); } } }

        [Category("Layout"), Description("The height follows the theme, as in a text box."), RefreshProperties(RefreshProperties.Repaint)]
        public bool AutoHeight
        {
            get { return autoHeight; }
            set { if (autoHeight != value) { autoHeight = value; FitContent(); } }
        }
        bool ShouldSerializeAutoHeight() { return autoHeight != NaturalHeight; }
        void ResetAutoHeight() { AutoHeight = NaturalHeight; }

        [Browsable(true), EditorBrowsable(EditorBrowsableState.Always), DesignerSerializationVisibility(DesignerSerializationVisibility.Visible), DefaultValue(false)]
        public override bool AutoSize
        {
            get { return base.AutoSize; }
            set { base.AutoSize = value; FitContent(); }
        }

        /// <summary>The theme it is drawn with changed.</summary>
        public event EventHandler ThemeChanged;

        protected virtual void OnThemeChanged(EventArgs e)
        {
            measured = Size.Empty;
            if (surface != 0) Dress(surface);
            FitContent();
            if (ThemeChanged != null) ThemeChanged(this, e);
        }

        /// <summary>Something that says how large it is changed.</summary>
        internal void FitContent()
        {
            measured = Size.Empty;
            if (IsDisposed || Disposing) return;
            if (AutoSize && Parent != null) Parent.PerformLayout(this, "AutoSize");
            else if (AutoSize) Size = PreferredSize;
            else if (autoHeight)
            {
                int before = Height;
                // the property does nothing with the same number; this one puts the natural height
                SetBoundsCore(Left, Top, Width, Height, BoundsSpecified.Height);
                if (Height != before && Parent != null) Parent.PerformLayout(this, "Bounds");
            }
        }

        public override Size GetPreferredSize(Size proposed)
        {
            if (!Native.Available) return DefaultSize;
            var max = new Size(proposed.Width >= short.MaxValue ? 0 : Math.Max(0, proposed.Width), 0);
            if (measured.IsEmpty || measuredFor != max)
            {
                measuredFor = max;
                measured = Measure(max);
            }
            return new Size(Math.Max(measured.Width, MinimumSize.Width), Math.Max(measured.Height, MinimumSize.Height));
        }

        internal virtual Size Measure(Size max)
        {
            if (surface == 0) return Measuring.Size(this, max);
            Flush();
            Native.Pair size;
            Native.Check(Native.uui_measure(surface, 0, max.Width, max.Height, out size));
            return new Size(size.X, size.Y);
        }

        protected override void SetBoundsCore(int x, int y, int width, int height, BoundsSpecified specified)
        {
            bool fills = Dock == DockStyle.Fill || Dock == DockStyle.Left || Dock == DockStyle.Right;
            if (autoHeight && !fills && !AutoSize && Native.Available)
            {
                height = GetPreferredSize(new Size(width, 0)).Height;
                // the panels that make a grid read the size that was asked for
                if (specified != BoundsSpecified.None) specified |= BoundsSpecified.Height;
            }
            base.SetBoundsCore(x, y, width, height, specified);
        }

        // ----- the component -----

        internal string GetText(Prop prop)
        {
            if (surface != 0) { Flush(); return Native.GetText(surface, component, (uint)prop); }
            object v;
            return given.TryGetValue(prop, out v) ? (string)v : "";
        }

        internal int GetInt(Prop prop, int otherwise)
        {
            object v;
            if (surface != 0 && (given.ContainsKey(prop) || Array.IndexOf(State, prop) >= 0))
            {
                Flush();
                int now;
                Native.Check(Native.uui_get_int(surface, component, (uint)prop, out now));
                return now;
            }
            return given.TryGetValue(prop, out v) ? (int)v : otherwise;
        }

        internal bool GetBool(Prop prop) { return GetInt(prop, 0) != 0; }

        internal void Set(Prop prop, string value)
        {
            Flush();
            given[prop] = value ?? "";
            if (surface != 0) { Native.SetText(surface, component, (uint)prop, value); }
            if (prop != Prop.Selection) FitContentLater(prop);
        }

        internal void Set(Prop prop, int value)
        {
            Flush();
            given[prop] = value;
            if (surface != 0) { Native.Check(Native.uui_set_int(surface, component, (uint)prop, value)); }
            FitContentLater(prop);
        }

        internal void Set(Prop prop, bool value) { Set(prop, value ? 1 : 0); }
        internal void Forget(Prop prop) { given.Remove(prop); }

        // a value never changes the size, and in some controls neither does the text
        void FitContentLater(Prop prop)
        {
            if (prop == Prop.Value || prop == Prop.Checked || prop == Prop.Selected || prop == Prop.Open && !NaturalHeight || prop == Prop.Text && State.Length > 0 && Array.IndexOf(State, Prop.Text) >= 0) return;
            FitContent();
        }

        /// <summary>The items changed. They are given to the component when it is needed again, once for many changes.</summary>
        internal void ItemsChanged()
        {
            measured = Size.Empty;
            bool went = false;
            if (kept != null && mayGo)
            {
                int before = kept.Count;
                var there = new HashSet<object>();
                foreach (object o in Choices) if (kept.Contains(o)) there.Add(o);
                kept = there;
                went = there.Count < before;
            }
            mayGo = false;
            if (surface == 0) { PutKept(); if (AutoSize || autoHeight) FitContent(); }
            else
            {
                stale = true;
                if (IsHandleCreated) Invalidate();
            }
            if (went) ChosenWent();
        }

        /// <summary>What there is to choose, in the order of the places of <see cref="Chosen"/>.</summary>
        internal virtual IList Choices { get { return null; } }
        /// <summary>The places of what is chosen, without an event; null in a control where nothing is.</summary>
        internal virtual int[] Chosen { get { return null; } set { } }
        /// <summary>Something chosen is not among the items any more.</summary>
        internal virtual void ChosenWent() { }

        /// <summary>The items are about to change, and some of them may go.</summary>
        internal void ItemsChanging(bool goes)
        {
            mayGo |= goes;
            // already kept, or nothing was chosen when the first of the changes came
            if (kept != null || stale) return;
            int[] at = Chosen;
            if (at == null || at.Length == 0) return;
            IList all = Choices;
            kept = new HashSet<object>();
            foreach (int i in at) if (i >= 0 && i < all.Count) kept.Add(all[i]);
        }

        /// <summary>Another one is in the place of an item, and is chosen if that one was.</summary>
        internal void ItemReplaced(object old, object now) { if (kept != null && kept.Remove(old)) kept.Add(now); }

        void PutKept()
        {
            if (kept == null) return;
            HashSet<object> all = kept;
            kept = null;
            IList now = Choices;
            var at = new List<int>();
            for (int i = 0; i < now.Count && all.Count > 0; i++) if (all.Remove(now[i])) at.Add(i);
            Chosen = at.ToArray();
        }

        /// <summary>Writes the items in the properties; for the controls that have them.</summary>
        internal virtual void WriteItems(Action<Prop, string> set) { }

        void Flush()
        {
            if (!stale || surface == 0) return;
            stale = false;
            uint s = surface, c = component;
            WriteItems((prop, text) => Native.SetText(s, c, (uint)prop, text));
            PutKept();
            if (AutoSize || autoHeight) FitContent();
        }

        // WinForms has it in pixels of the display, and one for each side
        int Inset { get { return (Padding.Top * 96 + 48) / Math.Max(96, Dpi); } }

        /// <summary>Makes the component in a surface, with all that was given to this control.</summary>
        internal virtual uint Build(uint s)
        {
            Native.uui_set_int(s, 0, (uint)Prop.Inset, Inset);
            uint c = (uint)Native.Check(Native.uui_component_create(s, 0, (uint)kind));
            var all = new Dictionary<Prop, object>(given);
            WriteItems((prop, text) => all[prop] = text);
            all[Prop.Name] = SpokenName();
            all[Prop.Enabled] = Enabled ? 1 : 0;
            var order = new List<Prop>(all.Keys);
            // what is chosen needs the items, and a value its limits
            order.Sort((a, b) => Rank(a) != Rank(b) ? Rank(a).CompareTo(Rank(b)) : a.CompareTo(b));
            foreach (Prop prop in order)
            {
                var text = all[prop] as string;
                if (text != null) Native.SetText(s, c, (uint)prop, text);
                else Native.Check(Native.uui_set_int(s, c, (uint)prop, (int)all[prop]));
            }
            return c;
        }

        static int Rank(Prop p)
        {
            switch (p)
            {
                case Prop.Value: case Prop.Selected: case Prop.Checked: case Prop.Text: return 1;
                case Prop.Selection: return 2;
            }
            return 0;
        }

        internal void Dress(uint s)
        {
            UniversalTheme t = Source;
            foreach (string name in new List<string>(tokens.Keys))
            {
                if (s != surface || t.Tokens.ContainsKey(name)) continue;
                Native.uui_set_token(s, name, null);
                tokens.Remove(name);
            }
            string wanted = theme == "" ? t.Theme : theme;
            Measuring.Dress(s, wanted, dark ?? t.Dark, accent.IsEmpty ? t.Accent : accent, t.Tokens);
            if (s == surface) foreach (KeyValuePair<string, string> k in t.Tokens) tokens[k.Key] = k.Value;
        }

        /// <summary>The colour behind the component.</summary>
        internal virtual Color Behind { get { return BackColor; } }

        internal void GiveBackground()
        {
            if (surface == 0) return;
            Color c = Behind;
            for (Control at = Parent; c.A < 255 && at != null; at = at.Parent) c = at.BackColor;
            Native.uui_set_int(surface, 0, (uint)Prop.Background, Measuring.ToNumber(c.A < 255 ? SystemColors.Control : c));
        }

        /// <summary>The name for assistive technology: the one given, or the label before the control.</summary>
        string SpokenName()
        {
            if (!string.IsNullOrEmpty(AccessibleName)) return AccessibleName;
            if (!TakesFocus || Parent == null || GetTextOfLabel() != "") return "";
            Control before = Parent.GetNextControl(this, false);
            return before is Label || before is UniversalLabel ? WithoutMnemonic(before.Text) : "";
        }

        /// <summary>The visible name it has by itself.</summary>
        internal virtual string GetTextOfLabel() { object v; return given.TryGetValue(Prop.Label, out v) ? (string)v : ""; }

        internal static string WithoutMnemonic(string text)
        {
            if (text == null || text.IndexOf('&') < 0) return text ?? "";
            var plain = new StringBuilder();
            for (int i = 0; i < text.Length; i++)
            {
                if (text[i] == '&' && i + 1 < text.Length) i++;
                else if (text[i] == '&') break;
                plain.Append(text[i]);
            }
            return plain.ToString();
        }

        // ----- the window -----

        protected override CreateParams CreateParams
        {
            get
            {
                CreateParams p = base.CreateParams;
                // WS_CLIPCHILDREN: what is inside is not painted over
                p.Style |= 0x02000000;
                return p;
            }
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            if (Native.Available)
            {
                surface = Native.Create(Handle, Quiet);
                Dress(surface);
                component = Build(surface);
                stale = false;
                measured = Size.Empty;
                GiveBackground();
                lock (Living) Living.Add(this);
                Watch(FindForm());
            }
            base.OnHandleCreated(e);
            if (surface != 0) FitContent();
        }

        protected override void OnHandleDestroyed(EventArgs e)
        {
            Detach();
            base.OnHandleDestroyed(e);
        }

        void Detach()
        {
            if (surface == 0) return;
            uint s = surface;
            // RecreateHandle and a form shown again find what the user left
            foreach (Prop prop in State)
            {
                if (prop < Prop.Enabled) given[prop] = Native.GetText(s, component, (uint)prop);
                else
                {
                    int v;
                    if (Native.uui_get_int(s, component, (uint)prop, out v) == 0) given[prop] = v;
                }
            }
            surface = component = 0;
            stale = false;
            PutKept();
            tokens.Clear();
            Native.uui_surface_destroy(s);
            lock (Living) Living.Remove(this);
            Watch(null);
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
            UniversalControl[] all;
            lock (Living) all = Living.ToArray();
            foreach (UniversalControl c in all)
            {
                if (container != null && c != container && !container.Contains(c)) continue;
                // a form of another thread
                if (c.InvokeRequired) c.BeginInvoke(new MethodInvoker(() => c.OnThemeChanged(EventArgs.Empty)));
                else c.OnThemeChanged(EventArgs.Empty);
            }
        }

        bool Give(ref Message m)
        {
            if (surface == 0) return false;
            Flush();
            IntPtr answer;
            int done = Native.Check(Native.uui_surface_message(surface, m.HWnd, (uint)m.Msg, m.WParam, m.LParam, out answer));
            if (done > 0) m.Result = answer;
            return done > 0;
        }

        /// <summary>Raises the events of what happened. They were kept until here, so a handler may do anything: show a dialog,
        /// close the form, throw.</summary>
        void Raise()
        {
            Native.Event e;
            while (surface != 0 && Native.uui_poll(surface, out e) > 0)
            {
                if (e.Component == component || e.Component == 0) On((Happened)e.Kind, e.Value);
            }
        }

        protected override void WndProc(ref Message m)
        {
            if (surface == 0 || m.Msg == WM_DESTROY) { base.WndProc(ref m); return; }
            switch (m.Msg)
            {
                // WinForms first: OnKeyDown and OnKeyPress give them, when no handler took them
                case int key when key >= WM_KEYFIRST && key <= WM_KEYLAST:
                    Message outer = current;
                    current = m;
                    try { base.WndProc(ref m); } finally { current = outer; }
                    break;
                // a press brings the focus before it acts, and does nothing when a field did not let it go
                case WM_LBUTTONDOWN: case WM_LBUTTONDBLCLK:
                    if (FocusOnPress && !Focused && !Focus()) break;
                    base.WndProc(ref m);
                    Give(ref m);
                    break;
                case WM_SETFOCUS: case WM_KILLFOCUS: case WM_RBUTTONDOWN: case WM_RBUTTONDBLCLK: case WM_SIZE:
                    base.WndProc(ref m);
                    Give(ref m);
                    break;
                // and is over before WinForms gives the mouse back
                case WM_LBUTTONUP: case WM_MOUSEMOVE: case WM_CAPTURECHANGED: case WM_DPICHANGED_AFTERPARENT: case 0x2A3:
                    Give(ref m);
                    if (!IsDisposed && IsHandleCreated) base.WndProc(ref m);
                    if (m.Msg == WM_DPICHANGED_AFTERPARENT) FitContent();
                    break;
                case WM_SETCURSOR when Cursor != DefaultCursor:
                    base.WndProc(ref m);
                    break;
                default:
                    if (!Give(ref m)) base.WndProc(ref m);
                    break;
            }
            Raise();
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            // only without the library: a designer that did not find it, for example
            if (surface == 0)
            {
                e.Graphics.Clear(BackColor);
                ControlPaint.DrawBorder(e.Graphics, ClientRectangle, SystemColors.ControlDark, ButtonBorderStyle.Dashed);
                TextRenderer.DrawText(e.Graphics, Text == "" ? GetType().Name : Text, Font, ClientRectangle, ForeColor, TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis);
            }
            base.OnPaint(e);
        }

        // ----- keyboard -----

        internal bool IsPopupOpen
        {
            get
            {
                int open;
                return surface != 0 && Native.uui_get_int(surface, 0, (uint)Prop.PopupOpen, out open) == 0 && open != 0;
            }
        }

        protected override void OnKeyDown(KeyEventArgs e)
        {
            base.OnKeyDown(e);
            if (e.Handled || surface == 0) return;
            Message m = current;
            if (Give(ref m)) e.Handled = true;
        }

        protected override void OnKeyPress(KeyPressEventArgs e)
        {
            base.OnKeyPress(e);
            if (e.Handled || surface == 0) return;
            // the handler may have changed the character
            Message m = current;
            m.WParam = (IntPtr)e.KeyChar;
            if (Give(ref m)) e.Handled = true;
        }

        protected override bool IsInputKey(Keys keyData)
        {
            Keys key = keyData & Keys.KeyCode;
            if (key == Keys.Tab || key == Keys.Menu) return false;
            // what is open has the keyboard, Enter and Escape included
            if (IsPopupOpen) return true;
            if ((keyData & Keys.Alt) != 0) return key == Keys.Down || key == Keys.Up;
            return UsesKey(key) || base.IsInputKey(keyData);
        }

        protected override bool IsInputChar(char charCode) { return UsesCharacters && charCode >= ' ' || base.IsInputChar(charCode); }

        protected override bool ProcessDialogKey(Keys keyData)
        {
            // Tab goes first to the next stop inside
            if ((keyData & Keys.KeyCode) == Keys.Tab && (keyData & (Keys.Control | Keys.Alt)) == 0 && surface != 0)
            {
                bool stays = Native.uui_tab(surface, (keyData & Keys.Shift) != 0 ? 1 : 0) > 0;
                Raise();
                if (stays) return true;
            }
            return base.ProcessDialogKey(keyData);
        }

        /// <summary>Enter, for the component to take what was typed: the form gives the key to its default button.</summary>
        internal void TakeTyped()
        {
            if (surface == 0) return;
            Message m = Message.Create(Handle, WM_KEYFIRST, (IntPtr)(int)Keys.Enter, (IntPtr)1);
            Give(ref m);
            Raise();
        }

        protected override void Select(bool directed, bool forward)
        {
            base.Select(directed, forward);
            // by Tab, backwards it starts at the last stop
            if (directed && surface != 0 && TakesFocus && (Quiet || Focused && (ShowFocusCues || !forward))) Native.uui_enter(surface, forward ? 0 : 1);
        }

        /// <summary>What Alt and the letter after the "&amp;" do.</summary>
        protected virtual void OnMnemonic() { Select(); }

        /// <summary>The text where the "&amp;" is.</summary>
        protected virtual string MnemonicText { get { return ""; } }

        protected override bool ProcessMnemonic(char charCode)
        {
            if (!Enabled || !Visible || !IsMnemonic(charCode, MnemonicText)) return false;
            OnMnemonic();
            return true;
        }

        // ----- what changes around it -----

        protected override void OnEnabledChanged(EventArgs e)
        {
            if (surface != 0) Native.uui_set_int(surface, component, (uint)Prop.Enabled, Enabled ? 1 : 0);
            base.OnEnabledChanged(e);
        }
        protected override void OnBackColorChanged(EventArgs e) { GiveBackground(); base.OnBackColorChanged(e); }
        protected override void OnParentChanged(EventArgs e)
        {
            base.OnParentChanged(e);
            if (surface == 0 || Parent == null) { FitContent(); return; }
            Watch(FindForm());
            GiveBackground();
            // the theme may be another there
            OnThemeChanged(EventArgs.Empty);
        }
        protected override void OnPaddingChanged(EventArgs e)
        {
            base.OnPaddingChanged(e);
            if (surface != 0) Native.uui_set_int(surface, 0, (uint)Prop.Inset, Inset);
            FitContent();
        }

        // these say nothing here: the theme gives them
        [Browsable(false), EditorBrowsable(EditorBrowsableState.Never)]
        public override Image BackgroundImage { get { return base.BackgroundImage; } set { base.BackgroundImage = value; } }
        [Browsable(false), EditorBrowsable(EditorBrowsableState.Never)]
        public override ImageLayout BackgroundImageLayout { get { return base.BackgroundImageLayout; } set { base.BackgroundImageLayout = value; } }

        /// <summary>The handles of what it has open over the window.</summary>
        internal IntPtr[] Popups()
        {
            if (surface == 0) return new IntPtr[0];
            var all = new IntPtr[8];
            int n = Native.Check(Native.uui_popups(surface, all, all.Length));
            Array.Resize(ref all, Math.Min(n, all.Length));
            return all;
        }

        /// <summary>Where a component is in the window.</summary>
        internal Native.Box PlaceOf(uint c)
        {
            Native.Box r;
            Flush();
            Native.Check(Native.uui_rect(surface, c, out r));
            return r;
        }
    }
}
