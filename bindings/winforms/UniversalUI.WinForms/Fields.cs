// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Drawing;
using System.Globalization;
using System.Windows.Forms;

namespace UniversalUI.WinForms
{
    /// <summary>Look of the box of a field.</summary>
    public enum UniversalFieldStyle { Outlined, Filled }

    /// <summary>What the fields share: a label, a line below and an error.</summary>
    public abstract class UniversalField : UniversalControl
    {
        internal UniversalField(Kind kind) : base(kind) { }
        protected override Size DefaultSize { get { return new Size(180, 32); } }
        [DefaultValue(""), Category("Appearance"), Localizable(true), Description("Name of the field: above it, or inside it in the themes that float it.")]
        public string Label { get { return GetText(Prop.Label); } set { Set(Prop.Label, value); } }
        [DefaultValue(""), Category("Appearance"), Localizable(true), Description("Line below the field.")]
        public string HelperText { get { return GetText(Prop.Helper); } set { Set(Prop.Helper, value); } }
        [DefaultValue(false), Category("Behavior"), Description("Assistive technology tells that it has to be filled.")]
        public bool Required { get { return GetBool(Prop.Required); } set { Set(Prop.Required, value); } }
    }

    /// <summary>What the fields to type in share.</summary>
    [DefaultProperty("Text"), DefaultEvent("TextChanged"), DefaultBindingProperty("Text")]
    public abstract class UniversalTextBase : UniversalField
    {
        internal UniversalTextBase(Kind kind) : base(kind) { }
        internal override Prop[] State { get { return new[] { Prop.Text }; } }

        [DefaultValue("")]
        public override string Text
        {
            get { return Out(GetText(Prop.Text)); }
            set
            {
                if (Text == (value ?? "")) return;
                Set(Prop.Text, In(value));
                OnTextChanged(EventArgs.Empty);
            }
        }
        // the components have one character for a line break
        static string In(string text) { return (text ?? "").Replace("\r\n", "\n"); }
        internal virtual string Out(string text) { return text; }

        [DefaultValue(""), Category("Appearance"), Localizable(true), Description("Text shown while the field is empty.")]
        public string PlaceholderText { get { return GetText(Prop.Placeholder); } set { Set(Prop.Placeholder, value); } }
        [DefaultValue(""), Category("Appearance"), Localizable(true), Description("Marks the field as wrong, with the reason.")]
        public string ErrorText { get { return GetText(Prop.Error); } set { Set(Prop.Error, value); } }

        public void Clear() { Text = ""; }
        internal override void On(Happened what, int value) { if (what == Happened.Edit) OnTextChanged(EventArgs.Empty); }
    }

    [ToolboxBitmap(typeof(TextBox)), Description("Text field of one line.")]
    public class UniversalTextBox : UniversalTextBase
    {
        public UniversalTextBox() : base(Kind.TextField) { }
        [DefaultValue(UniversalFieldStyle.Outlined), Category("Appearance")]
        public UniversalFieldStyle FieldStyle { get { return (UniversalFieldStyle)GetInt(Prop.Variant, 0); } set { Set(Prop.Variant, (int)value); } }
        [DefaultValue(UniversalIcon.None), Category("Appearance")]
        public UniversalIcon Icon { get { return (UniversalIcon)GetInt(Prop.Icon, 0); } set { Set(Prop.Icon, (int)value); } }
        [DefaultValue(false), Category("Behavior")] public bool ReadOnly { get { return GetBool(Prop.ReadOnly); } set { Set(Prop.ReadOnly, value); } }
        [DefaultValue(false), Category("Behavior"), Description("Shows a bullet for each character.")]
        public bool UseSystemPasswordChar { get { return GetBool(Prop.Password); } set { Set(Prop.Password, value); } }
        [DefaultValue(0), Category("Behavior"), Description("Most characters it takes; 0 is any number.")]
        public int MaxLength { get { return GetInt(Prop.MaxLength, 0); } set { Set(Prop.MaxLength, value); } }

        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public int SelectionStart { get { return Range(0); } set { Select(value, SelectionLength); } }
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public int SelectionLength { get { return Range(1) - Range(0); } set { Select(SelectionStart, value); } }
        int Range(int end) { int[] r = UniversalItemCollection.Numbers(GetText(Prop.Selection)); return r.Length == 2 ? r[end] : 0; }
        public void Select(int start, int length) { Set(Prop.Selection, UniversalItemCollection.Join(new[] { start, start + length })); }
        public void SelectAll() { Select(0, Text.Length); }
    }

    [ToolboxBitmap(typeof(TextBox)), DefaultEvent("TextChanged"), Description("Search field.")]
    public class UniversalSearchBox : UniversalControl
    {
        public UniversalSearchBox() : base(Kind.SearchField) { }
        protected override Size DefaultSize { get { return new Size(180, 32); } }
        internal override Prop[] State { get { return new[] { Prop.Text }; } }
        // Escape empties it before it closes the dialog
        protected override bool UsesKey(Keys key) { return base.UsesKey(key) || key == Keys.Escape && Text != "" || key == Keys.Enter && Search != null; }
        [DefaultValue("")]
        public override string Text { get { return GetText(Prop.Text); } set { if (Text != (value ?? "")) { Set(Prop.Text, value); OnTextChanged(EventArgs.Empty); } } }
        [DefaultValue(""), Category("Appearance"), Localizable(true), Description("Text shown while it is empty, which is its name too.")]
        public string PlaceholderText { get { return GetText(Prop.Placeholder); } set { Set(Prop.Placeholder, value); } }
        /// <summary>Enter was pressed.</summary>
        public event EventHandler Search;
        protected virtual void OnSearch(EventArgs e) { if (Search != null) Search(this, e); }
        internal override void On(Happened what, int value) { if (what == Happened.Edit) OnTextChanged(EventArgs.Empty); else if (what == Happened.Click) OnSearch(EventArgs.Empty); }
    }

    [ToolboxBitmap(typeof(RichTextBox)), Description("Text field of several lines.")]
    public class UniversalTextArea : UniversalTextBase
    {
        public UniversalTextArea() : base(Kind.TextArea) { Set(Prop.Rows, 1000); }
        protected override bool NaturalHeight { get { return false; } }
        protected override Size DefaultSize { get { return new Size(240, 90); } }
        protected override bool UsesKey(Keys key) { return base.UsesKey(key) || key == Keys.Enter; }
        internal override string Out(string text) { return text.Replace("\n", Environment.NewLine); }
        [DefaultValue(false), Category("Behavior")] public bool ReadOnly { get { return GetBool(Prop.ReadOnly); } set { Set(Prop.ReadOnly, value); } }
        [DefaultValue(UniversalFieldStyle.Outlined), Category("Appearance")]
        public UniversalFieldStyle FieldStyle { get { return (UniversalFieldStyle)GetInt(Prop.Variant, 0); } set { Set(Prop.Variant, (int)value); } }
        [Browsable(false)]
        public string[] Lines { get { return GetText(Prop.Text).Split('\n'); } }
        internal override Size Measure(Size max)
        {
            // it shows the lines that fit: the height is of whoever places it
            return new Size(DefaultSize.Width, Height);
        }
    }

    [ToolboxBitmap(typeof(NumericUpDown)), DefaultProperty("Value"), DefaultEvent("ValueChanged"), Description("Whole number, typed or stepped.")]
    public class UniversalNumberBox : UniversalField
    {
        public UniversalNumberBox() : base(Kind.NumberField) { }
        protected override Size DefaultSize { get { return new Size(120, 32); } }
        internal override Prop[] State { get { return new[] { Prop.Value }; } }
        [DefaultValue(0), Category("Data")] public int Minimum { get { return GetInt(Prop.Min, 0); } set { if (value > Maximum) Maximum = value; Limit(Prop.Min, value); } }
        [DefaultValue(100), Category("Data")] public int Maximum { get { return GetInt(Prop.Max, 100); } set { if (value < Minimum) Minimum = value; Limit(Prop.Max, value); } }
        [DefaultValue(1), Category("Data")] public int Increment { get { return GetInt(Prop.Step, 1); } set { Set(Prop.Step, Math.Max(1, value)); } }
        [DefaultValue(0), Category("Data"), Bindable(true)]
        public int Value
        {
            get { return Math.Min(Maximum, Math.Max(Minimum, GetInt(Prop.Value, Minimum))); }
            set
            {
                if (value < Minimum || value > Maximum) throw new ArgumentOutOfRangeException("value");
                if (Value == value) return;
                Set(Prop.Value, value);
                OnValueChanged(EventArgs.Empty);
            }
        }
        protected override bool ProcessDialogKey(Keys keyData)
        {
            if (keyData == Keys.Enter) TakeTyped();
            return base.ProcessDialogKey(keyData);
        }
        void Limit(Prop prop, int value)
        {
            int before = Value;
            Set(prop, value);
            if (Value != before) { Set(Prop.Value, Value); OnValueChanged(EventArgs.Empty); }
        }
        /// <summary>What was typed is taken with Enter or when the focus leaves.</summary>
        public event EventHandler ValueChanged;
        protected virtual void OnValueChanged(EventArgs e) { if (ValueChanged != null) ValueChanged(this, e); }
        internal override void On(Happened what, int value) { if (what == Happened.Value) OnValueChanged(EventArgs.Empty); }
    }

    /// <summary>What the two drop-down lists share.</summary>
    public abstract class UniversalDropDown : UniversalItemsControl
    {
        internal UniversalDropDown(Kind kind) : base(kind) { }
        protected override Size DefaultSize { get { return new Size(180, 32); } }
        [DefaultValue(""), Category("Appearance"), Localizable(true)] public string Label { get { return GetText(Prop.Label); } set { Set(Prop.Label, value); } }
        [DefaultValue(""), Category("Appearance"), Localizable(true)] public string PlaceholderText { get { return GetText(Prop.Placeholder); } set { Set(Prop.Placeholder, value); } }
        [DefaultValue(false), Category("Behavior")] public bool Required { get { return GetBool(Prop.Required); } set { Set(Prop.Required, value); } }
        /// <summary>The list is open.</summary>
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public bool DroppedDown { get { return Surface != 0 && GetBool(Prop.Open); } set { if (Surface != 0 && DroppedDown != value) Set(Prop.Open, value); } }
        internal override Prop[] State { get { return new[] { Prop.Selected, Prop.Open }; } }
    }

    [ToolboxBitmap(typeof(ComboBox)), Description("One of a list that drops.")]
    public class UniversalSelect : UniversalDropDown
    {
        public UniversalSelect() : base(Kind.Select) { }
        [DefaultValue(""), Category("Appearance"), Localizable(true)] public string HelperText { get { return GetText(Prop.Helper); } set { Set(Prop.Helper, value); } }
        [DefaultValue(""), Category("Appearance"), Localizable(true)] public string ErrorText { get { return GetText(Prop.Error); } set { Set(Prop.Error, value); } }
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public override string Text { get { UniversalItem i = SelectedItem; return i == null ? "" : i.Text; } set { } }
    }

    [ToolboxBitmap(typeof(ComboBox)), DefaultEvent("TextChanged"), Description("Text field with a list of suggestions.")]
    public class UniversalComboBox : UniversalDropDown
    {
        public UniversalComboBox() : base(Kind.ComboBox) { }
        internal override Prop[] State { get { return new[] { Prop.Text, Prop.Selected, Prop.Open }; } }
        [DefaultValue("")]
        public override string Text
        {
            get
            {
                // until there is a component, only the item is known
                UniversalItem i = Surface == 0 ? SelectedItem : null;
                return i == null ? GetText(Prop.Text) : i.Text;
            }
            set
            {
                if (Text == (value ?? "")) return;
                int before = SelectedIndex;
                Forget(Prop.Selected);
                Set(Prop.Text, value);
                if (Surface == 0) for (int i = Items.Count - 1; i >= 0; i--) if (Items[i].Text == value) Set(Prop.Selected, i);
                OnTextChanged(EventArgs.Empty);
                if (SelectedIndex != before) OnSelectedIndexChanged(EventArgs.Empty);
            }
        }
        public override int SelectedIndex
        {
            get { return base.SelectedIndex; }
            set
            {
                if (value < -1 || value >= Items.Count) throw new ArgumentOutOfRangeException("value");
                if (SelectedIndex == value) return;
                string before = Text;
                Choose(value);
                if (Text != before) OnTextChanged(EventArgs.Empty);
                OnSelectedIndexChanged(EventArgs.Empty);
            }
        }
        void Choose(int i)
        {
            Set(Prop.Selected, i);
            // the component does it by itself
            if (Surface == 0 && i < 0) Set(Prop.Text, "");
        }
        internal override int[] Chosen { get { return base.Chosen; } set { Choose(value.Length == 0 ? -1 : value[0]); } }
        internal override void ChosenWent() { OnTextChanged(EventArgs.Empty); base.ChosenWent(); }
        [DefaultValue(false), Category("Behavior"), Description("Only the items are values.")]
        public bool LimitToList { get { return GetBool(Prop.Restricted); } set { Set(Prop.Restricted, value); } }
        internal override void On(Happened what, int value)
        {
            if (what == Happened.Edit || what == Happened.Select) OnTextChanged(EventArgs.Empty);
            base.On(what, value);
        }
    }

    [ToolboxBitmap(typeof(TextBox)), DefaultEvent("ChipsChanged"), Description("Field of chips: Enter or a comma adds what was typed.")]
    public class UniversalChipBox : UniversalField
    {
        public UniversalChipBox() : base(Kind.ChipField) { }
        internal override Prop[] State { get { return new[] { Prop.Items }; } }
        protected override bool UsesKey(Keys key) { return base.UsesKey(key) || key == Keys.Enter; }
        [Category("Data"), Localizable(true)]
        public string[] Chips
        {
            get { string all = GetText(Prop.Items); return all == "" ? new string[0] : all.Split('\x1E'); }
            set { Set(Prop.Items, string.Join("\x1E", Array.ConvertAll(value ?? new string[0], UniversalItemCollection.Clean))); OnChipsChanged(EventArgs.Empty); }
        }
        bool ShouldSerializeChips() { return Chips.Length > 0; }
        void ResetChips() { Chips = null; }
        public event EventHandler ChipsChanged;
        protected virtual void OnChipsChanged(EventArgs e) { if (ChipsChanged != null) ChipsChanged(this, e); }
        internal override void On(Happened what, int value) { if (what == Happened.Edit) { FitContent(); OnChipsChanged(EventArgs.Empty); } }
    }

    internal static class Days
    {
        static readonly DateTime Start = new DateTime(1970, 1, 1);
        internal const int None = int.MinValue;
        internal static int From(DateTime? d) { return d == null ? None : (d.Value.Date - Start).Days; }
        internal static DateTime? To(int days) { return days == None ? (DateTime?)null : Start.AddDays(days); }
        /// <summary>Months and weekdays from Monday, in the language of the user.</summary>
        internal static string Names
        {
            get
            {
                DateTimeFormatInfo f = CultureInfo.CurrentCulture.DateTimeFormat;
                var all = new List<string>();
                for (int i = 0; i < 12; i++) all.Add(CultureInfo.CurrentCulture.TextInfo.ToTitleCase(f.MonthNames[i]));
                for (int i = 0; i < 7; i++) all.Add(f.AbbreviatedDayNames[(i + 1) % 7].TrimEnd('.'));
                return string.Join("\x1E", all.ToArray());
            }
        }
        /// <summary>0 is Monday.</summary>
        internal static int First { get { return ((int)CultureInfo.CurrentCulture.DateTimeFormat.FirstDayOfWeek + 6) % 7; } }
    }

    [ToolboxBitmap(typeof(DateTimePicker)), DefaultProperty("Value"), DefaultEvent("ValueChanged"), Description("Date, typed or chosen in a calendar.")]
    public class UniversalDatePicker : UniversalField
    {
        public UniversalDatePicker() : base(Kind.DateField)
        {
            // as people write it here: the order of the three numbers and what is between them
            string pattern = CultureInfo.CurrentCulture.DateTimeFormat.ShortDatePattern;
            int d = pattern.IndexOf('d'), m = pattern.IndexOf('M'), y = pattern.IndexOf('y');
            string between = CultureInfo.CurrentCulture.DateTimeFormat.DateSeparator;
            Set(Prop.Placeholder, between.Trim() == "" ? "/" : between.Trim().Substring(0, 1));
            Set(Prop.Variant, y < m ? 0 : d < m ? 1 : 2);
            Set(Prop.FirstWeekday, Days.First);
            Set(Prop.Items, Days.Names);
            Set(Prop.Today, Days.From(DateTime.Today));
        }
        internal override Prop[] State { get { return new[] { Prop.Value, Prop.Open }; } }
        protected override bool ProcessDialogKey(Keys keyData)
        {
            if (keyData == Keys.Enter) TakeTyped();
            return base.ProcessDialogKey(keyData);
        }
        [DefaultValue(null), Category("Behavior"), Bindable(true), Description("The date; empty for none.")]
        public DateTime? Value { get { return Days.To(GetInt(Prop.Value, Days.None)); } set { if (Value != (value == null ? value : value.Value.Date)) { Set(Prop.Value, Days.From(value)); OnValueChanged(EventArgs.Empty); } } }
        [DefaultValue(null), Category("Behavior")] public DateTime? MinDate { get { return Days.To(GetInt(Prop.Min, Days.None)); } set { Set(Prop.Min, Days.From(value)); } }
        [DefaultValue(null), Category("Behavior")] public DateTime? MaxDate { get { return Days.To(GetInt(Prop.Max, Days.None)); } set { Set(Prop.Max, Days.From(value)); } }
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public bool DroppedDown { get { return Surface != 0 && GetBool(Prop.Open); } set { if (Surface != 0 && DroppedDown != value) Set(Prop.Open, value); } }
        public event EventHandler ValueChanged;
        protected virtual void OnValueChanged(EventArgs e) { if (ValueChanged != null) ValueChanged(this, e); }
        internal override void On(Happened what, int value) { if (what == Happened.Value) OnValueChanged(EventArgs.Empty); }
    }

    [ToolboxBitmap(typeof(MonthCalendar)), DefaultEvent("DateSelected"), Description("Month calendar.")]
    public class UniversalCalendar : UniversalControl
    {
        public UniversalCalendar() : base(Kind.Calendar)
        {
            Set(Prop.Today, Days.From(DateTime.Today));
            Set(Prop.FirstWeekday, Days.First);
            Set(Prop.Items, Days.Names);
            AutoSize = true;
        }
        protected override Size DefaultSize { get { return new Size(260, 260); } }
        [DefaultValue(true)] public override bool AutoSize { get { return base.AutoSize; } set { base.AutoSize = value; } }
        internal override Prop[] State { get { return new[] { Prop.Value }; } }
        [DefaultValue(null), Category("Behavior"), Bindable(true)]
        public DateTime? SelectedDate { get { return Days.To(GetInt(Prop.Value, Days.None)); } set { if (SelectedDate != (value == null ? value : value.Value.Date)) { Set(Prop.Value, Days.From(value)); OnDateSelected(EventArgs.Empty); } } }
        [DefaultValue(null), Category("Behavior")] public DateTime? MinDate { get { return Days.To(GetInt(Prop.Min, Days.None)); } set { Set(Prop.Min, Days.From(value)); } }
        [DefaultValue(null), Category("Behavior")] public DateTime? MaxDate { get { return Days.To(GetInt(Prop.Max, Days.None)); } set { Set(Prop.Max, Days.From(value)); } }
        public event EventHandler DateSelected;
        protected virtual void OnDateSelected(EventArgs e) { if (DateSelected != null) DateSelected(this, e); }
        internal override void On(Happened what, int value) { if (what == Happened.Value) OnDateSelected(EventArgs.Empty); }
    }
}
