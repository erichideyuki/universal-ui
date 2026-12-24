// SPDX-License-Identifier: MPL-2.0

using System;
using System.ComponentModel;
using System.Drawing;
using System.Windows.Forms;

namespace UniversalUI.WinForms
{
    /// <summary>What a text is for; the theme picks the font.</summary>
    public enum UniversalTextRole { Body, Strong, Button, Small, Title, Headline, Caption, Menu, Tab, Segment, Navigation }

    /// <summary>A control that is only seen.</summary>
    public abstract class UniversalStatic : UniversalControl
    {
        internal UniversalStatic(Kind kind) : base(kind) { TabStop = false; }
        protected override bool TakesFocus { get { return false; } }
        protected override bool UsesCharacters { get { return false; } }
        protected override bool UsesKey(Keys key) { return false; }
        [DefaultValue(false)] public new bool TabStop { get { return base.TabStop; } set { base.TabStop = value; } }
    }

    [ToolboxBitmap(typeof(Label)), DefaultProperty("Text"), Description("Text in a font and a colour of the theme.")]
    public class UniversalLabel : UniversalStatic
    {
        public UniversalLabel() : base(Kind.Label) { AutoSize = true; }
        protected override Padding DefaultPadding { get { return Padding.Empty; } }
        [DefaultValue(true)] public override bool AutoSize { get { return base.AutoSize; } set { base.AutoSize = value; } }
        protected override void OnTextChanged(EventArgs e) { Set(Prop.Text, UseMnemonic ? WithoutMnemonic(Text) : Text); base.OnTextChanged(e); }
        [DefaultValue(true), Category("Appearance"), Description("The letter after an \"&\" takes the focus to the next control. The line below it is not drawn.")]
        public bool UseMnemonic { get; set; } = true;
        protected override string MnemonicText { get { return UseMnemonic ? Text : ""; } }
        protected override void OnMnemonic() { if (Parent != null) Parent.SelectNextControl(this, true, false, true, false); }
        [DefaultValue(UniversalTextRole.Body), Category("Appearance")]
        public UniversalTextRole TextRole { get { return (UniversalTextRole)GetInt(Prop.TextRole, 0); } set { Set(Prop.TextRole, (int)value); } }
        [DefaultValue(UniversalColor.Text), Category("Appearance")]
        public UniversalColor TextColor { get { return (UniversalColor)GetInt(Prop.ColorRole, (int)UniversalColor.Text); } set { Set(Prop.ColorRole, (int)value); } }
        [DefaultValue(false), Category("Appearance"), Description("Breaks the text in lines that fit the width.")]
        public bool WordWrap { get { return GetBool(Prop.Wrap); } set { Set(Prop.Wrap, value); } }
        [DefaultValue(HorizontalAlignment.Left), Category("Appearance")]
        public HorizontalAlignment TextAlign
        {
            get { int a = GetInt(Prop.Align, 0); return a == 1 ? HorizontalAlignment.Center : a == 2 ? HorizontalAlignment.Right : HorizontalAlignment.Left; }
            set { Set(Prop.Align, value == HorizontalAlignment.Center ? 1 : value == HorizontalAlignment.Right ? 2 : 0); }
        }
        [DefaultValue(0), Category("Accessibility"), Description("Level of a heading, from 1; 0 is an ordinary text.")]
        public int HeadingLevel { get { return GetInt(Prop.Heading, 0); } set { Set(Prop.Heading, Math.Max(0, Math.Min(6, value))); } }
    }

    [ToolboxBitmap(typeof(ProgressBar)), DefaultProperty("Value"), Description("Progress, as a bar or a ring.")]
    public class UniversalProgressBar : UniversalStatic
    {
        int minimum, maximum = 100, value;
        public UniversalProgressBar() : base(Kind.Progress) { }
        protected override Size DefaultSize { get { return new Size(180, 20); } }
        [DefaultValue(0), Category("Behavior")] public int Minimum { get { return minimum; } set { minimum = value; maximum = Math.Max(value, maximum); Value = Math.Max(value, this.value); Give(); } }
        [DefaultValue(100), Category("Behavior")] public int Maximum { get { return maximum; } set { maximum = value; minimum = Math.Min(value, minimum); Value = Math.Min(value, this.value); Give(); } }
        [DefaultValue(0), Category("Behavior"), Bindable(true)]
        public int Value { get { return value; } set { if (value < minimum || value > maximum) throw new ArgumentOutOfRangeException("value"); this.value = value; Give(); } }
        void Give() { Set(Prop.Value, maximum == minimum ? 0 : (int)((long)(value - minimum) * 1000 / ((long)maximum - minimum))); }
        [DefaultValue(false), Category("Behavior"), Description("Working, with no known end.")]
        public bool Busy { get { return GetBool(Prop.Busy); } set { Set(Prop.Busy, value); } }
        [DefaultValue(false), Category("Appearance"), Description("A ring; a theme without rings draws a bar.")]
        public bool Ring { get { return GetBool(Prop.Variant); } set { Set(Prop.Variant, value); } }
        public void PerformStep() { Increment(10); }
        public void Increment(int by) { Value = Math.Max(minimum, Math.Min(maximum, value + by)); }
    }

    [ToolboxBitmap(typeof(ProgressBar)), DefaultProperty("Busy"), Description("The mark of a short wait: a shape that changes in Material 3 Expressive, and a ring in the other themes.")]
    public class UniversalLoadingIndicator : UniversalStatic
    {
        int value;
        public UniversalLoadingIndicator() : base(Kind.LoadingIndicator) { Set(Prop.Busy, true); Set(Prop.Value, 0); }
        protected override Size DefaultSize { get { return new Size(48, 48); } }
        [DefaultValue(true), Category("Behavior"), Description("Working. Without it, it shows the value: how far a list was pulled to be read again.")]
        public bool Busy { get { return GetBool(Prop.Busy); } set { Set(Prop.Busy, value); } }
        [DefaultValue(0), Category("Behavior"), Bindable(true), Description("From 0 to 100.")]
        public int Value { get { return value; } set { if (value < 0 || value > 100) throw new ArgumentOutOfRangeException("value"); this.value = value; Set(Prop.Value, value * 10); } }
        [DefaultValue(false), Category("Appearance"), Description("On a container of its own, to stand out from what is below it.")]
        public bool Contained { get { return GetBool(Prop.Variant); } set { Set(Prop.Variant, value); } }
    }

    [ToolboxBitmap(typeof(Label)), Description("Small mark with a count; without a text, a dot.")]
    public class UniversalBadge : UniversalStatic
    {
        public UniversalBadge() : base(Kind.Badge) { AutoSize = true; }
        protected override Padding DefaultPadding { get { return Padding.Empty; } }
        [DefaultValue(true)] public override bool AutoSize { get { return base.AutoSize; } set { base.AutoSize = value; } }
        protected override void OnTextChanged(EventArgs e) { Set(Prop.Text, Text); base.OnTextChanged(e); }
    }

    [ToolboxBitmap(typeof(PictureBox)), Description("Initials of a name.")]
    public class UniversalAvatar : UniversalStatic
    {
        public UniversalAvatar() : base(Kind.Avatar) { AutoSize = true; }
        protected override Padding DefaultPadding { get { return Padding.Empty; } }
        [DefaultValue(true)] public override bool AutoSize { get { return base.AutoSize; } set { base.AutoSize = value; } }
        protected override void OnTextChanged(EventArgs e) { Set(Prop.Text, Text); base.OnTextChanged(e); }
    }

    [ToolboxBitmap(typeof(Splitter)), Description("Line between contents.")]
    public class UniversalDivider : UniversalStatic
    {
        public UniversalDivider() : base(Kind.Divider) { }
        protected override Padding DefaultPadding { get { return Padding.Empty; } }
        protected override Size DefaultSize { get { return new Size(200, 1); } }
        [DefaultValue(false), Category("Appearance")]
        public bool Vertical { get { return GetInt(Prop.Horizontal, 1) == 0; } set { AutoHeight = !value; Set(Prop.Horizontal, !value); } }
    }

    [ToolboxBitmap(typeof(StatusStrip)), DefaultProperty("Text"), Description("Status bar: a text and other fields.")]
    public class UniversalStatusBar : UniversalStatic
    {
        readonly UniversalItemCollection items;
        public UniversalStatusBar() : base(Kind.StatusBar) { items = new UniversalItemCollection(this); Dock = DockStyle.Bottom; }
        protected override Padding DefaultPadding { get { return Padding.Empty; } }
        protected override Size DefaultSize { get { return new Size(300, 24); } }
        [DefaultValue(DockStyle.Bottom)] public override DockStyle Dock { get { return base.Dock; } set { base.Dock = value; } }
        [DesignerSerializationVisibility(DesignerSerializationVisibility.Content), Category("Data"), Description("The fields after the text.")]
        public UniversalItemCollection Items { get { return items; } }
        protected override void OnTextChanged(EventArgs e) { Set(Prop.Text, Text); base.OnTextChanged(e); }
        internal override void WriteItems(Action<Prop, string> set) { if (items != null) set(Prop.Items, items.Write()); }
    }
}
