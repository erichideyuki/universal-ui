// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Globalization;
using System.Text;

namespace UniversalUI.WinForms
{
    /// <summary>A row of a list, a node of a tree, an entry of a menu, a tab, a button of a tool bar.</summary>
    [DefaultProperty("Text"), DesignTimeVisible(false)]
    public class UniversalItem
    {
        string text = "", detail = "", trailing = "", third = "", overline = "", person = "", actionText = "";
        UniversalIcon icon, actionIcon;
        bool enabled = true, separator, strong, expanded, showText;
        bool? isChecked;
        UniversalItemCollection items;
        internal UniversalItemCollection Owner;

        public UniversalItem() { }
        public UniversalItem(string text) { this.text = text ?? ""; }
        public UniversalItem(string text, UniversalIcon icon) : this(text) { this.icon = icon; }
        public UniversalItem(string text, params UniversalItem[] items) : this(text) { Items.AddRange(items); }

        void Change<T>(ref T field, T value)
        {
            if (EqualityComparer<T>.Default.Equals(field, value)) return;
            field = value;
            if (Owner != null) Owner.Changed();
        }

        [DefaultValue(""), Localizable(true)] public string Text { get { return text; } set { Change(ref text, value ?? ""); } }
        /// <summary>Second line, in a list; the badge, in a side bar.</summary>
        [DefaultValue(""), Localizable(true)] public string Detail { get { return detail; } set { Change(ref detail, value ?? ""); } }
        /// <summary>Third line, in a list.</summary>
        [DefaultValue(""), Localizable(true)] public string Third { get { return third; } set { Change(ref third, value ?? ""); } }
        /// <summary>Text at the end of the first line; the shortcut of a menu entry, which is only shown.</summary>
        [DefaultValue(""), Localizable(true)] public string Trailing { get { return trailing; } set { Change(ref trailing, value ?? ""); } }
        /// <summary>A few words over the first line, in a list.</summary>
        [DefaultValue(""), Localizable(true)] public string Overline { get { return overline; } set { Change(ref overline, value ?? ""); } }
        /// <summary>Someone whose initials show in a row of a list, in the place of the icon.</summary>
        [DefaultValue("")] public string Person { get { return person; } set { Change(ref person, value ?? ""); } }
        /// <summary>A button at the end of a row of a list, which raises ItemAction.</summary>
        [DefaultValue(UniversalIcon.None)] public UniversalIcon ActionIcon { get { return actionIcon; } set { Change(ref actionIcon, value); } }
        /// <summary>The name of that button, for who does not see it.</summary>
        [DefaultValue(""), Localizable(true)] public string ActionText { get { return actionText; } set { Change(ref actionText, value ?? ""); } }
        [DefaultValue(UniversalIcon.None)] public UniversalIcon Icon { get { return icon; } set { Change(ref icon, value); } }
        [DefaultValue(true)] public bool Enabled { get { return enabled; } set { Change(ref enabled, value); } }
        /// <summary>A line between entries; a section title, in a side bar.</summary>
        [DefaultValue(false)] public bool Separator { get { return separator; } set { Change(ref separator, value); } }
        /// <summary>The first line stands out.</summary>
        [DefaultValue(false)] public bool Strong { get { return strong; } set { Change(ref strong, value); } }
        /// <summary>A mark in a menu or in a tool bar; null for an entry without one.</summary>
        [DefaultValue(null)] public bool? Checked { get { return isChecked; } set { Change(ref isChecked, value); } }
        /// <summary>What is inside shows, in a tree.</summary>
        [DefaultValue(false)] public bool Expanded { get { return expanded; } set { Change(ref expanded, value); } }
        /// <summary>The text beside the icon, in a tool bar.</summary>
        [DefaultValue(false)] public bool ShowText { get { return showText; } set { Change(ref showText, value); } }
        /// <summary>Nodes of a tree, entries of a submenu.</summary>
        [DesignerSerializationVisibility(DesignerSerializationVisibility.Content)]
        public UniversalItemCollection Items { get { return items ?? (items = new UniversalItemCollection(this)); } }
        [DefaultValue(null), TypeConverter(typeof(StringConverter))] public object Tag { get; set; }
        /// <summary>The entry was chosen in a menu or in a tool bar.</summary>
        public event EventHandler Click;

        // what the user did is not a change to be given back
        internal void Track(bool? check, bool? open) { if (check != null) isChecked = check; if (open != null) expanded = open.Value; }
        internal void RaiseClick() { if (Click != null) Click(this, EventArgs.Empty); }
        internal bool HasItems { get { return items != null && items.Count > 0; } }

        internal ItemFlags Flags
        {
            get
            {
                return (enabled ? 0 : ItemFlags.Disabled) | (separator ? ItemFlags.Separator : 0) | (strong ? ItemFlags.Strong : 0) | (expanded ? ItemFlags.Expanded : 0) | (showText ? ItemFlags.ShowText : 0)
                    | (isChecked == null ? 0 : ItemFlags.Checkable) | (isChecked == true ? ItemFlags.Checked : 0) | (HasItems ? ItemFlags.Folds : 0);
            }
        }

        public override string ToString() { return text; }
        public static implicit operator UniversalItem(string text) { return new UniversalItem(text); }
    }

    /// <summary>Items of a control, or inside another item.</summary>
    public class UniversalItemCollection : Collection<UniversalItem>
    {
        readonly UniversalControl control;
        readonly UniversalItem item;
        int updating;

        internal UniversalItemCollection(UniversalControl control) { this.control = control; }
        internal UniversalItemCollection(UniversalItem item) { this.item = item; }

        public UniversalItem Add(string text) { var i = new UniversalItem(text); Add(i); return i; }
        public UniversalItem Add(string text, UniversalIcon icon) { var i = new UniversalItem(text, icon); Add(i); return i; }
        public void AddRange(params UniversalItem[] items)
        {
            BeginUpdate();
            foreach (UniversalItem i in items) Add(i);
            EndUpdate();
        }
        public void AddRange(params string[] items) { AddRange(Array.ConvertAll(items, t => new UniversalItem(t))); }

        /// <summary>Nothing is measured until <see cref="EndUpdate"/>.</summary>
        public void BeginUpdate() { updating++; }
        public void EndUpdate() { if (--updating == 0) Changed(); }

        UniversalControl Root { get { return control ?? (item.Owner == null ? null : item.Owner.Root); } }
        void Changing(bool goes) { UniversalControl c = Root; if (c != null) c.ItemsChanging(goes); }

        internal void Changed()
        {
            if (updating > 0) return;
            if (control != null) control.ItemsChanged();
            else if (item.Owner != null) item.Owner.Changed();
        }

        protected override void InsertItem(int index, UniversalItem item) { if (item == null) throw new ArgumentNullException("item"); Changing(false); base.InsertItem(index, item); item.Owner = this; Changed(); }
        protected override void SetItem(int index, UniversalItem item)
        {
            if (item == null) throw new ArgumentNullException("item");
            Changing(true);
            UniversalItem old = this[index];
            old.Owner = null;
            base.SetItem(index, item);
            item.Owner = this;
            UniversalControl c = Root;
            if (c != null) c.ItemReplaced(old, item);
            Changed();
        }
        protected override void RemoveItem(int index) { Changing(true); this[index].Owner = null; base.RemoveItem(index); Changed(); }
        protected override void ClearItems() { Changing(true); foreach (UniversalItem i in this) i.Owner = null; base.ClearItems(); Changed(); }

        /// <summary>All of them in the order of the screen, those inside others too: the id of one is its place here.</summary>
        internal List<UniversalItem> Flat() { var all = new List<UniversalItem>(); Collect(all); return all; }
        void Collect(List<UniversalItem> all) { foreach (UniversalItem i in this) { all.Add(i); if (i.HasItems) i.Items.Collect(all); } }

        /// <summary>The text uui.dll takes.</summary>
        internal string Write()
        {
            var s = new StringBuilder();
            int id = 0;
            Write(s, ref id, 0);
            return s.ToString();
        }
        void Write(StringBuilder s, ref int id, int level)
        {
            foreach (UniversalItem i in this)
            {
                if (id > 0) s.Append('\x1E');
                s.Append(Clean(i.Text)).Append('\x1F').Append(Clean(i.Detail)).Append('\x1F').Append(Clean(i.Trailing)).Append('\x1F').Append(Clean(i.Third)).Append('\x1F');
                s.Append(Number(id++)).Append('\x1F').Append(Number(level)).Append('\x1F').Append(Number((int)i.Icon)).Append('\x1F').Append(Number((int)i.Flags));
                if (i.Overline != "" || i.Person != "" || i.ActionIcon != UniversalIcon.None)
                    s.Append("\x1F\x1F").Append(Clean(i.Overline)).Append('\x1F').Append(Clean(i.Person)).Append('\x1F').Append(Number((int)i.ActionIcon)).Append('\x1F').Append(Clean(i.ActionText));
                if (i.HasItems) i.Items.Write(s, ref id, level + 1);
            }
        }

        internal static string Number(int n) { return n.ToString(CultureInfo.InvariantCulture); }
        // the two separators mean nothing in a text of a screen
        internal static string Clean(string text) { return text.Replace('\x1E', ' ').Replace('\x1F', ' '); }
        internal static int[] Numbers(string text) { return text == "" ? new int[0] : Array.ConvertAll(text.Split('\x1F'), t => int.Parse(t, CultureInfo.InvariantCulture)); }
        internal static string Join(IEnumerable<int> numbers) { var all = new List<string>(); foreach (int n in numbers) all.Add(Number(n)); return string.Join("\x1F", all.ToArray()); }
    }

    /// <summary>An event about an item.</summary>
    public class UniversalItemEventArgs : EventArgs
    {
        public UniversalItemEventArgs(UniversalItem item, int index) { Item = item; Index = index; }
        public UniversalItem Item { get; private set; }
        public int Index { get; private set; }
    }
}
