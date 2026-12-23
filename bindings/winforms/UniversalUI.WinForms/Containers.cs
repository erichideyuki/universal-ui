// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Drawing;
using System.Windows.Forms;

namespace UniversalUI.WinForms
{
    /// <summary>
    /// A surface of ours with ordinary controls inside: the frame, the title and the background are drawn by the theme, and
    /// the controls of WinForms go in <see cref="DisplayRectangle"/>, docked, anchored or placed by hand.
    /// </summary>
    // the whole name: the assembly is in the GAC, where a short one is not found
    [Designer("System.Windows.Forms.Design.ParentControlDesigner, System.Design, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b03f5f7f11d50a3a", typeof(System.ComponentModel.Design.IDesigner))]
    public abstract class UniversalContainer : UniversalControl
    {
        uint slot;
        Rectangle inside;
        Color fill = Color.Empty, ink = Color.Empty;

        internal UniversalContainer(Kind kind) : base(kind)
        {
            SetStyle(ControlStyles.ContainerControl, true);
            TabStop = false;
        }
        protected override bool TakesFocus { get { return false; } }
        protected override bool NaturalHeight { get { return false; } }
        protected override bool UsesCharacters { get { return false; } }
        protected override bool UsesKey(Keys key) { return false; }
        protected override Size DefaultSize { get { return new Size(220, 140); } }
        [DefaultValue(false)] public new bool TabStop { get { return base.TabStop; } set { base.TabStop = value; } }

        internal override uint Build(uint s)
        {
            uint c = base.Build(s);
            uint made = (uint)Native.Check(Native.uui_component_create(s, c, (uint)Kind.Slot));
            Native.uui_set_int(s, made, (uint)Prop.Grow, 1);
            Size content = ContentSize;
            Native.uui_set_int(s, made, (uint)Prop.Width, content.Width * 96 / Math.Max(96, Dpi));
            Native.uui_set_int(s, made, (uint)Prop.Height, content.Height * 96 / Math.Max(96, Dpi));
            // of the window, and not of the surface that measures
            if (s == Surface) slot = made;
            return c;
        }

        /// <summary>Room the controls inside need.</summary>
        Size ContentSize
        {
            get
            {
                Rectangle at = DisplayRectangle;
                int w = 0, h = 0;
                foreach (Control c in Controls)
                {
                    if (!c.Visible && c.IsHandleCreated) continue;
                    Size size = c.Dock == DockStyle.None ? new Size(c.Right - at.X + c.Margin.Right, c.Bottom - at.Y + c.Margin.Bottom) : c.Dock == DockStyle.Fill || c.AutoSize ? c.PreferredSize : c.Size;
                    w = Math.Max(w, size.Width);
                    h = c.Dock == DockStyle.Top || c.Dock == DockStyle.Bottom ? h + size.Height : Math.Max(h, size.Height);
                }
                return new Size(w, h);
            }
        }

        internal override Size Measure(Size max)
        {
            if (Surface != 0 && slot != 0)
            {
                Size content = ContentSize;
                Native.uui_set_int(Surface, slot, (uint)Prop.Width, content.Width * 96 / Math.Max(96, Dpi));
                Native.uui_set_int(Surface, slot, (uint)Prop.Height, content.Height * 96 / Math.Max(96, Dpi));
            }
            return base.Measure(max);
        }

        /// <summary>Where the controls inside go.</summary>
        public override Rectangle DisplayRectangle
        {
            get
            {
                if (Surface == 0 || slot == 0) return inside.IsEmpty ? Inner(ClientRectangle) : inside;
                Native.Box r = PlaceOf(slot);
                // closed, it has no place
                if (r.Right > r.Left && r.Bottom > r.Top) inside = Rectangle.FromLTRB(r.Left, r.Top, r.Right, r.Bottom);
                return inside.IsEmpty ? Inner(ClientRectangle) : inside;
            }
        }
        static Rectangle Inner(Rectangle r) { r.Inflate(-12, -12); return r; }

        // what is inside asks for these: it is over the fill of the theme
        [Browsable(false)]
        public override Color BackColor { get { return fill.IsEmpty ? base.BackColor : fill; } set { base.BackColor = value; } }
        [Browsable(false)]
        public override Color ForeColor { get { return ink.IsEmpty ? base.ForeColor : ink; } set { base.ForeColor = value; } }
        internal override Color Behind { get { return Parent == null ? base.BackColor : Parent.BackColor; } }

        /// <summary>Takes the colours of the theme where the content is.</summary>
        void ReadColors()
        {
            if (Surface == 0 || slot == 0 || !IsHandleCreated) return;
            GiveBackground();
            Rectangle at = DisplayRectangle;
            int color = Native.uui_pixel(Surface, at.X + at.Width / 2, at.Y + at.Height / 2);
            if (color < 0) return;
            Color back = Measuring.ToColor(color), text = Measuring.ToColor(Native.Check(Native.uui_color(Surface, (uint)UniversalColor.Text)));
            bool changed = back != fill || text != ink;
            fill = back;
            ink = text;
            if (!changed) return;
            base.OnBackColorChanged(EventArgs.Empty);
            OnForeColorChanged(EventArgs.Empty);
        }

        protected override void OnHandleCreated(EventArgs e) { base.OnHandleCreated(e); Settle(); }
        protected override void OnHandleDestroyed(EventArgs e) { slot = 0; base.OnHandleDestroyed(e); }
        protected override void OnThemeChanged(EventArgs e) { base.OnThemeChanged(e); Settle(); }
        protected override void OnBackColorChanged(EventArgs e) { base.OnBackColorChanged(e); ReadColors(); }
        protected override void OnControlAdded(ControlEventArgs e) { base.OnControlAdded(e); FitContent(); }
        protected override void OnControlRemoved(ControlEventArgs e) { base.OnControlRemoved(e); FitContent(); }

        /// <summary>The frame changed: the content has another place, and maybe another colour.</summary>
        internal void Settle()
        {
            if (Surface == 0) return;
            ReadColors();
            PerformLayout();
        }

        internal override string GetTextOfLabel() { return Text; }
    }

    [ToolboxBitmap(typeof(Panel)), Description("Card: a surface that groups contents.")]
    public class UniversalCard : UniversalContainer
    {
        public UniversalCard() : base(Kind.Card) { }
        // the shadow of an elevated card
        protected override Padding DefaultPadding { get { return new Padding(4); } }
        [DefaultValue(UniversalCardStyle.Filled), Category("Appearance")]
        public UniversalCardStyle CardStyle { get { return (UniversalCardStyle)GetInt(Prop.Variant, 0); } set { Set(Prop.Variant, (int)value); Settle(); } }
    }

    /// <summary>Look of a card.</summary>
    public enum UniversalCardStyle { Filled, Elevated, Outlined }

    [ToolboxBitmap(typeof(GroupBox)), DefaultProperty("Text"), Description("Controls that belong together, with a title.")]
    public class UniversalGroupBox : UniversalContainer
    {
        public UniversalGroupBox() : base(Kind.GroupBox) { }
        protected override void OnTextChanged(EventArgs e) { Set(Prop.Text, WithoutMnemonic(Text)); base.OnTextChanged(e); Settle(); }
        protected override string MnemonicText { get { return Text; } }
        protected override void OnMnemonic() { SelectNextControl(null, true, true, true, false); }
    }

    [ToolboxBitmap(typeof(Panel)), DefaultProperty("Text"), DefaultEvent("ExpandedChanged"), Description("Title that shows or hides what is below it.")]
    public class UniversalExpander : UniversalContainer
    {
        // hidden here, and not by the program
        readonly List<Control> hidden = new List<Control>();
        int open;
        // made: the constructor of the base gives a size; told: the program said how high it opens; own: a size that says nothing of that
        bool made, told, own;
        public UniversalExpander() : base(Kind.Expander) { TabStop = true; SetStyle(ControlStyles.Selectable, true); Set(Prop.Open, true); made = true; }
        protected override bool TakesFocus { get { return true; } }
        [DefaultValue(true)] public new bool TabStop { get { return base.TabStop; } set { base.TabStop = value; } }
        internal override Prop[] State { get { return new[] { Prop.Open }; } }
        protected override void OnTextChanged(EventArgs e) { Set(Prop.Text, WithoutMnemonic(Text)); base.OnTextChanged(e); Settle(); }
        protected override string MnemonicText { get { return Text; } }
        protected override void OnMnemonic() { Select(); Expanded = !Expanded; }

        [DefaultValue(true), Category("Behavior"), Description("The content shows. Closed, the control is as high as its title.")]
        public bool Expanded { get { return GetBool(Prop.Open); } set { if (Expanded != value) { Set(Prop.Open, value); Follow(); } } }
        /// <summary>Height when open. A closed control also takes it from a new Size, unless it was given here.</summary>
        [Category("Layout"), Description("Height when open; the control keeps it while it is closed.")]
        public int ExpandedHeight { get { return Expanded ? Height : open; } set { if (Expanded) Height = value; else { open = Math.Max(0, value); told = true; } } }
        bool ShouldSerializeExpandedHeight() { return !Expanded; }
        public event EventHandler ExpandedChanged;
        protected virtual void OnExpandedChanged(EventArgs e) { if (ExpandedChanged != null) ExpandedChanged(this, e); }

        void Follow()
        {
            bool expanded = Expanded;
            if (!expanded) { open = Height; told = false; }
            ShowContent();
            if (!AutoSize) Height = expanded && open > 0 ? open : GetPreferredSize(new Size(Width, 0)).Height;
            FitContent();
            Settle();
            OnExpandedChanged(EventArgs.Empty);
        }

        // hidden, what is inside takes no Tab
        void ShowContent()
        {
            if (Expanded)
            {
                Control[] back = hidden.ToArray();
                hidden.Clear();
                foreach (Control c in back) c.Visible = true;
            }
            // a control only tells its own Visible while what is around it shows; until then there is no Tab either
            else if (Visible) foreach (Control c in Controls) if (c.Visible) { hidden.Add(c); c.Visible = false; }
        }
        protected override void OnVisibleChanged(EventArgs e) { base.OnVisibleChanged(e); if (!Expanded) ShowContent(); }
        protected override void OnControlAdded(ControlEventArgs e) { base.OnControlAdded(e); if (!Expanded) ShowContent(); }
        protected override void OnControlRemoved(ControlEventArgs e) { if (hidden.Remove(e.Control) && !e.Control.Disposing) e.Control.Visible = true; base.OnControlRemoved(e); }

        // closed, it is as high as its title, and a height given to it is for when it opens
        protected override void SetBoundsCore(int x, int y, int width, int height, BoundsSpecified specified)
        {
            bool fills = Dock == DockStyle.Fill || Dock == DockStyle.Left || Dock == DockStyle.Right;
            if (made && !Expanded && !AutoSize && !fills && Native.Available)
            {
                int title = GetPreferredSize(new Size(width, 0)).Height;
                if (!own && !told && height > title && (specified & BoundsSpecified.Height) != 0) open = height;
                height = title;
            }
            base.SetBoundsCore(x, y, width, height, specified);
        }
        protected override void ScaleControl(SizeF factor, BoundsSpecified specified)
        {
            own = true;
            try { base.ScaleControl(factor, specified); } finally { own = false; }
            if (!Expanded && (specified & BoundsSpecified.Height) != 0) open = (int)Math.Round(open * factor.Height);
        }
        // the title may have another height now
        void FitTitle()
        {
            if (Expanded || AutoSize) return;
            own = true;
            try { SetBoundsCore(Left, Top, Width, Height, BoundsSpecified.Height); } finally { own = false; }
        }
        protected override void OnThemeChanged(EventArgs e) { base.OnThemeChanged(e); FitTitle(); }
        protected override void OnHandleCreated(EventArgs e) { base.OnHandleCreated(e); FitTitle(); }
        internal override void On(Happened what, int value) { if (what == Happened.Open) Follow(); }
    }

    /// <summary>A page of <see cref="UniversalTabControl"/>.</summary>
    [ToolboxItem(false), DesignTimeVisible(false)]
    public class UniversalTabPage : Panel
    {
        public UniversalTabPage() { }
        public UniversalTabPage(string text) { Text = text; }
        UniversalIcon icon;
        [DefaultValue(UniversalIcon.None), Category("Appearance")] public UniversalIcon Icon { get { return icon; } set { icon = value; Tell(); } }
        [Browsable(true), EditorBrowsable(EditorBrowsableState.Always), Localizable(true)] public override string Text { get { return base.Text; } set { base.Text = value; Tell(); } }
        void Tell() { var tabs = Parent as UniversalTabControl; if (tabs != null) tabs.ItemsChanged(); }
        // the tabs place it
        [Browsable(false), DefaultValue(DockStyle.None)] public override DockStyle Dock { get { return base.Dock; } set { base.Dock = value; } }
    }

    [ToolboxBitmap(typeof(TabControl)), DefaultEvent("SelectedIndexChanged"), Description("Tabs; each page has ordinary controls.")]
    public class UniversalTabControl : UniversalContainer
    {
        public UniversalTabControl() : base(Kind.Tabs) { SetStyle(ControlStyles.Selectable, true); TabStop = true; }
        protected override bool TakesFocus { get { return true; } }
        protected override bool UsesKey(Keys key) { return key == Keys.Left || key == Keys.Right || key == Keys.Home || key == Keys.End; }
        protected override Size DefaultSize { get { return new Size(320, 220); } }
        [DefaultValue(true)] public new bool TabStop { get { return base.TabStop; } set { base.TabStop = value; } }
        internal override Prop[] State { get { return new[] { Prop.Selected }; } }

        /// <summary>The pages, in the order of the tabs. They are the controls inside of this type.</summary>
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public UniversalTabPage[] TabPages { get { var all = new System.Collections.Generic.List<UniversalTabPage>(); foreach (Control c in Controls) { var p = c as UniversalTabPage; if (p != null) all.Add(p); } return all.ToArray(); } }
        public UniversalTabPage AddPage(string text) { var p = new UniversalTabPage(text); Controls.Add(p); return p; }

        // the page chosen: its place changes when others come and go
        UniversalTabPage chosen;
        bool went;

        /// <summary>The page that shows; -1 only when there are none.</summary>
        [Category("Behavior")]
        public int SelectedIndex
        {
            get { int n = TabPages.Length; return n == 0 ? -1 : Math.Max(0, Math.Min(n - 1, GetInt(Prop.Selected, 0))); }
            set
            {
                UniversalTabPage[] all = TabPages;
                if (value == -1 && all.Length == 0) return;
                if (value < 0 || value >= all.Length) throw new ArgumentOutOfRangeException("value");
                if (SelectedIndex != value) { Set(Prop.Selected, value); chosen = all[value]; ShowPage(); OnSelectedIndexChanged(EventArgs.Empty); }
            }
        }
        bool ShouldSerializeSelectedIndex() { return SelectedIndex > 0; }
        void ResetSelectedIndex() { if (TabPages.Length > 0) SelectedIndex = 0; }
        [Browsable(false)] public UniversalTabPage SelectedTab { get { int i = SelectedIndex; return i < 0 ? null : TabPages[i]; } }
        public event EventHandler SelectedIndexChanged;
        protected virtual void OnSelectedIndexChanged(EventArgs e) { if (SelectedIndexChanged != null) SelectedIndexChanged(this, e); }

        internal override void WriteItems(Action<Prop, string> set)
        {
            var items = new UniversalItemCollection(new UniversalItem());
            foreach (UniversalTabPage p in TabPages) items.Add(new UniversalItem(WithoutMnemonic(p.Text), p.Icon) { Enabled = p.Enabled });
            set(Prop.Items, items.Write());
        }

        void ShowPage()
        {
            if (chosen != null)
            {
                // it may have another place, or be gone: then the first one, as in the TabControl of WinForms
                int i = Array.IndexOf(TabPages, chosen);
                went |= i < 0;
                if (SelectedIndex != i) Set(Prop.Selected, Math.Max(0, i));
            }
            UniversalTabPage now = chosen = SelectedTab;
            Rectangle at = DisplayRectangle;
            SuspendLayout();
            // the new one first, so that the focus finds it
            if (now != null) { now.Bounds = at; now.Visible = true; }
            foreach (UniversalTabPage p in TabPages) if (p != now) p.Visible = false;
            ResumeLayout(false);
        }
        protected override void OnLayout(LayoutEventArgs e) { base.OnLayout(e); ShowPage(); }
        protected override void OnControlAdded(ControlEventArgs e) { ItemsChanged(); base.OnControlAdded(e); ShowPage(); }
        protected override void OnControlRemoved(ControlEventArgs e)
        {
            ItemsChanged();
            base.OnControlRemoved(e);
            if (Disposing || IsDisposed) return;
            ShowPage();
            if (!went) return;
            went = false;
            OnSelectedIndexChanged(EventArgs.Empty);
        }
        internal override void On(Happened what, int value) { if (what == Happened.Select) { chosen = SelectedTab; ShowPage(); OnSelectedIndexChanged(EventArgs.Empty); } }

        protected override bool ProcessCmdKey(ref Message msg, Keys keyData)
        {
            // Ctrl+Tab and Ctrl+Page go round the pages from any control inside
            Keys key = keyData & Keys.KeyCode;
            int n = TabPages.Length;
            if (n > 1 && (keyData & Keys.Control) != 0 && (keyData & Keys.Alt) == 0 && (key == Keys.Tab || key == Keys.PageDown || key == Keys.PageUp))
            {
                bool back = key == Keys.PageUp || key == Keys.Tab && (keyData & Keys.Shift) != 0;
                SelectedIndex = (SelectedIndex + (back ? n - 1 : 1)) % n;
                return true;
            }
            return base.ProcessCmdKey(ref msg, keyData);
        }
    }
}
