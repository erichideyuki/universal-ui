// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Windows.Forms;
using UniversalUI.WinForms;

namespace UniversalUI.Demo
{
    /// <summary>A page for each group of controls, with the ones of WinForms beside ours where there is one.</summary>
    public class DemoForm : Form
    {
        readonly UniversalTheme theme = new UniversalTheme();
        readonly UniversalSideBar places = new UniversalSideBar();
        readonly UniversalSelect themes = new UniversalSelect();
        readonly UniversalSwitch dark = new UniversalSwitch();
        readonly UniversalSelect accents = new UniversalSelect();
        readonly UniversalSelect motions = new UniversalSelect();
        readonly UniversalStatusBar status = new UniversalStatusBar();
        readonly TextBox log = new TextBox();
        readonly Panel holder = new Panel();
        readonly List<Control> pages = new List<Control>();
        static readonly string[] Cities = { "Belém", "Curitiba", "Fortaleza", "Manaus", "Porto Alegre", "Recife", "Salvador", "São Paulo" };
        static readonly KeyValuePair<string, Color>[] Accents =
        {
            new KeyValuePair<string, Color>("Of the theme", Color.Empty), new KeyValuePair<string, Color>("Purple", Color.FromArgb(0x8E, 0x44, 0xAD)), new KeyValuePair<string, Color>("Green", Color.FromArgb(0x2E, 0x8B, 0x57)),
            new KeyValuePair<string, Color>("Orange", Color.FromArgb(0xC8, 0x64, 0x1E)), new KeyValuePair<string, Color>("Red", Color.FromArgb(0xB3, 0x26, 0x1E)),
        };

        public DemoForm()
        {
            SuspendLayout();
            Text = "Universal UI in Windows Forms";
            AutoScaleDimensions = new SizeF(96, 96);
            AutoScaleMode = AutoScaleMode.Dpi;
            ClientSize = new Size(1080, 720);
            StartPosition = FormStartPosition.CenterScreen;
            theme.ContainerControl = this;

            foreach (string name in UniversalTheme.Names) themes.Items.Add(new UniversalItem(UniversalTheme.DisplayName(name)) { Tag = name });
            foreach (KeyValuePair<string, Color> a in Accents) accents.Items.Add(a.Key);
            themes.SelectedIndex = Array.IndexOf(UniversalTheme.Names, theme.Theme);
            accents.SelectedIndex = 0;
            themes.AccessibleName = "Theme";
            accents.AccessibleName = "Accent";
            motions.AccessibleName = "Motion";
            motions.Items.AddRange("Automatic", "On", "Off");
            motions.SelectedIndex = 0;
            motions.SelectedIndexChanged += delegate { theme.Motion = (UniversalMotion)motions.SelectedIndex; Say("Motion: " + motions.Text); };
            dark.Text = "&Dark";
            themes.SelectedIndexChanged += delegate { theme.Theme = (string)themes.SelectedItem.Tag; Able(); Say("Theme: " + themes.Text); };
            accents.SelectedIndexChanged += delegate { theme.Accent = Accents[accents.SelectedIndex].Value; Say("Accent: " + accents.Text); };
            dark.CheckedChanged += delegate { theme.Dark = dark.Checked; Say("Dark: " + dark.Checked); };

            var bar = new FlowLayoutPanel { Dock = DockStyle.Top, AutoSize = true, Padding = new Padding(8, 6, 8, 2), WrapContents = false };
            themes.Width = 200;
            accents.Width = 170;
            motions.Width = 170;
            dark.AutoSize = true;
            foreach (Control c in new Control[] { new UniversalLabel { Text = "&Theme" }, themes, dark, new UniversalLabel { Text = "&Accent" }, accents, new UniversalLabel { Text = "&Motion" }, motions }) { c.Anchor = AnchorStyles.Left; bar.Controls.Add(c); }

            places.Dock = DockStyle.Left;
            places.Width = 190;
            places.AccessibleName = "Pages";
            Page("Buttons", UniversalIcon.Button, Buttons());
            Page("Choices", UniversalIcon.Check, Choices());
            Page("Text", UniversalIcon.Font, Texts());
            Page("Lists", UniversalIcon.Rows, Lists());
            Page("Table and tree", UniversalIcon.Grid, Tables());
            Page("Dates and status", UniversalIcon.Calendar, Dates());
            Page("Containers", UniversalIcon.Layers, Containers());
            Page("Bars and menus", UniversalIcon.Menu, Bars());
            places.SelectedIndexChanged += delegate { Show(places.SelectedIndex); };

            log.Dock = DockStyle.Bottom;
            log.Multiline = true;
            log.ReadOnly = true;
            log.Height = 90;
            log.ScrollBars = ScrollBars.Vertical;
            log.AccessibleName = "Events";
            log.TabStop = false;
            holder.Dock = DockStyle.Fill;
            status.Text = "Events of the controls are listed above";
            status.Items.Add("uui.dll, " + (IntPtr.Size == 8 ? "x64" : "x86"));

            Controls.Add(holder);
            Controls.Add(places);
            Controls.Add(bar);
            Controls.Add(log);
            Controls.Add(status);
            // Tab goes as the eyes do
            bar.TabIndex = 0; places.TabIndex = 1; holder.TabIndex = 2; log.TabIndex = 3; status.TabIndex = 4;
            theme.Changed += delegate { log.BackColor = theme.GetColor(UniversalColor.View); log.ForeColor = theme.GetColor(UniversalColor.Text); };
            places.SelectedIndex = 0;
            Able();
            ResumeLayout(true);
        }

        void Able()
        {
            dark.Enabled = UniversalTheme.HasDark(theme.Theme);
            accents.Enabled = UniversalTheme.HasAccent(theme.Theme);
        }

        void Page(string name, UniversalIcon icon, Control page)
        {
            places.Items.Add(name, icon);
            page.Dock = DockStyle.Fill;
            page.Visible = false;
            pages.Add(page);
            holder.Controls.Add(page);
        }

        public int PageCount { get { return pages.Count; } }
        public UniversalTheme UsedTheme { get { return theme; } }
        void Show(int page) { for (int i = 0; i < pages.Count; i++) pages[i].Visible = i == page; }

        /// <summary>A theme, "dark", or a page by its number from 1.</summary>
        public void Choose(string what)
        {
            int n, i = Array.IndexOf(UniversalTheme.Names, what);
            if (i >= 0) themes.SelectedIndex = i;
            else if (what == "dark") dark.Checked = true;
            else if (int.TryParse(what, out n) && n >= 1 && n <= pages.Count) places.SelectedIndex = n - 1;
        }

        void Say(string what)
        {
            log.AppendText((log.TextLength == 0 ? "" : Environment.NewLine) + what);
            status.Text = what;
        }

        // ----- pages -----

        static TableLayoutPanel Grid(int columns)
        {
            var t = new TableLayoutPanel { AutoScroll = true, Padding = new Padding(12), ColumnCount = columns, GrowStyle = TableLayoutPanelGrowStyle.AddRows };
            return t;
        }
        /// <summary>Ours on the left, the one of WinForms on the right.</summary>
        static TableLayoutPanel Pairs()
        {
            TableLayoutPanel t = Grid(2);
            t.ColumnStyles.Add(new ColumnStyle(SizeType.Absolute, 400));
            t.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100));
            t.Controls.Add(new UniversalLabel { Text = "Universal UI", TextRole = UniversalTextRole.Title, HeadingLevel = 2, Margin = new Padding(3, 3, 3, 8) });
            t.Controls.Add(new Label { Text = "Windows Forms", AutoSize = true, Margin = new Padding(3, 6, 3, 8) });
            return t;
        }
        static void Pair(TableLayoutPanel t, Control ours, Control native)
        {
            t.Controls.Add(ours);
            t.Controls.Add(native ?? new Label { AutoSize = true });
        }
        static FlowLayoutPanel Row(params Control[] all)
        {
            var f = new FlowLayoutPanel { AutoSize = true, Margin = Padding.Empty };
            f.Controls.AddRange(all);
            return f;
        }

        Control Buttons()
        {
            TableLayoutPanel t = Pairs();
            string[] names = { "&Standard", "&Filled", "To&nal", "Te&xt", "&Elevated", "&Outlined" };
            for (int i = 0; i < names.Length; i++)
            {
                var b = new UniversalButton { Text = names[i], ButtonStyle = (UniversalButtonStyle)i, Width = 130 };
                b.Click += delegate { Say(b.ButtonStyle + " clicked"); };
                var n = new Button { Text = names[i].Replace("&", ""), AutoSize = true };
                n.Click += delegate { Say("Native " + n.Text + " clicked"); };
                Pair(t, b, i == 0 ? n : null);
            }
            var off = new UniversalButton { Text = "Disabled", Enabled = false, Width = 130 };
            Pair(t, off, new Button { Text = "Disabled", Enabled = false, AutoSize = true });
            var icon = new UniversalButton { Text = "With an icon", Icon = UniversalIcon.Save, AutoSize = true };
            icon.Click += delegate { Say("Icon button clicked"); };
            Pair(t, icon, null);
            var star = new UniversalIconButton { Text = "Favourite", Icon = UniversalIcon.Star, Toggle = true };
            star.CheckedChanged += delegate { Say("Favourite: " + star.Checked); };
            var bin = new UniversalIconButton { Text = "Delete", Icon = UniversalIcon.Trash, ButtonStyle = UniversalIconButtonStyle.Tonal };
            bin.Click += delegate { Say("Delete clicked"); };
            Pair(t, Row(star, bin, new UniversalIconButton { Text = "Settings", Icon = UniversalIcon.Gear, ButtonStyle = UniversalIconButtonStyle.Outlined }), null);
            var sizes = new Control[5];
            var icons = new Control[5];
            for (int i = 0; i < 5; i++)
            {
                var size = (UniversalButtonSize)(i + 1);
                var b = new UniversalButton { Text = "Send", ButtonStyle = UniversalButtonStyle.Filled, ButtonSize = size, AutoSize = true };
                b.Click += delegate { Say(b.ButtonSize + " clicked"); };
                var s = new UniversalIconButton { Text = size.ToString(), Icon = UniversalIcon.Star, Toggle = true, Square = true, ButtonStyle = UniversalIconButtonStyle.Tonal, ButtonSize = size };
                s.CheckedChanged += delegate { Say(s.ButtonSize + ": " + s.Checked); };
                sizes[i] = b;
                icons[i] = s;
            }
            Pair(t, Row(sizes), null);
            var split = new UniversalSplitButton { Text = "Send", AccessibleName = "More ways to send", ButtonStyle = UniversalButtonStyle.Filled };
            split.Items.AddRange(new UniversalItem("Send later", UniversalIcon.Clock), new UniversalItem("Save as draft", UniversalIcon.Save));
            split.Click += delegate { Say("Send"); };
            split.ItemClick += (s, e) => Say(e.Item.Text);
            var group = new UniversalButtonGroup { AccessibleName = "Call", MultiSelect = true };
            group.Items.AddRange(new UniversalItem("Mute", UniversalIcon.Mute) { Checked = false }, new UniversalItem("Camera", UniversalIcon.Video) { Checked = true }, new UniversalItem("Messages", UniversalIcon.Chat));
            group.ItemClick += (s, e) => Say(e.Item.Text + (e.Item.Checked == null ? "" : ": " + e.Item.Checked));
            var more = new UniversalFloatingMenuButton { Text = "Make something new", Icon = UniversalIcon.Plus, FabColor = UniversalFabColor.TertiaryContainer };
            more.Items.AddRange(new UniversalItem("Message", UniversalIcon.Chat), new UniversalItem("Folder", UniversalIcon.Folder));
            more.ItemClick += (s, e) => Say(e.Item.Text);
            Pair(t, Row(split, group, more), null);
            Pair(t, Row(icons), null);
            var ask = new UniversalButton { Text = "&Dialog...", Width = 130 };
            ask.Click += delegate { using (var d = new PersonForm(theme)) Say("Dialog: " + d.ShowDialog(this) + " " + d.PersonName); };
            Pair(t, ask, null);
            var fab = new UniversalFloatingButton { Text = "New message", Icon = UniversalIcon.Edit, Extended = true };
            fab.Click += delegate { Say("Floating button clicked"); };
            Pair(t, fab, null);
            return t;
        }

        Control Choices()
        {
            TableLayoutPanel t = Pairs();
            var check = new UniversalCheckBox { Text = "&Check box", Checked = true, AutoSize = true };
            check.CheckedChanged += delegate { Say("Check box: " + check.Checked); };
            var native = new CheckBox { Text = "Check box", Checked = true, AutoSize = true };
            native.CheckedChanged += delegate { Say("Native check box: " + native.Checked); };
            Pair(t, check, native);
            Pair(t, new UniversalCheckBox { Text = "Partly on", CheckState = CheckState.Indeterminate, AutoSize = true }, new CheckBox { Text = "Partly on", ThreeState = true, CheckState = CheckState.Indeterminate, AutoSize = true });
            var on = new UniversalSwitch { Text = "S&witch", AutoSize = true };
            on.CheckedChanged += delegate { Say("Switch: " + on.Checked); };
            Pair(t, on, null);
            var radio = new UniversalRadioGroup { AccessibleName = "Size", AutoSize = true };
            radio.Items.AddRange("Small", "Medium", "Large");
            radio.SelectedIndex = 1;
            radio.SelectedIndexChanged += delegate { Say("Size: " + radio.SelectedItem); };
            Pair(t, radio, Row(new RadioButton { Text = "Small", AutoSize = true }, new RadioButton { Text = "Medium", Checked = true, AutoSize = true }, new RadioButton { Text = "Large", AutoSize = true }));
            var slider = new UniversalSlider { Value = 40, Width = 260, AccessibleName = "Volume" };
            slider.ValueChanged += delegate { Say("Slider: " + slider.Value); };
            Pair(t, slider, new TrackBar { Maximum = 100, Value = 40, Width = 260, TickStyle = TickStyle.None });
            var view = new UniversalSegmentedButton { AccessibleName = "View", Width = 260 };
            view.Items.AddRange("Day", "Week", "Month");
            view.SelectedIndex = 1;
            view.SelectedIndexChanged += delegate { Say("Segment: " + view.SelectedItem); };
            Pair(t, view, null);
            var filter = new UniversalChip { Text = "Filter", Filter = true, Checked = true };
            filter.CheckedChanged += delegate { Say("Chip: " + filter.Checked); };
            var tag = new UniversalChip { Text = "Removable", Removable = true };
            tag.Removed += delegate { Say("Chip removed"); tag.Dispose(); };
            Pair(t, Row(filter, tag, new UniversalChip { Text = "Action", Icon = UniversalIcon.Plus }), null);
            return t;
        }

        Control Texts()
        {
            TableLayoutPanel t = Pairs();
            var name = new UniversalTextBox { Label = "Name", PlaceholderText = "First and last", Width = 260 };
            name.TextChanged += delegate { Say("Name: " + name.Text); };
            var native = new TextBox { Width = 260 };
            native.TextChanged += delegate { Say("Native: " + native.Text); };
            Pair(t, name, native);
            var mail = new UniversalTextBox { Label = "E-mail", HelperText = "We send nothing", Width = 260 };
            mail.TextChanged += delegate { mail.ErrorText = mail.Text == "" || mail.Text.Contains("@") ? "" : "There is no @ in it"; };
            Pair(t, mail, null);
            Pair(t, new UniversalTextBox { Label = "Password", UseSystemPasswordChar = true, Text = "secret", Width = 260 }, new TextBox { UseSystemPasswordChar = true, Text = "secret", Width = 260 });
            Pair(t, new UniversalTextBox { AccessibleName = "Read only", ReadOnly = true, Text = "Read only", Width = 260 }, new TextBox { ReadOnly = true, Text = "Read only", Width = 260 });
            var search = new UniversalSearchBox { PlaceholderText = "Search", Width = 260 };
            search.Search += delegate { Say("Search: " + search.Text); };
            Pair(t, search, null);
            var number = new UniversalNumberBox { Label = "Copies", Minimum = 1, Maximum = 99, Value = 2, Width = 120 };
            number.ValueChanged += delegate { Say("Copies: " + number.Value); };
            Pair(t, number, new NumericUpDown { Minimum = 1, Maximum = 99, Value = 2 });
            var city = new UniversalSelect { Label = "City", PlaceholderText = "Choose one", Width = 260 };
            city.Items.AddRange(Cities);
            city.SelectedIndexChanged += delegate { Say("City: " + city.Text); };
            var combo = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Width = 260 };
            combo.Items.AddRange(Cities);
            Pair(t, city, combo);
            var typed = new UniversalComboBox { Label = "City, with typing", Width = 260 };
            typed.Items.AddRange(Cities);
            typed.TextChanged += delegate { Say("Combo box: " + typed.Text); };
            var editable = new ComboBox { Width = 260 };
            editable.Items.AddRange(Cities);
            Pair(t, typed, editable);
            Pair(t, new UniversalTextArea { Label = "Notes", Text = "Several lines\r\nof text.", Size = new Size(260, 110) }, new TextBox { Multiline = true, Text = "Several lines\r\nof text.", Size = new Size(260, 80) });
            var chips = new UniversalChipBox { Label = "To", Chips = new[] { "Ana", "Bruno" }, Width = 260 };
            chips.ChipsChanged += delegate { Say("Chips: " + string.Join(", ", chips.Chips)); };
            Pair(t, chips, null);
            return t;
        }

        Control Lists()
        {
            TableLayoutPanel t = Pairs();
            var mail = new UniversalListBox { AccessibleName = "Messages", Separators = true, Size = new Size(340, 190) };
            mail.Items.Add(new UniversalItem("Ana Lima", UniversalIcon.Inbox) { Trailing = "09:12", Detail = "The numbers for March", Strong = true });
            mail.Items.Add(new UniversalItem("Bruno Reis", UniversalIcon.Inbox) { Trailing = "Monday", Detail = "Lunch on Friday?" });
            mail.Items.Add(new UniversalItem("Clara Dias", UniversalIcon.Inbox) { Trailing = "12 May", Detail = "Photos of the trip" });
            mail.SelectedIndexChanged += delegate { Say("Message: " + mail.SelectedItem); };
            mail.ItemActivate += delegate { Say("Opened: " + mail.SelectedItem); };
            var small = new ListBox { Size = new Size(260, 190) };
            small.Items.AddRange(new object[] { "Ana Lima", "Bruno Reis", "Clara Dias" });
            var people = new UniversalListBox { AccessibleName = "People", RowSurfaces = true, RowMark = UniversalRowMark.CheckBox, Size = new Size(340, 250) };
            foreach (string[] p in new[] { new[] { "Ana Lima", "Design" }, new[] { "Bruno Reis", "Finance" }, new[] { "Clara Dias", "Travel" } })
                people.Items.Add(new UniversalItem(p[0]) { Overline = p[1], Person = p[0], ActionIcon = UniversalIcon.More, ActionText = "More about " + p[0] });
            people.ItemAction += (s, e) => Say("More about " + e.Item.Text);
            people.SelectedIndexChanged += delegate { Say(people.SelectedIndices.Length + " people"); };
            var places = new UniversalChipSet { AccessibleName = "Kind of place", SelectionRequired = true, Size = new Size(420, 90) };
            places.Items.AddRange("Any", "Restaurant", "Bar", "Museum", "Park");
            places.SelectedIndex = 0;
            places.SelectedIndexChanged += delegate { Say("Place: " + places.SelectedItem); };
            Pair(t, people, null);
            Pair(t, places, null);
            Pair(t, mail, small);
            var many = new UniversalListBox { AccessibleName = "Long list", MultiSelect = true, Size = new Size(340, 220) };
            var rows = new string[10000];
            for (int i = 0; i < rows.Length; i++) rows[i] = "Row " + (i + 1);
            many.Items.AddRange(rows);
            many.SelectedIndexChanged += delegate { Say(many.SelectedIndices.Length + " rows chosen"); };
            var native = new ListBox { SelectionMode = SelectionMode.MultiExtended, Size = new Size(260, 220) };
            native.Items.AddRange(rows);
            Pair(t, many, native);
            return t;
        }

        Control Tables()
        {
            var t = new TableLayoutPanel { Padding = new Padding(12), ColumnCount = 2, RowCount = 1 };
            t.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 65));
            t.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 35));
            t.RowStyles.Add(new RowStyle(SizeType.Percent, 100));
            var files = new UniversalTable { AccessibleName = "Files", MultiSelect = true, Dock = DockStyle.Fill };
            files.Columns.Add("Name", 180);
            files.Columns.Add("Type", 110);
            files.Columns.Add("Size", 90, HorizontalAlignment.Right);
            string[] kinds = { "Spreadsheet", "Document", "Picture", "Text" };
            for (int i = 0; i < 500; i++) files.Rows.Add("File " + (i * 37 % 500 + 1).ToString("000"), kinds[i % 4], (i * 7919 % 900 + 3) + " KB");
            files.SelectionChanged += delegate { Say(files.SelectedIndices.Length + " files, first: " + (files.SelectedIndex < 0 ? "none" : files.Rows[files.SelectedIndex][0])); };
            files.Sorted += delegate { Say("Sorted by " + files.Columns[files.SortColumn] + (files.SortAscending ? "" : ", descending")); };
            files.RowActivate += delegate { Say("Opened: " + files.Rows[files.SelectedIndex][0]); };
            t.Controls.Add(files);
            var tree = new UniversalTreeView { AccessibleName = "Folders", Dock = DockStyle.Fill };
            tree.Nodes.Add(new UniversalItem("Documents", new UniversalItem("Work", new UniversalItem("2025"), new UniversalItem("2026")) { Icon = UniversalIcon.Folder, Expanded = true }, new UniversalItem("Personal", UniversalIcon.Folder)) { Icon = UniversalIcon.Folder, Expanded = true });
            tree.Nodes.Add(new UniversalItem("Pictures", new UniversalItem("Holiday"), new UniversalItem("Garden")) { Icon = UniversalIcon.Folder });
            tree.AfterSelect += (s, e) => Say("Folder: " + e.Item);
            tree.AfterExpand += (s, e) => Say("Expanded: " + e.Item);
            tree.AfterCollapse += (s, e) => Say("Collapsed: " + e.Item);
            t.Controls.Add(tree);
            return t;
        }

        Control Dates()
        {
            TableLayoutPanel t = Pairs();
            var due = new UniversalDatePicker { Label = "Due date", Value = DateTime.Today.AddDays(3), Width = 200 };
            due.ValueChanged += delegate { Say("Due: " + (due.Value == null ? "none" : due.Value.Value.ToShortDateString())); };
            Pair(t, due, new DateTimePicker { Width = 200, Format = DateTimePickerFormat.Short });
            var calendar = new UniversalCalendar { SelectedDate = DateTime.Today };
            calendar.DateSelected += delegate { Say("Day: " + calendar.SelectedDate.Value.ToShortDateString()); };
            Pair(t, calendar, new MonthCalendar());
            var bar = new UniversalProgressBar { Value = 60, Width = 260, AccessibleName = "Copying" };
            Pair(t, bar, new ProgressBar { Value = 60, Width = 260 });
            var busy = new UniversalProgressBar { Busy = true, Width = 260, AccessibleName = "Working" };
            Pair(t, busy, new ProgressBar { Style = ProgressBarStyle.Marquee, Width = 260 });
            var more = new UniversalButton { Text = "&More", Width = 100 };
            more.Click += delegate { bar.Value = (bar.Value + 10) % 101; Say("Progress: " + bar.Value); };
            Pair(t, Row(more, new UniversalProgressBar { Ring = true, Value = 70, Size = new Size(40, 40), AutoSize = true, AccessibleName = "Ring" }, new UniversalLoadingIndicator { AccessibleName = "Loading" }, new UniversalBadge { Text = "12", AccessibleName = "{} unread messages" }, new UniversalAvatar { Text = "Ana Lima" }), null);
            Pair(t, new UniversalDivider { Width = 360 }, null);
            return t;
        }

        Control Containers()
        {
            var t = Grid(2);
            t.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 50));
            t.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 50));
            var group = new UniversalGroupBox { Text = "Group with native controls", Size = new Size(340, 170) };
            Fill(group);
            t.Controls.Add(group);
            var native = new GroupBox { Text = "Native group", Size = new Size(300, 170) };
            var inside = new UniversalSwitch { Text = "Ours, inside a native one", AutoSize = true, Location = new Point(16, 32) };
            inside.CheckedChanged += delegate { Say("Switch inside: " + inside.Checked); };
            native.Controls.Add(inside);
            t.Controls.Add(native);
            foreach (UniversalCardStyle style in new[] { UniversalCardStyle.Filled, UniversalCardStyle.Elevated })
            {
                var card = new UniversalCard { CardStyle = style, Size = new Size(340, 170), AccessibleName = style + " card" };
                Fill(card);
                t.Controls.Add(card);
            }
            var expander = new UniversalExpander { Text = "Expander", Size = new Size(340, 200) };
            Fill(expander);
            expander.ExpandedChanged += delegate { Say("Expanded: " + expander.Expanded); };
            t.Controls.Add(expander);
            var tabs = new UniversalTabControl { AccessibleName = "Options", Size = new Size(340, 200) };
            foreach (string name in new[] { "General", "Advanced", "About" })
            {
                UniversalTabPage page = tabs.AddPage(name);
                page.Controls.Add(new Label { Text = "A native label on " + name, AutoSize = true, Location = new Point(12, 12) });
                page.Controls.Add(new UniversalTextBox { AccessibleName = "Field of " + name, Location = new Point(12, 40), Width = 200 });
            }
            tabs.SelectedIndexChanged += delegate { Say("Tab: " + tabs.SelectedTab.Text); };
            t.Controls.Add(tabs);
            return t;
        }

        /// <summary>Ordinary controls, placed by the layout of WinForms.</summary>
        void Fill(Control container)
        {
            var f = new TableLayoutPanel { Dock = DockStyle.Fill, ColumnCount = 2, BackColor = Color.Transparent };
            f.Controls.Add(new Label { Text = "Native label", AutoSize = true, Anchor = AnchorStyles.Left });
            f.Controls.Add(new TextBox { Text = "Native text box", Width = 150 });
            f.Controls.Add(new CheckBox { Text = "Native check", AutoSize = true });
            var b = new UniversalButton { Text = "Ours", Width = 90 };
            b.Click += delegate { Say("Button in " + container.GetType().Name); };
            f.Controls.Add(b);
            container.Controls.Add(f);
        }

        Control Bars()
        {
            var page = new Panel();
            var column = new FlowLayoutPanel { Dock = DockStyle.Fill, FlowDirection = FlowDirection.TopDown, WrapContents = false, Padding = new Padding(12), AutoScroll = true };
            var menu = new UniversalMenuBar { AccessibleName = "Menu" };
            menu.Items.Add(new UniversalItem("File", new UniversalItem("New", UniversalIcon.Plus) { Trailing = "Ctrl+N" }, new UniversalItem("Open...", UniversalIcon.Folder) { Trailing = "Ctrl+O" }, new UniversalItem { Separator = true }, new UniversalItem("Send to", new UniversalItem("Printer"), new UniversalItem("Phone"))));
            menu.Items.Add(new UniversalItem("View", new UniversalItem("Status bar") { Checked = true }, new UniversalItem("Full screen") { Enabled = false }));
            menu.ItemClick += (s, e) => Say("Menu: " + e.Item);
            var tools = new UniversalToolBar { AccessibleName = "Tools", Width = 420 };
            tools.Items.AddRange(new UniversalItem("New", UniversalIcon.Plus), new UniversalItem("Save", UniversalIcon.Save), new UniversalItem { Separator = true }, new UniversalItem("Undo", UniversalIcon.Undo), new UniversalItem("Redo", UniversalIcon.Redo) { Enabled = false }, new UniversalItem { Separator = true }, new UniversalItem("Pin", UniversalIcon.Star) { Checked = false, ShowText = true });
            tools.ItemClick += (s, e) => Say("Tool: " + e.Item + (e.Item.Checked == null ? "" : " " + e.Item.Checked));
            var path = new UniversalBreadcrumb { AccessibleName = "Path", Width = 420 };
            path.Items.AddRange("Computer", "Documents", "Work");
            path.ItemClick += (s, e) => Say("Path: " + e.Item);
            var button = new UniversalMenuButton { Text = "Menu button", Width = 160 };
            button.Items.AddRange(new UniversalItem("Cut", UniversalIcon.Cut) { Trailing = "Ctrl+X" }, new UniversalItem("Copy", UniversalIcon.Copy) { Trailing = "Ctrl+C" }, new UniversalItem { Separator = true }, new UniversalItem("Dialog..."));
            button.ItemClick += (s, e) =>
            {
                Say("Menu button: " + e.Item);
                if (e.Item.Text == "Dialog...") using (var d = new PersonForm(theme)) Say("Dialog: " + d.ShowDialog(this) + " " + d.PersonName);
            };
            var overflow = new UniversalMenuButton { Text = "More", Overflow = true, AutoSize = true };
            overflow.Items.AddRange("One", "Two", "Three");
            overflow.ItemClick += (s, e) => Say("More: " + e.Item);
            column.Controls.AddRange(new Control[] { tools, path, Row(button, overflow) });
            page.Controls.Add(column);
            page.Controls.Add(menu);
            return page;
        }
    }

    /// <summary>A dialog of WinForms with our controls: Enter presses the default button and Escape the other one.</summary>
    public class PersonForm : Form
    {
        readonly UniversalTextBox name = new UniversalTextBox { Label = "Name", Text = "Ana Lima" };
        public string PersonName { get { return name.Text; } }
        public PersonForm(UniversalTheme from)
        {
            Text = "Edit the person";
            AutoScaleDimensions = new SizeF(96, 96);
            AutoScaleMode = AutoScaleMode.Dpi;
            FormBorderStyle = FormBorderStyle.FixedDialog;
            StartPosition = FormStartPosition.CenterParent;
            MaximizeBox = MinimizeBox = ShowInTaskbar = false;
            ClientSize = new Size(340, 250);
            var own = new UniversalTheme { Theme = from.Theme, Dark = from.Dark, Accent = from.Accent, ContainerControl = this };
            var t = new TableLayoutPanel { Dock = DockStyle.Fill, Padding = new Padding(12), ColumnCount = 1 };
            name.Width = 300;
            var city = new UniversalSelect { Label = "City", Width = 300 };
            city.Items.AddRange("Curitiba", "Salvador");
            city.SelectedIndex = 0;
            var ok = new UniversalButton { Text = "&Save", ButtonStyle = UniversalButtonStyle.Filled, DialogResult = DialogResult.OK };
            var cancel = new UniversalButton { Text = "Cancel", DialogResult = DialogResult.Cancel };
            var buttons = new FlowLayoutPanel { AutoSize = true, Anchor = AnchorStyles.Right };
            buttons.Controls.AddRange(new Control[] { ok, cancel });
            t.Controls.AddRange(new Control[] { name, city, buttons });
            Controls.Add(t);
            AcceptButton = ok;
            CancelButton = cancel;
            Disposed += delegate { own.Dispose(); };
        }
    }
}
