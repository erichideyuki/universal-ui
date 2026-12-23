// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections;
using System.ComponentModel;
using System.Drawing;
using System.Windows.Forms;

namespace UniversalUI.WinForms
{
    [ToolboxBitmap(typeof(CheckBox)), DefaultProperty("Checked"), DefaultEvent("CheckedChanged"), Description("Check box.")]
    public class UniversalCheckBox : UniversalControl
    {
        public UniversalCheckBox() : base(Kind.CheckBox) { }
        protected override Size DefaultSize { get { return new Size(140, 24); } }
        protected override bool ClicksByItself { get { return true; } }
        protected override bool UsesCharacters { get { return false; } }
        protected override bool UsesKey(Keys key) { return false; }
        protected override string MnemonicText { get { return Text; } }
        protected override void OnMnemonic() { Select(); if (AutoCheck) Checked = !Checked; OnClick(EventArgs.Empty); }
        internal override string GetTextOfLabel() { return Text; }
        internal override Prop[] State { get { return new[] { Prop.Checked }; } }
        protected override void OnTextChanged(EventArgs e) { Set(Prop.Text, WithoutMnemonic(Text)); base.OnTextChanged(e); }

        [DefaultValue(true), Category("Behavior"), Description("A press changes it. Otherwise the program does, in Click.")]
        public bool AutoCheck { get; set; } = true;
        [DefaultValue(false), Category("Appearance"), Bindable(true)]
        public bool Checked { get { return CheckState != CheckState.Unchecked; } set { if (Checked != value) CheckState = value ? CheckState.Checked : CheckState.Unchecked; } }
        /// <summary>Indeterminate is only given by the program: the user turns it on or off.</summary>
        [DefaultValue(CheckState.Unchecked), Category("Appearance"), Bindable(true)]
        public CheckState CheckState
        {
            get { return (CheckState)GetInt(Prop.Checked, 0); }
            set
            {
                CheckState before = CheckState;
                if (before == value) return;
                Set(Prop.Checked, (int)value);
                Tell(before);
            }
        }
        public event EventHandler CheckedChanged, CheckStateChanged;
        protected virtual void OnCheckedChanged(EventArgs e) { if (CheckedChanged != null) CheckedChanged(this, e); }
        protected virtual void OnCheckStateChanged(EventArgs e) { if (CheckStateChanged != null) CheckStateChanged(this, e); }

        CheckState last;
        void Tell(CheckState before)
        {
            last = CheckState;
            if ((before != CheckState.Unchecked) != Checked) OnCheckedChanged(EventArgs.Empty);
            OnCheckStateChanged(EventArgs.Empty);
        }
        internal override void On(Happened what, int value)
        {
            if (what != Happened.Toggle) return;
            if (AutoCheck) Tell(last); else Set(Prop.Checked, (int)last);
            OnClick(EventArgs.Empty);
        }
    }

    [ToolboxBitmap(typeof(CheckBox)), DefaultProperty("Checked"), DefaultEvent("CheckedChanged"), Description("On/off switch; a theme without one draws a check box.")]
    public class UniversalSwitch : UniversalControl
    {
        public UniversalSwitch() : base(Kind.Switch) { }
        protected override Size DefaultSize { get { return new Size(140, 24); } }
        protected override bool ClicksByItself { get { return true; } }
        protected override bool UsesCharacters { get { return false; } }
        protected override bool UsesKey(Keys key) { return false; }
        protected override string MnemonicText { get { return Text; } }
        protected override void OnMnemonic() { Select(); Checked = !Checked; }
        internal override string GetTextOfLabel() { return Text; }
        internal override Prop[] State { get { return new[] { Prop.Checked }; } }
        protected override void OnTextChanged(EventArgs e) { Set(Prop.Text, WithoutMnemonic(Text)); base.OnTextChanged(e); }
        [DefaultValue(false), Category("Appearance"), Bindable(true)]
        public bool Checked { get { return GetBool(Prop.Checked); } set { if (Checked != value) { Set(Prop.Checked, value); OnCheckedChanged(EventArgs.Empty); } } }
        public event EventHandler CheckedChanged;
        protected virtual void OnCheckedChanged(EventArgs e) { if (CheckedChanged != null) CheckedChanged(this, e); }
        internal override void On(Happened what, int value) { if (what == Happened.Toggle) { OnCheckedChanged(EventArgs.Empty); OnClick(EventArgs.Empty); } }
    }

    /// <summary>A control with items of which one is chosen.</summary>
    [DefaultProperty("Items"), DefaultEvent("SelectedIndexChanged")]
    public abstract class UniversalItemsControl : UniversalControl
    {
        readonly UniversalItemCollection items;
        internal UniversalItemsControl(Kind kind) : base(kind) { items = new UniversalItemCollection(this); }

        [DesignerSerializationVisibility(DesignerSerializationVisibility.Content), Category("Data"), Description("What there is to choose.")]
        public UniversalItemCollection Items { get { return items; } }

        [DefaultValue(-1), Category("Behavior"), Bindable(true), Description("The one chosen, from 0; -1 is none.")]
        public virtual int SelectedIndex
        {
            get { return GetInt(Prop.Selected, -1); }
            set
            {
                if (value < -1 || value >= Items.Count) throw new ArgumentOutOfRangeException("value");
                if (SelectedIndex == value) return;
                Forget(Prop.Selection);
                Set(Prop.Selected, value);
                OnSelectedIndexChanged(EventArgs.Empty);
            }
        }

        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public UniversalItem SelectedItem
        {
            get { int i = SelectedIndex; return i >= 0 && i < Items.Count ? Items[i] : null; }
            set { SelectedIndex = value == null ? -1 : Items.IndexOf(value); }
        }

        public event EventHandler SelectedIndexChanged;
        protected virtual void OnSelectedIndexChanged(EventArgs e) { if (SelectedIndexChanged != null) SelectedIndexChanged(this, e); }

        internal override IList Choices { get { return Items; } }
        internal override int[] Chosen { get { int i = SelectedIndex; return i < 0 ? new int[0] : new[] { i }; } set { Set(Prop.Selected, value.Length == 0 ? -1 : value[0]); } }
        internal override void ChosenWent() { OnSelectedIndexChanged(EventArgs.Empty); }

        internal override Prop[] State { get { return new[] { Prop.Selected }; } }
        internal override void WriteItems(Action<Prop, string> set) { if (items != null) set(Prop.Items, items.Write()); }
        internal override void On(Happened what, int value) { if (what == Happened.Select) OnSelectedIndexChanged(EventArgs.Empty); }
    }

    [ToolboxBitmap(typeof(RadioButton)), Description("Radio buttons of which one is chosen; one stop for Tab.")]
    public class UniversalRadioGroup : UniversalItemsControl
    {
        public UniversalRadioGroup() : base(Kind.RadioGroup) { }
        protected override Size DefaultSize { get { return new Size(160, 80); } }
        protected override bool UsesCharacters { get { return false; } }
        [DefaultValue(false), Category("Layout"), Description("Side by side.")]
        public bool Horizontal { get { return GetBool(Prop.Horizontal); } set { Set(Prop.Horizontal, value); } }
    }

    [ToolboxBitmap(typeof(RadioButton)), Description("Segments joined in one button.")]
    public class UniversalSegmentedButton : UniversalItemsControl
    {
        public UniversalSegmentedButton() : base(Kind.Segmented) { }
        protected override Size DefaultSize { get { return new Size(240, 32); } }
        protected override bool UsesCharacters { get { return false; } }
        [DefaultValue(false), Category("Behavior"), Description("Each segment turns on and off by itself.")]
        public bool MultiSelect { get { return GetBool(Prop.Multiple); } set { Set(Prop.Multiple, value); } }
        // one or many, they are kept in the same way
        internal override Prop[] State { get { return new[] { Prop.Selection }; } }
        public override int SelectedIndex
        {
            get { int[] all = SelectedIndices; return all.Length == 0 ? -1 : all[0]; }
            set
            {
                if (value < -1 || value >= Items.Count) throw new ArgumentOutOfRangeException("value");
                if (SelectedIndex != value || SelectedIndices.Length > 1) SelectedIndices = value < 0 ? new int[0] : new[] { value };
            }
        }
        internal override int[] Chosen { get { return SelectedIndices; } set { Set(Prop.Selection, UniversalItemCollection.Join(value)); } }
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public int[] SelectedIndices
        {
            get { return UniversalItemCollection.Numbers(GetText(Prop.Selection)); }
            set { Set(Prop.Selection, UniversalItemCollection.Join(value)); OnSelectedIndexChanged(EventArgs.Empty); }
        }
    }

    [ToolboxBitmap(typeof(CheckBox)), DefaultEvent("Click"), Description("Small button with a text: a filter, an action, something that can be removed.")]
    public class UniversalChip : UniversalButtonBase
    {
        public UniversalChip() : base(Kind.Chip) { AutoSize = true; }
        [DefaultValue(true)] public override bool AutoSize { get { return base.AutoSize; } set { base.AutoSize = value; } }
        [DefaultValue(false), Category("Behavior"), Description("A filter, which each press turns on or off.")]
        public bool Filter { get { return GetBool(Prop.Toggle); } set { Set(Prop.Toggle, value); } }
        [DefaultValue(false), Category("Behavior"), Description("Has a mark that raises Removed.")]
        public bool Removable { get { return GetBool(Prop.Removable); } set { Set(Prop.Removable, value); } }
        [DefaultValue(false), Category("Appearance")]
        public bool Checked { get { return GetBool(Prop.Checked); } set { if (Checked != value) { Set(Prop.Checked, value); OnCheckedChanged(EventArgs.Empty); } } }
        public event EventHandler CheckedChanged, Removed;
        protected virtual void OnCheckedChanged(EventArgs e) { if (CheckedChanged != null) CheckedChanged(this, e); }
        internal override Prop[] State { get { return new[] { Prop.Checked }; } }
        internal override void On(Happened what, int value)
        {
            if (what == Happened.Toggle) { OnCheckedChanged(EventArgs.Empty); OnClick(EventArgs.Empty); }
            else if (what == Happened.Dismiss) { if (Removed != null) Removed(this, EventArgs.Empty); }
            else base.On(what, value);
        }
        public override void PerformClick() { if (Filter) Checked = !Checked; base.PerformClick(); }
    }

    [ToolboxBitmap(typeof(TrackBar)), DefaultProperty("Value"), DefaultEvent("ValueChanged"), Description("Slider over whole numbers.")]
    public class UniversalSlider : UniversalControl
    {
        public UniversalSlider() : base(Kind.Slider) { }
        protected override Size DefaultSize { get { return new Size(200, 32); } }
        protected override bool UsesCharacters { get { return false; } }
        internal override Prop[] State { get { return new[] { Prop.Value }; } }
        [DefaultValue(0), Category("Behavior")] public int Minimum { get { return GetInt(Prop.Min, 0); } set { if (value > Maximum) Maximum = value; Limit(Prop.Min, value); } }
        [DefaultValue(100), Category("Behavior")] public int Maximum { get { return GetInt(Prop.Max, 100); } set { if (value < Minimum) Minimum = value; Limit(Prop.Max, value); } }
        [DefaultValue(1), Category("Behavior")] public int SmallChange { get { return GetInt(Prop.Step, 1); } set { Set(Prop.Step, Math.Max(1, value)); } }
        [DefaultValue(10), Category("Behavior")] public int LargeChange { get { return GetInt(Prop.Page, 10); } set { Set(Prop.Page, Math.Max(1, value)); } }
        [DefaultValue(0), Category("Behavior"), Bindable(true)]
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
        void Limit(Prop prop, int value)
        {
            int before = Value;
            Set(prop, value);
            if (Value != before) { Set(Prop.Value, Value); OnValueChanged(EventArgs.Empty); }
        }
        public event EventHandler ValueChanged;
        protected virtual void OnValueChanged(EventArgs e) { if (ValueChanged != null) ValueChanged(this, e); }
        internal override void On(Happened what, int value) { if (what == Happened.Value) OnValueChanged(EventArgs.Empty); }
    }
}
