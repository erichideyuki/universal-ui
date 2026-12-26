// SPDX-License-Identifier: MPL-2.0

using System;
using System.ComponentModel;
using System.Drawing;
using System.Windows.Forms;

namespace UniversalUI.WinForms
{
    /// <summary>Emphasis of an icon button.</summary>
    public enum UniversalIconButtonStyle { Standard, Filled, Tonal, Outlined }

    /// <summary>Width of an icon button.</summary>
    public enum UniversalButtonWidth { Default, Narrow, Wide }

    /// <summary>Colours of a floating action button; a theme without them has one.</summary>
    public enum UniversalFabColor { PrimaryContainer, SecondaryContainer, TertiaryContainer, Primary, Secondary, Tertiary }

    /// <summary>Size of a floating action button.</summary>
    public enum UniversalFabSize { Regular, Medium, Large }

    /// <summary>What the kinds of buttons share.</summary>
    [DefaultEvent("Click"), DefaultProperty("Text")]
    public abstract class UniversalButtonBase : UniversalControl
    {
        internal UniversalButtonBase(Kind kind) : base(kind) { }

        protected override bool ClicksByItself { get { return true; } }
        protected override bool UsesCharacters { get { return false; } }
        // the arrows go to the neighbour, as from any button
        protected override bool UsesKey(Keys key) { return false; }
        protected override string MnemonicText { get { return Text; } }
        protected override void OnMnemonic() { if (SelectForPress()) PerformClick(); }
        /// <summary>False when the field with the focus did not let it go.</summary>
        internal bool SelectForPress() { Select(); IContainerControl c = GetContainerControl(); return c == null || c.ActiveControl == this; }
        internal override string GetTextOfLabel() { return Text; }
        protected override Size DefaultSize { get { return new Size(100, 32); } }

        [DefaultValue(UniversalIcon.None), Category("Appearance"), Description("Icon before the text.")]
        public virtual UniversalIcon Icon { get { return (UniversalIcon)GetInt(Prop.Icon, 0); } set { Set(Prop.Icon, (int)value); } }

        protected override void OnTextChanged(EventArgs e) { Set(Prop.Text, WithoutMnemonic(Text)); base.OnTextChanged(e); }

        /// <summary>Does what a click does.</summary>
        public virtual void PerformClick() { if (CanSelect || Enabled && Visible) OnClick(EventArgs.Empty); }
        internal override void On(Happened what, int value) { if (what == Happened.Click) PerformClick(); }
    }

    [ToolboxBitmap(typeof(Button)), Description("Button with only an icon; the text is its name and its tooltip.")]
    public class UniversalIconButton : UniversalButtonBase
    {
        public UniversalIconButton() : base(Kind.IconButton) { AutoSize = true; }

        [DefaultValue(UniversalIconButtonStyle.Standard), Category("Appearance")]
        public UniversalIconButtonStyle ButtonStyle { get { return (UniversalIconButtonStyle)GetInt(Prop.Variant, 0); } set { Set(Prop.Variant, (int)value); } }
        [DefaultValue(UniversalButtonSize.Default), Category("Appearance"), Description("Size of the button; the first one is that of the theme.")]
        public UniversalButtonSize ButtonSize { get { return (UniversalButtonSize)GetInt(Prop.ButtonSize, 0); } set { Set(Prop.ButtonSize, (int)value); } }
        [DefaultValue(UniversalButtonWidth.Default), Category("Appearance"), Description("Narrower or wider than the usual one.")]
        public UniversalButtonWidth ButtonWidth { get { return (UniversalButtonWidth)GetInt(Prop.ButtonWidth, 0); } set { Set(Prop.ButtonWidth, (int)value); } }
        [DefaultValue(false), Category("Appearance"), Description("Square with rounded corners, where the theme has round buttons.")]
        public bool Square { get { return GetBool(Prop.Square); } set { Set(Prop.Square, value); } }
        [DefaultValue(true)] public override bool AutoSize { get { return base.AutoSize; } set { base.AutoSize = value; } }

        [DefaultValue(false), Category("Behavior"), Description("Each press turns it on or off.")]
        public bool Toggle { get { return GetBool(Prop.Toggle); } set { Set(Prop.Toggle, value); } }
        [DefaultValue(false), Category("Appearance")]
        public bool Checked { get { return GetBool(Prop.Checked); } set { if (Checked != value) { Set(Prop.Checked, value); OnCheckedChanged(EventArgs.Empty); } } }
        public event EventHandler CheckedChanged;
        protected virtual void OnCheckedChanged(EventArgs e) { if (CheckedChanged != null) CheckedChanged(this, e); }
        internal override Prop[] State { get { return new[] { Prop.Checked }; } }
        internal override void On(Happened what, int value)
        {
            if (what == Happened.Toggle) { OnCheckedChanged(EventArgs.Empty); OnClick(EventArgs.Empty); } else base.On(what, value);
        }
        public override void PerformClick() { if (Toggle) Checked = !Checked; base.PerformClick(); }
    }

    [ToolboxBitmap(typeof(Button)), Description("Floating action button: the main thing to do in a screen.")]
    public class UniversalFloatingButton : UniversalButtonBase
    {
        public UniversalFloatingButton() : base(Kind.Fab) { AutoSize = true; }
        // for its shadow under the pointer; the margin that Material gives it, too
        protected override Padding DefaultPadding { get { return new Padding(16); } }
        [DefaultValue(true)] public override bool AutoSize { get { return base.AutoSize; } set { base.AutoSize = value; } }
        [DefaultValue(UniversalFabColor.PrimaryContainer), Category("Appearance"), Description("Colours of the button.")]
        public UniversalFabColor FabColor { get { return (UniversalFabColor)GetInt(Prop.FabColor, 0); } set { Set(Prop.FabColor, (int)value); } }
        [DefaultValue(UniversalFabSize.Regular), Category("Appearance"), Description("Size of the button.")]
        public UniversalFabSize FabSize { get { return (UniversalFabSize)GetInt(Prop.FabSize, 0); } set { Set(Prop.FabSize, (int)value); } }
        [DefaultValue(false), Category("Appearance"), Description("The text shows beside the icon.")]
        public bool Extended { get { return GetBool(Prop.Wrap); } set { Set(Prop.Wrap, value); } }
    }

    [ToolboxBitmap(typeof(Button)), DefaultEvent("ItemClick"), Description("Button that opens a menu.")]
    public class UniversalMenuButton : UniversalButtonBase
    {
        readonly UniversalItemCollection items;
        public UniversalMenuButton() : base(Kind.MenuButton) { items = new UniversalItemCollection(this); }

        [DesignerSerializationVisibility(DesignerSerializationVisibility.Content), Category("Data"), Description("The entries of the menu.")]
        public UniversalItemCollection Items { get { return items; } }
        [DefaultValue(UniversalButtonStyle.Outlined), Category("Appearance")]
        public UniversalButtonStyle ButtonStyle { get { return (UniversalButtonStyle)GetInt(Prop.Variant, 0); } set { Set(Prop.Variant, (int)value); } }
        [DefaultValue(false), Category("Appearance"), Description("Only the \"more\" icon; the text is its name.")]
        public bool Overflow { get { return GetBool(Prop.Toggle); } set { Set(Prop.Toggle, value); } }
        /// <summary>The menu is open.</summary>
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public bool DroppedDown { get { return Surface != 0 && GetBool(Prop.Open); } set { if (Surface != 0) Set(Prop.Open, value); } }

        public event EventHandler<UniversalItemEventArgs> ItemClick;
        protected virtual void OnItemClick(UniversalItemEventArgs e) { e.Item.RaiseClick(); if (ItemClick != null) ItemClick(this, e); }

        internal override Prop[] State { get { return new[] { Prop.Open }; } }
        internal override void WriteItems(Action<Prop, string> set) { if (items != null) set(Prop.Items, items.Write()); }
        protected override bool UsesKey(Keys key) { return key == Keys.Down; }
        public override void PerformClick() { DroppedDown = true; }
        internal override void On(Happened what, int value) { Menus.Chosen(items, what, value, OnItemClick); }
    }

    /// <summary>What the buttons with a menu share.</summary>
    [DefaultEvent("ItemClick")]
    public abstract class UniversalButtonWithItems : UniversalButtonBase
    {
        readonly UniversalItemCollection items;
        internal UniversalButtonWithItems(Kind kind) : base(kind) { items = new UniversalItemCollection(this); AutoSize = true; }
        [DefaultValue(true)] public override bool AutoSize { get { return base.AutoSize; } set { base.AutoSize = value; } }

        [DesignerSerializationVisibility(DesignerSerializationVisibility.Content), Category("Data"), Description("The entries of the menu.")]
        public UniversalItemCollection Items { get { return items; } }
        /// <summary>The menu is open.</summary>
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public bool DroppedDown { get { return Surface != 0 && GetBool(Prop.Open); } }

        public event EventHandler<UniversalItemEventArgs> ItemClick;
        protected virtual void OnItemClick(UniversalItemEventArgs e) { e.Item.RaiseClick(); if (ItemClick != null) ItemClick(this, e); }

        internal override Prop[] State { get { return new[] { Prop.Open }; } }
        internal override void WriteItems(Action<Prop, string> set) { if (items != null) set(Prop.Items, items.Write()); }
        internal override void On(Happened what, int value) { if (what == Happened.Command) Menus.Chosen(items, what, value, OnItemClick); else base.On(what, value); }
    }

    [ToolboxBitmap(typeof(ToolStrip)), DefaultEvent("ItemClick"), Description("Buttons beside each other. An item with Checked set stays on or off.")]
    public class UniversalButtonGroup : UniversalControl
    {
        readonly UniversalItemCollection items;
        public UniversalButtonGroup() : base(Kind.ButtonGroup) { items = new UniversalItemCollection(this); AutoSize = true; }
        [DefaultValue(true)] public override bool AutoSize { get { return base.AutoSize; } set { base.AutoSize = value; } }
        protected override Size DefaultSize { get { return new Size(240, 40); } }
        protected override bool UsesCharacters { get { return false; } }

        [DesignerSerializationVisibility(DesignerSerializationVisibility.Content), Category("Data"), Description("The buttons. One with an icon shows its text only with ShowText.")]
        public UniversalItemCollection Items { get { return items; } }
        [DefaultValue(UniversalButtonStyle.Tonal), Category("Appearance")]
        public UniversalButtonStyle ButtonStyle { get { return (UniversalButtonStyle)GetInt(Prop.Variant, (int)UniversalButtonStyle.Tonal); } set { Set(Prop.Variant, (int)value); } }
        [DefaultValue(UniversalButtonSize.Default), Category("Appearance"), Description("Size of the buttons; the first one is that of the theme.")]
        public UniversalButtonSize ButtonSize { get { return (UniversalButtonSize)GetInt(Prop.ButtonSize, 0); } set { Set(Prop.ButtonSize, (int)value); } }
        [DefaultValue(false), Category("Appearance"), Description("Square with rounded corners, where the theme has round buttons.")]
        public bool Square { get { return GetBool(Prop.Square); } set { Set(Prop.Square, value); } }
        [DefaultValue(false), Category("Behavior"), Description("Turning one on does not turn the others off.")]
        public bool MultiSelect { get { return GetBool(Prop.Multiple); } set { Set(Prop.Multiple, value); } }

        public event EventHandler<UniversalItemEventArgs> ItemClick;
        protected virtual void OnItemClick(UniversalItemEventArgs e) { e.Item.RaiseClick(); if (ItemClick != null) ItemClick(this, e); }

        internal override void WriteItems(Action<Prop, string> set)
        {
            if (items == null) return;
            set(Prop.Items, items.Write());
            var on = new System.Collections.Generic.List<int>();
            for (int i = 0; i < items.Count; i++) if (items[i].Checked == true) on.Add(i);
            set(Prop.Selection, UniversalItemCollection.Join(on.ToArray()));
        }
        internal override void On(Happened what, int value)
        {
            if (what != Happened.Select || value < 0 || value >= items.Count) return;
            var on = new System.Collections.Generic.List<int>(UniversalItemCollection.Numbers(GetText(Prop.Selection)));
            for (int i = 0; i < items.Count; i++) if (items[i].Checked != null) items[i].Track(on.Contains(i), null);
            OnItemClick(new UniversalItemEventArgs(items[value], value));
        }
    }

    [ToolboxBitmap(typeof(Button)), Description("An action, and beside it a menu of more like it. Click is of the first; ItemClick, of the menu.")]
    public class UniversalSplitButton : UniversalButtonWithItems
    {
        public UniversalSplitButton() : base(Kind.SplitButton) { }
        [DefaultValue(UniversalButtonStyle.Outlined), Category("Appearance")]
        public UniversalButtonStyle ButtonStyle { get { return (UniversalButtonStyle)GetInt(Prop.Variant, 0); } set { Set(Prop.Variant, (int)value); } }
        [DefaultValue(UniversalButtonSize.Default), Category("Appearance"), Description("Size of the button; the first one is that of the theme.")]
        public UniversalButtonSize ButtonSize { get { return (UniversalButtonSize)GetInt(Prop.ButtonSize, 0); } set { Set(Prop.ButtonSize, (int)value); } }
        protected override bool UsesKey(Keys key) { return key == Keys.Down || key == Keys.Left || key == Keys.Right; }
    }

    [ToolboxBitmap(typeof(Button)), Description("Floating action button that opens a few actions. The text is its name.")]
    public class UniversalFloatingMenuButton : UniversalButtonWithItems
    {
        public UniversalFloatingMenuButton() : base(Kind.FabMenu) { }
        // for its shadow under the pointer; the margin that Material gives it, too
        protected override Padding DefaultPadding { get { return new Padding(16); } }
        [DefaultValue(UniversalFabColor.PrimaryContainer), Category("Appearance"), Description("Colours of the button.")]
        public UniversalFabColor FabColor { get { return (UniversalFabColor)GetInt(Prop.FabColor, 0); } set { Set(Prop.FabColor, (int)value); } }
        [DefaultValue(UniversalFabSize.Regular), Category("Appearance"), Description("Size of the button.")]
        public UniversalFabSize FabSize { get { return (UniversalFabSize)GetInt(Prop.FabSize, 0); } set { Set(Prop.FabSize, (int)value); } }
        protected override bool UsesKey(Keys key) { return key == Keys.Down || key == Keys.Up; }
    }

    internal static class Menus
    {
        internal static void Chosen(UniversalItemCollection items, Happened what, int id, Action<UniversalItemEventArgs> tell)
        {
            if (what != Happened.Command) return;
            var all = items.Flat();
            if (id < all.Count) tell(new UniversalItemEventArgs(all[id], id));
        }
    }

    [ToolboxBitmap(typeof(MenuStrip)), DefaultEvent("ItemClick"), Description("Menu bar.")]
    public class UniversalMenuBar : UniversalControl
    {
        readonly UniversalItemCollection items;
        public UniversalMenuBar() : base(Kind.MenuBar) { items = new UniversalItemCollection(this); Dock = DockStyle.Top; }
        // a command is for the control that has the focus, as with the strips of WinForms
        internal override bool FocusOnPress { get { return false; } }
        protected override Padding DefaultPadding { get { return Padding.Empty; } }
        protected override Size DefaultSize { get { return new Size(300, 28); } }
        [DefaultValue(DockStyle.Top)] public override DockStyle Dock { get { return base.Dock; } set { base.Dock = value; } }
        [DesignerSerializationVisibility(DesignerSerializationVisibility.Content), Category("Data"), Description("The menus; the entries are the items of each one.")]
        public UniversalItemCollection Items { get { return items; } }
        public event EventHandler<UniversalItemEventArgs> ItemClick;
        protected virtual void OnItemClick(UniversalItemEventArgs e) { e.Item.RaiseClick(); if (ItemClick != null) ItemClick(this, e); }
        internal override void WriteItems(Action<Prop, string> set) { if (items != null) set(Prop.Items, items.Write()); }
        internal override void On(Happened what, int value) { Menus.Chosen(items, what, value, OnItemClick); }
    }

    [ToolboxBitmap(typeof(ToolStrip)), DefaultEvent("ItemClick"), Description("Tool bar; what does not fit goes to a menu.")]
    public class UniversalToolBar : UniversalControl
    {
        readonly UniversalItemCollection items;
        public UniversalToolBar() : base(Kind.ToolBar) { items = new UniversalItemCollection(this); }
        internal override bool FocusOnPress { get { return false; } }
        protected override Padding DefaultPadding { get { return Padding.Empty; } }
        protected override Size DefaultSize { get { return new Size(300, 40); } }
        [DesignerSerializationVisibility(DesignerSerializationVisibility.Content), Category("Data")]
        public UniversalItemCollection Items { get { return items; } }
        public event EventHandler<UniversalItemEventArgs> ItemClick;
        protected virtual void OnItemClick(UniversalItemEventArgs e) { e.Item.RaiseClick(); if (ItemClick != null) ItemClick(this, e); }
        internal override void WriteItems(Action<Prop, string> set) { if (items != null) set(Prop.Items, items.Write()); }
        internal override void On(Happened what, int value)
        {
            if (what != Happened.Command) return;
            // the ones that are on, by their place in the bar
            var on = new System.Collections.Generic.List<int>(UniversalItemCollection.Numbers(GetText(Prop.Selection)));
            for (int i = 0; i < items.Count; i++) if (items[i].Checked != null) items[i].Track(on.Contains(i), null);
            Menus.Chosen(items, what, value, OnItemClick);
        }
    }
}
