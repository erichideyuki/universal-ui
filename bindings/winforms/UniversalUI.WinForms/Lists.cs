// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Drawing;
using System.Text;
using System.Windows.Forms;

namespace UniversalUI.WinForms
{
    /// <summary>What shows that a row of a list is chosen.</summary>
    public enum UniversalRowMark { None, CheckBox, RadioButton, Switch }

    [ToolboxBitmap(typeof(ListBox)), Description("List with up to three lines a row. Only the rows in view are drawn.")]
    public class UniversalListBox : UniversalItemsControl
    {
        public UniversalListBox() : base(Kind.List) { }
        protected override bool NaturalHeight { get { return false; } }
        protected override Size DefaultSize { get { return new Size(200, 160); } }
        internal override Prop[] State { get { return new[] { Prop.Selection }; } }

        [DefaultValue(false), Category("Behavior"), Description("Several rows, with Ctrl and Shift.")]
        public bool MultiSelect { get { return GetBool(Prop.Multiple); } set { Set(Prop.Multiple, value); } }
        [DefaultValue(false), Category("Appearance"), Description("A line between the rows.")]
        public bool Separators { get { return GetBool(Prop.Separators); } set { Set(Prop.Separators, value); } }
        [DefaultValue(false), Category("Appearance"), Description("Without the frame and the background.")]
        public bool Borderless { get { return GetBool(Prop.Borderless); } set { Set(Prop.Borderless, value); } }

        [DefaultValue(false), Category("Appearance"), Description("Each row on a surface of its own, over what is behind the list; in a theme without them, lines.")]
        public bool RowSurfaces { get { return GetBool(Prop.RowSurfaces); } set { Set(Prop.RowSurfaces, value); } }
        [DefaultValue(UniversalRowMark.None), Category("Appearance"), Description("What shows that a row is chosen, besides its colour. A check box and a switch take any number of rows.")]
        public UniversalRowMark RowMark { get { return (UniversalRowMark)GetInt(Prop.RowMark, 0); } set { Set(Prop.RowMark, (int)value); } }
        [DefaultValue(false), Category("Appearance"), Description("The mark is at the end of the row.")]
        public bool MarkAtEnd { get { return GetBool(Prop.MarkAtEnd); } set { Set(Prop.MarkAtEnd, value); } }

        /// <summary>The button at the end of a row was pressed: <see cref="UniversalItem.ActionIcon"/>.</summary>
        public event EventHandler<UniversalItemEventArgs> ItemAction;
        protected virtual void OnItemAction(UniversalItemEventArgs e) { if (ItemAction != null) ItemAction(this, e); }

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
        /// <summary>Enter or a double click on a row.</summary>
        public event EventHandler ItemActivate;
        protected virtual void OnItemActivate(EventArgs e) { if (ItemActivate != null) ItemActivate(this, e); }
        internal override void On(Happened what, int value) { if (what == Happened.Click) OnItemActivate(EventArgs.Empty); else if (what == Happened.Command) Menus.Chosen(Items, what, value, OnItemAction); else base.On(what, value); }
    }

    /// <summary>A column of a table.</summary>
    [DesignTimeVisible(false)]
    public class UniversalColumn
    {
        internal UniversalTable Owner;
        string text = "";
        int width = 120;
        HorizontalAlignment align;
        bool sortable = true;
        public UniversalColumn() { }
        public UniversalColumn(string text, int width) { this.text = text ?? ""; this.width = width; }
        public UniversalColumn(string text, int width, HorizontalAlignment align) : this(text, width) { this.align = align; }
        void Change() { if (Owner != null) Owner.ItemsChanged(); }
        [DefaultValue(""), Localizable(true)] public string Text { get { return text; } set { text = value ?? ""; Change(); } }
        /// <summary>In logical pixels; the last column also takes what is left.</summary>
        [DefaultValue(120)] public int Width { get { return width; } set { width = Math.Max(0, value); Change(); } }
        [DefaultValue(HorizontalAlignment.Left)] public HorizontalAlignment TextAlign { get { return align; } set { align = value; Change(); } }
        [DefaultValue(true)] public bool Sortable { get { return sortable; } set { sortable = value; Change(); } }
        internal void Track(int width) { this.width = width; }
        internal string Write()
        {
            ItemFlags flags = (sortable ? 0 : ItemFlags.NotSortable) | (align == HorizontalAlignment.Right ? ItemFlags.AlignEnd : align == HorizontalAlignment.Center ? ItemFlags.AlignCentre : 0);
            return UniversalItemCollection.Clean(text) + "\x1F\x1F\x1F\x1F\x1F\x1F\x1F" + UniversalItemCollection.Number((int)flags) + "\x1F" + UniversalItemCollection.Number(width);
        }
        public override string ToString() { return text; }
    }

    public class UniversalColumnCollection : Collection<UniversalColumn>
    {
        readonly UniversalTable table;
        internal UniversalColumnCollection(UniversalTable table) { this.table = table; }
        public UniversalColumn Add(string text, int width) { var c = new UniversalColumn(text, width); Add(c); return c; }
        public UniversalColumn Add(string text, int width, HorizontalAlignment align) { var c = new UniversalColumn(text, width, align); Add(c); return c; }
        protected override void InsertItem(int index, UniversalColumn item) { base.InsertItem(index, item); item.Owner = table; table.ItemsChanged(); }
        protected override void SetItem(int index, UniversalColumn item) { this[index].Owner = null; base.SetItem(index, item); item.Owner = table; table.ItemsChanged(); }
        protected override void RemoveItem(int index) { this[index].Owner = null; base.RemoveItem(index); table.ItemsChanged(); }
        protected override void ClearItems() { foreach (UniversalColumn c in this) c.Owner = null; base.ClearItems(); table.ItemsChanged(); }
    }

    /// <summary>The rows, each one with the text of its cells.</summary>
    public class UniversalRowCollection : Collection<string[]>
    {
        readonly UniversalTable table;
        internal UniversalRowCollection(UniversalTable table) { this.table = table; }
        public new void Add(params string[] cells) { base.Add(cells); }
        public void AddRange(IEnumerable<string[]> rows) { foreach (string[] r in rows) base.Add(r); }
        protected override void InsertItem(int index, string[] item) { table.ItemsChanging(false); base.InsertItem(index, item); table.ItemsChanged(); }
        protected override void SetItem(int index, string[] item) { table.ItemsChanging(false); string[] old = this[index]; base.SetItem(index, item); table.ItemReplaced(old, item); table.ItemsChanged(); }
        protected override void RemoveItem(int index) { table.ItemsChanging(true); base.RemoveItem(index); table.ItemsChanged(); }
        protected override void ClearItems() { table.ItemsChanging(true); base.ClearItems(); table.ItemsChanged(); }
    }

    [ToolboxBitmap(typeof(DataGridView)), DefaultProperty("Columns"), DefaultEvent("SelectionChanged"), Description("Table of texts, with sorting and columns that resize. Not the data grid.")]
    public class UniversalTable : UniversalControl
    {
        readonly UniversalColumnCollection columns;
        readonly UniversalRowCollection rows;
        public UniversalTable() : base(Kind.Table) { columns = new UniversalColumnCollection(this); rows = new UniversalRowCollection(this); }
        protected override bool NaturalHeight { get { return false; } }
        protected override Size DefaultSize { get { return new Size(320, 180); } }
        internal override Prop[] State { get { return new[] { Prop.Selection, Prop.Sort }; } }

        [DesignerSerializationVisibility(DesignerSerializationVisibility.Content), Category("Data")] public UniversalColumnCollection Columns { get { return columns; } }
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)] public UniversalRowCollection Rows { get { return rows; } }
        [DefaultValue(false), Category("Behavior")] public bool MultiSelect { get { return GetBool(Prop.Multiple); } set { Set(Prop.Multiple, value); } }
        [DefaultValue(true), Category("Behavior")] public bool AllowColumnResize { get { return GetInt(Prop.Resizable, 1) != 0; } set { Set(Prop.Resizable, value); } }
        [DefaultValue(false), Category("Appearance")] public bool Borderless { get { return GetBool(Prop.Borderless); } set { Set(Prop.Borderless, value); } }

        internal override IList Choices { get { return rows; } }
        internal override int[] Chosen { get { return SelectedIndices; } set { Set(Prop.Selection, UniversalItemCollection.Join(value)); } }
        internal override void ChosenWent() { OnSelectionChanged(EventArgs.Empty); }

        /// <summary>Rows chosen, by their place in <see cref="Rows"/> whatever the order on the screen.</summary>
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public int[] SelectedIndices { get { return UniversalItemCollection.Numbers(GetText(Prop.Selection)); } set { Set(Prop.Selection, UniversalItemCollection.Join(value)); OnSelectionChanged(EventArgs.Empty); } }
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public int SelectedIndex { get { int[] all = SelectedIndices; return all.Length == 0 ? -1 : all[0]; } set { SelectedIndices = value < 0 ? new int[0] : new[] { value }; } }

        /// <summary>Column it is sorted by; -1 is none.</summary>
        [Browsable(false)] public int SortColumn { get { return Math.Abs(GetInt(Prop.Sort, 0)) - 1; } }
        [Browsable(false)] public bool SortAscending { get { return GetInt(Prop.Sort, 0) >= 0; } }
        public void Sort(int column, bool ascending)
        {
            if (column < 0 || column >= columns.Count) throw new ArgumentOutOfRangeException("column");
            Set(Prop.Sort, ascending ? column + 1 : -column - 1);
            OnSorted(EventArgs.Empty);
        }

        public event EventHandler SelectionChanged, Sorted, RowActivate;
        protected virtual void OnSelectionChanged(EventArgs e) { if (SelectionChanged != null) SelectionChanged(this, e); }
        protected virtual void OnSorted(EventArgs e) { if (Sorted != null) Sorted(this, e); }
        /// <summary>Enter or a double click on a row.</summary>
        protected virtual void OnRowActivate(EventArgs e) { if (RowActivate != null) RowActivate(this, e); }

        internal override void WriteItems(Action<Prop, string> set)
        {
            if (rows == null) return;
            var head = new List<string>();
            foreach (UniversalColumn c in columns) head.Add(c.Write());
            set(Prop.Columns, string.Join("\x1E", head.ToArray()));
            var s = new StringBuilder();
            for (int r = 0; r < rows.Count; r++)
            {
                string[] row = rows[r];
                if (r > 0) s.Append('\x1E');
                for (int i = 0; i < columns.Count; i++)
                {
                    if (i > 0) s.Append('\x1F');
                    if (i < row.Length) s.Append(UniversalItemCollection.Clean(row[i] ?? ""));
                }
            }
            // nothing at all is no rows: the only row, with an empty cell, has a second one that no column shows
            if (s.Length == 0 && rows.Count > 0) s.Append('\x1F');
            set(Prop.Items, s.ToString());
        }

        internal override void On(Happened what, int value)
        {
            switch (what)
            {
                case Happened.Select: OnSelectionChanged(EventArgs.Empty); break;
                case Happened.Click: OnRowActivate(EventArgs.Empty); break;
                case Happened.Value: OnSorted(EventArgs.Empty); break;
                case Happened.Edit:
                    string[] now = GetText(Prop.Columns).Split('\x1E');
                    for (int i = 0; i < columns.Count && i < now.Length; i++) columns[i].Track(int.Parse(now[i].Split('\x1F')[8]));
                    break;
            }
        }
    }

    [ToolboxBitmap(typeof(TreeView)), DefaultProperty("Nodes"), DefaultEvent("AfterSelect"), Description("Tree.")]
    public class UniversalTreeView : UniversalControl
    {
        readonly UniversalItemCollection nodes;
        public UniversalTreeView() : base(Kind.Tree) { nodes = new UniversalItemCollection(this); }
        protected override bool NaturalHeight { get { return false; } }
        protected override Size DefaultSize { get { return new Size(200, 180); } }
        internal override Prop[] State { get { return new[] { Prop.Selected }; } }
        [DesignerSerializationVisibility(DesignerSerializationVisibility.Content), Category("Data")] public UniversalItemCollection Nodes { get { return nodes; } }
        [DefaultValue(false), Category("Appearance")] public bool Borderless { get { return GetBool(Prop.Borderless); } set { Set(Prop.Borderless, value); } }
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public UniversalItem SelectedNode
        {
            get { int id = GetInt(Prop.Selected, -1); var all = nodes.Flat(); return id >= 0 && id < all.Count ? all[id] : null; }
            set { if (SelectedNode != value) { Set(Prop.Selected, value == null ? -1 : nodes.Flat().IndexOf(value)); OnAfterSelect(new UniversalItemEventArgs(value, GetInt(Prop.Selected, -1))); } }
        }
        internal override IList Choices { get { return nodes.Flat(); } }
        internal override int[] Chosen { get { int id = GetInt(Prop.Selected, -1); return id < 0 ? new int[0] : new[] { id }; } set { Set(Prop.Selected, value.Length == 0 ? -1 : value[0]); } }
        internal override void ChosenWent() { OnAfterSelect(new UniversalItemEventArgs(null, -1)); }
        public event EventHandler<UniversalItemEventArgs> AfterSelect, AfterExpand, AfterCollapse, NodeActivate;
        protected virtual void OnAfterSelect(UniversalItemEventArgs e) { if (AfterSelect != null) AfterSelect(this, e); }
        internal override void WriteItems(Action<Prop, string> set) { if (nodes != null) set(Prop.Items, nodes.Write()); }
        internal override void On(Happened what, int value)
        {
            if (what == Happened.Select) OnAfterSelect(new UniversalItemEventArgs(SelectedNode, value));
            else if (what == Happened.Click) { if (NodeActivate != null && SelectedNode != null) NodeActivate(this, new UniversalItemEventArgs(SelectedNode, GetInt(Prop.Selected, -1))); }
            else if (what == Happened.Open)
            {
                int id;
                Native.Check(Native.uui_get_int(Surface, Component, (uint)Prop.Toggled, out id));
                var all = nodes.Flat();
                if (id < 0 || id >= all.Count) return;
                all[id].Track(null, value != 0);
                var tell = value != 0 ? AfterExpand : AfterCollapse;
                if (tell != null) tell(this, new UniversalItemEventArgs(all[id], id));
            }
        }
    }

    [ToolboxBitmap(typeof(ToolStrip)), DefaultEvent("ItemClick"), Description("Path: each level is a place to go back to.")]
    public class UniversalBreadcrumb : UniversalControl
    {
        readonly UniversalItemCollection items;
        public UniversalBreadcrumb() : base(Kind.Breadcrumb) { items = new UniversalItemCollection(this); }
        protected override Size DefaultSize { get { return new Size(300, 28); } }
        protected override bool UsesCharacters { get { return false; } }
        [DesignerSerializationVisibility(DesignerSerializationVisibility.Content), Category("Data")] public UniversalItemCollection Items { get { return items; } }
        public event EventHandler<UniversalItemEventArgs> ItemClick;
        internal override void WriteItems(Action<Prop, string> set) { if (items != null) set(Prop.Items, items.Write()); }
        internal override void On(Happened what, int value) { if (what == Happened.Select && value < items.Count && ItemClick != null) ItemClick(this, new UniversalItemEventArgs(items[value], value)); }
    }

    [ToolboxBitmap(typeof(TreeView)), Description("Destinations of the program, with badges and counts; items inside others are indented.")]
    public class UniversalSideBar : UniversalItemsControl
    {
        public UniversalSideBar() : base(Kind.SideBar) { }
        protected override bool NaturalHeight { get { return false; } }
        protected override Padding DefaultPadding { get { return Padding.Empty; } }
        protected override Size DefaultSize { get { return new Size(200, 300); } }
        [DefaultValue(false), Category("Appearance"), Description("Narrow, with the text below the icon.")]
        public bool Rail { get { return GetBool(Prop.Variant); } set { Set(Prop.Variant, value); } }
        internal override IList Choices { get { return Items.Flat(); } }
        /// <summary>The place of an item counts those inside others: see <see cref="SelectedEntry"/>.</summary>
        public override int SelectedIndex
        {
            get { return GetInt(Prop.Selected, -1); }
            set { if (SelectedIndex != value) { Set(Prop.Selected, value); OnSelectedIndexChanged(EventArgs.Empty); } }
        }
        [Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
        public UniversalItem SelectedEntry { get { var all = Items.Flat(); int i = SelectedIndex; return i >= 0 && i < all.Count ? all[i] : null; } set { SelectedIndex = value == null ? -1 : Items.Flat().IndexOf(value); } }
    }
}
