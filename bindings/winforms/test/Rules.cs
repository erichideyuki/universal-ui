// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.ComponentModel.Design;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Windows.Forms;

namespace UniversalUI.WinForms.Test
{
    // Where a program expects what the controls of WinForms do. The same steps run on one of them when there is one.
    static partial class Program
    {
        static void ClickFocus()
        {
            foreach (Func<Control> make in new Func<Control>[] {
                () => new Button { Text = "Native" }, () => new UniversalButton { Text = "Ours" }, () => new UniversalTextBox(), () => new UniversalCheckBox { Text = "Check" },
                () => new UniversalSlider(), () => new UniversalTabControl(), () => Filled(new UniversalListBox()), () => Filled(new UniversalSelect()) })
            {
                Control c = make();
                var field = new TextBox();
                int left = 0;
                field.Leave += delegate { left++; };
                using (Far form = With(field, c))
                {
                    field.Focus();
                    Click(c, 10, 15);
                    string what = c.GetType().Name + ": ";
                    Check(c.Focused, what + "a click brings the focus");
                    Same(form.ActiveControl, c, what + "ActiveControl");
                    Same(left, 1, what + "Leave of the field");
                }
            }
            // a command is for the control with the focus
            var strip = new ToolStrip { Dock = DockStyle.None };
            strip.Items.Add("Cut");
            var tools = new UniversalToolBar { Width = 200 };
            tools.Items.Add(new UniversalItem("Cut") { ShowText = true });
            var menu = new UniversalMenuBar { Dock = DockStyle.None, Width = 200 };
            menu.Items.Add(new UniversalItem("Edit", Item("Cut")));
            var text = new TextBox();
            int cuts = 0;
            tools.ItemClick += delegate { cuts++; };
            using (With(text, strip, tools, menu))
            {
                text.Focus();
                foreach (Control c in new Control[] { strip, tools, menu })
                {
                    Click(c, 15, c.Height / 2);
                    Check(text.Focused, c.GetType().Name + ": the focus stays in the field");
                }
                Same(cuts, 1, "and the command is given");
            }
        }
        static T Filled<T>(T c) where T : UniversalItemsControl { c.Items.AddRange("a", "b", "c"); return c; }

        static void Commits()
        {
            var number = new UniversalNumberBox { Value = 5 };
            var native = new NumericUpDown { Value = 5 };
            var date = new UniversalDatePicker();
            var ok = new UniversalButton { Text = "OK" };
            int events = 0;
            number.ValueChanged += delegate { events++; };
            string read = "";
            ok.Click += delegate { read = number.Value + " " + native.Value + " " + (date.Value == null ? "none" : date.Value.Value.ToString("yyyy-MM-dd")); };
            using (Far form = With(number, native, date, ok))
            {
                form.AcceptButton = ok;
                number.Focus();
                SelectAllAndType(number, "42");
                Dialog(number, Keys.Enter);
                Same(read, "42 5 none", "Enter takes a number before the default button");
                Same(events, 1, "ValueChanged");
                native.Focus();
                native.Controls[1].Text = "42";
                Dialog(native.Controls[1], Keys.Enter);
                Same(read, "42 42 none", "as in NumericUpDown");
                Click(date, 20, date.Height / 2);
                Type(date, new DateTime(2026, 2, 5).ToString("d"));
                Dialog(date, Keys.Enter);
                Same(read, "42 42 2026-02-05", "a date too");
                Click(number, 20, number.Height / 2);
                SelectAllAndType(number, "7");
                Click(ok, ok.Width / 2, ok.Height / 2);
                Same(read, "7 42 2026-02-05", "and a click on the button");
            }
        }
        static void SelectAllAndType(UniversalNumberBox c, string text)
        {
            // End is the largest value
            for (int i = 0; i < 4; i++) { Key(c, Keys.Back); Key(c, Keys.Delete); }
            Type(c, text);
        }

        static void Validation()
        {
            foreach (bool inside in new[] { false, true })
            foreach (AutoValidate mode in new[] { AutoValidate.EnablePreventFocusChange, AutoValidate.EnableAllowFocusChange, AutoValidate.Disable })
            foreach (bool causes in new[] { true, false })
            {
                var got = new List<string>();
                foreach (Control button in new Control[] { new Button { Text = "&Ok" }, new UniversalButton { Text = "&Ok" } })
                {
                    int clicks = 0, asked = 0;
                    var field = new TextBox();
                    field.Validating += (s, e) => { asked++; e.Cancel = true; };
                    button.Click += delegate { clicks++; };
                    button.CausesValidation = causes;
                    var box = new UserControl { Size = new Size(200, 40) };
                    if (inside) box.Controls.Add(field);
                    using (Far form = With(inside ? (Control)box : field, button))
                    {
                        form.AcceptButton = (IButtonControl)button;
                        var steps = new Dictionary<string, Action> { { "enter", () => Dialog(field, Keys.Enter) }, { "mnemonic", () => Mnemonic(form, 'o') }, { "PerformClick", ((IButtonControl)button).PerformClick } };
                        // a Button only takes a click where the system finds it, which out of the screen is not sure: this is
                        // what it did when it was found (2026-12-23)
                        if (button is UniversalButton) steps.Add("mouse", () => Click(button, 20, 15));
                        string all = "";
                        foreach (var step in steps)
                        {
                            form.AutoValidate = AutoValidate.Disable;
                            field.Focus();
                            form.AutoValidate = mode;
                            clicks = asked = 0;
                            step.Value();
                            Pump(5);
                            all += step.Key + " " + clicks + "/" + asked + "; ";
                        }
                        if (!(button is UniversalButton)) all += "mouse " + (causes && mode == AutoValidate.EnablePreventFocusChange ? 0 : 1) + "/" + (causes && mode != AutoValidate.Disable ? 1 : 0) + "; ";
                        got.Add(all);
                        form.AutoValidate = AutoValidate.Disable;
                    }
                }
                Same(got[1], got[0], "clicks/validations as in Button, " + mode + ", CausesValidation " + causes + (inside ? ", field in a UserControl" : ""));
            }
        }

        static void Designing()
        {
            using (var surface = new DesignSurface(typeof(Form)))
            {
                var host = (IDesignerHost)surface.GetService(typeof(IDesignerHost));
                foreach (Type t in typeof(UniversalControl).Assembly.GetTypes().Where(t => t.IsPublic && !t.IsAbstract && typeof(Control).IsAssignableFrom(t)))
                {
                    var c = (Control)host.CreateComponent(t);
                    IDesigner d = host.GetDesigner(c);
                    Check(d != null, t.Name + " has a designer");
                    if (c is UniversalContainer) Check(d != null && d.GetType().GetMethod("CanParent", new[] { typeof(Control) }) != null, t.Name + " takes controls in the designer");
                }
            }
            // what the designer writes for one just dropped has to run
            var tabs = new UniversalTabControl();
            Same(Written(tabs, "SelectedIndex"), false, "SelectedIndex without pages is not written");
            tabs.SelectedIndex = -1;
            tabs.AddPage("a");
            tabs.AddPage("b");
            Same(Written(tabs, "SelectedIndex"), false, "nor that of the first page");
            tabs.SelectedIndex = 1;
            Same(Written(tabs, "SelectedIndex"), true, "that of another is");
            // closed in the designer: written and read back
            var drawn = new UniversalExpander { Size = new Size(210, 170) };
            Same(Written(drawn, "ExpandedHeight"), false, "ExpandedHeight of an open one is its Size");
            drawn.Expanded = false;
            Same(Written(drawn, "ExpandedHeight"), true, "that of a closed one is written");
            var again = new UniversalExpander { Expanded = false, ExpandedHeight = drawn.ExpandedHeight, Size = drawn.Size };
            Same(again.Height, drawn.Height, "it starts closed");
            again.Expanded = true;
            Same(again.Height, 170, "and opens as high as in the designer");
        }
        static bool Written(object o, string property) { return TypeDescriptor.GetProperties(o)[property].ShouldSerializeValue(o); }

        static void Expanding()
        {
            foreach (bool early in new[] { true, false })
            {
                string when = early ? "closed before it shows: " : "closed after: ";
                var expander = new UniversalExpander { Text = "More" };
                Label seen = new Label(), secret = new Label { Visible = false };
                expander.Controls.Add(seen);
                expander.Controls.Add(secret);
                if (early) expander.Expanded = false;
                expander.Size = new Size(200, 180);
                using (With(expander))
                {
                    expander.Expanded = false;
                    Pump(5);
                    Check(expander.Height < 80, when + "as high as the title: " + expander.Height);
                    Check(!seen.Visible, when + "the content is hidden");
                    var late = new Label();
                    expander.Controls.Add(late);
                    Check(!late.Visible, when + "what is added too");
                    expander.Expanded = true;
                    Pump(5);
                    Same(expander.Height, 180, when + "the height when it opens");
                    Check(seen.Visible && late.Visible, when + "the content shows");
                    Check(!secret.Visible, when + "but not what the program hid");
                    expander.Expanded = false;
                    expander.Height = 120;
                    Check(expander.Height < 80, when + "a height given to a closed one waits");
                    int title = expander.Height;
                    expander.Theme = "w9x";
                    Check(expander.Height != title, when + "the title follows the theme");
                    expander.Theme = "";
                    Same(expander.Height, title, when + "and comes back");
                    expander.Expanded = true;
                    Same(expander.Height, 120, when + "and it opens with that one");
                    expander.Expanded = false;
                    expander.Scale(new SizeF(2, 2));
                    expander.Expanded = true;
                    Same(expander.Height, 240, when + "scaled while closed");
                    expander.Expanded = false;
                    expander.Controls.Remove(seen);
                    Check(seen.Visible, when + "taken out of a closed one, it is itself again");
                }
            }
        }

        static void Pages()
        {
            foreach (bool shown in new[] { false, true })
            {
                string when = shown ? "shown: " : "before it shows: ";
                var native = new TabControl();
                var ours = new UniversalTabControl();
                foreach (string s in new[] { "a", "b", "c", "d" }) { native.TabPages.Add(s); ours.AddPage(s); }
                var log = new List<string>();
                ours.SelectedIndexChanged += delegate { log.Add(ours.SelectedIndex + (ours.SelectedTab == null ? "" : ours.SelectedTab.Text)); };
                Far form = shown ? With(native, ours) : null;
                native.SelectedIndex = ours.SelectedIndex = 3;
                log.Clear();
                native.TabPages.RemoveAt(3);
                ours.Controls.RemoveAt(3);
                Same(ours.SelectedIndex, native.SelectedIndex, when + "the last page goes while it is chosen");
                Same(string.Join(",", log), "0a", when + "one event");
                Same(ours.SelectedTab, ours.TabPages[0], when + "SelectedTab");
                Check(!shown || ours.TabPages[0].Visible && !ours.TabPages[1].Visible, when + "that page shows");
                ours.SelectedIndex = 2;
                log.Clear();
                ours.Controls.RemoveAt(0);
                Same(ours.SelectedIndex + ours.SelectedTab.Text, "1c", when + "one before it goes");
                Same(log.Count, 0, when + "without an event");
                ours.Controls.Clear();
                Same(ours.SelectedIndex, -1, when + "no pages");
                Same(ours.SelectedTab, null, when + "SelectedTab of none");
                bool refused = false;
                ours.AddPage("x");
                try { ours.SelectedIndex = 1; } catch (ArgumentOutOfRangeException) { refused = true; }
                Check(refused && ours.SelectedIndex == 0, when + "and again one");
                if (form != null) form.Dispose();
            }
        }

        static void TabFrame()
        {
            var tabs = new UniversalTabControl { Size = new Size(200, 120) };
            tabs.AddPage("One");
            using (With(tabs))
                foreach (string theme in UniversalTheme.Names)
                {
                    tabs.Theme = theme;
                    Pump(5);
                    Rectangle page = tabs.TabPages[0].Bounds;
                    // without a frame there is nothing to be covered
                    bool bare = theme.StartsWith("material") || theme == "ios";
                    Check(page.Left >= (theme == "w9x" ? 5 : bare ? 3 : 4) && page.Right <= 200 - (theme == "w9x" ? 5 : bare ? 3 : 4), theme + ": the page is inside the frame: " + page);
                    if (bare) continue;
                    using (Bitmap b = Picture(tabs))
                    {
                        int y = (page.Top + page.Bottom) / 2, x = page.Left + page.Width / 2;
                        int fill = b.GetPixel(x, y).ToArgb();
                        Check(b.GetPixel(196, y).ToArgb() != fill, theme + ": the line at the right");
                        Check(b.GetPixel(x, 116).ToArgb() != fill, theme + ": the line at the foot");
                    }
                }
        }

        static void Removing()
        {
            foreach (bool shown in new[] { false, true })
            {
                foreach (UniversalItemsControl c in new UniversalItemsControl[] { Filled(new UniversalSelect()), Filled(new UniversalListBox()), Filled(new UniversalRadioGroup()), Filled(new UniversalComboBox()), Filled(new UniversalSegmentedButton()), Filled(new UniversalSideBar()) })
                {
                    string when = c.GetType().Name + (shown ? ": " : " before it shows: ");
                    int events = 0;
                    c.SelectedIndex = 2;
                    c.SelectedIndexChanged += delegate { events++; };
                    Far form = shown ? With(c) : null;
                    c.Items.RemoveAt(0);
                    Same(c.SelectedIndex, 1, when + "one before the chosen one goes");
                    c.Items.Insert(0, "z");
                    c.Items.Insert(1, "y");
                    Same(c.SelectedIndex, 3, when + "two come");
                    Same(events, 0, when + "no event: it is the same item");
                    c.Items[3] = "new";
                    Same(c.SelectedIndex, 3, when + "another item in its place");
                    c.Items.BeginUpdate();
                    c.Items.RemoveAt(0);
                    c.Items.Add("w");
                    c.Items.EndUpdate();
                    Same(c.SelectedIndex, 2, when + "many changes at once");
                    Same(events, 0, when + "still no event");
                    c.Items.RemoveAt(2);
                    Same(events, 1, when + "an event when the chosen one goes");
                    Same(c.SelectedIndex, -1, when + "nothing is chosen");
                    c.SelectedIndex = 1;
                    c.Items.Clear();
                    Same(c.SelectedIndex, -1, when + "Clear");
                    Same(events, 3, when + "and its event");
                    if (form != null) form.Dispose();
                    Same(c.SelectedIndex, -1, when + "after Dispose");
                }
                string at = shown ? "" : "before it shows: ";
                var many = Filled(new UniversalListBox { MultiSelect = true });
                many.SelectedIndices = new[] { 0, 2 };
                var table = new UniversalTable();
                table.Columns.Add("Name", 100);
                foreach (string s in new[] { "", "b", "c" }) table.Rows.Add(s);
                var tree = new UniversalTreeView();
                UniversalItem leaf = Item("leaf"), top = new UniversalItem("top", Item("first"), leaf) { Expanded = true };
                tree.Nodes.Add("gone");
                tree.Nodes.Add(top);
                using (Far form = shown ? With(many, table, tree) : null)
                {
                    many.Items.RemoveAt(1);
                    Same(string.Join(",", many.SelectedIndices), "0,1", at + "two chosen");
                    many.Items.RemoveAt(0);
                    Same(string.Join(",", many.SelectedIndices), "0", at + "one of them goes");
                    table.SelectedIndex = 2;
                    Same(table.SelectedIndex, 2, at + "a table whose first cell is empty");
                    table.Rows.RemoveAt(0);
                    Same(table.SelectedIndex, 1, at + "a row before the chosen one goes");
                    table.Rows[1] = new[] { "other" };
                    Same(table.SelectedIndex, 1, at + "other cells in the same row");
                    table.Rows.Clear();
                    Same(table.SelectedIndex, -1, at + "no rows");
                    table.Rows.Add("");
                    table.SelectedIndex = 0;
                    Same(table.SelectedIndex, 0, at + "only one row, and empty");
                    tree.SelectedNode = leaf;
                    int told = 0;
                    tree.AfterSelect += delegate { told++; };
                    tree.Nodes.RemoveAt(0);
                    Same(tree.SelectedNode, leaf, at + "a node before it goes");
                    top.Items.RemoveAt(0);
                    Same(tree.SelectedNode, leaf, at + "and one beside it");
                    Same(told, 0, at + "without AfterSelect");
                    tree.Nodes.Remove(top);
                    Same(tree.SelectedNode, null, at + "what it was in goes");
                    Same(told, 1, at + "AfterSelect");
                }
            }
            // many changes, one writing of the items
            var big = new UniversalListBox();
            big.Items.AddRange(Enumerable.Range(0, 5000).Select(i => "Row " + i).ToArray());
            using (With(big))
            {
                big.SelectedIndex = 4999;
                var w = System.Diagnostics.Stopwatch.StartNew();
                for (int i = 0; i < 4999; i++) big.Items.RemoveAt(0);
                Same(big.SelectedIndex, 0, "after 4999 went");
                Check(w.ElapsedMilliseconds < 3000, "in " + w.ElapsedMilliseconds + " ms");
            }
        }

        static void Combo()
        {
            foreach (bool shown in new[] { false, true })
            {
                string when = shown ? "shown: " : "before it shows: ";
                var native = new ComboBox();
                native.Items.AddRange(new object[] { "a", "b", "c" });
                UniversalComboBox ours = Filled(new UniversalComboBox());
                var log = new List<string>();
                native.TextChanged += delegate { log.Add("text " + native.Text); };
                native.SelectedIndexChanged += delegate { log.Add("index " + native.SelectedIndex); };
                ours.TextChanged += delegate { log.Add("text " + ours.Text); };
                ours.SelectedIndexChanged += delegate { log.Add("index " + ours.SelectedIndex); };
                Far form = shown ? With(native, ours) : null;
                Action<string, Action, Action> both = (what, one, other) =>
                {
                    log.Clear();
                    one();
                    // a native one with a window tells of the same text twice
                    string wanted = string.Join(";", log.Distinct()) + " = " + native.SelectedIndex + native.Text;
                    log.Clear();
                    other();
                    Same(string.Join(";", log) + " = " + ours.SelectedIndex + ours.Text, wanted, when + what);
                };
                both("an item by its index", () => native.SelectedIndex = 1, () => ours.SelectedIndex = 1);
                both("an item by its text", () => native.Text = "a", () => ours.Text = "a");
                both("nothing", () => native.SelectedIndex = -1, () => ours.SelectedIndex = -1);
                ours.SelectedIndex = 1;
                log.Clear();
                ours.Text = "free";
                Same(string.Join(";", log) + ours.Text, "text free;index -1free", when + "a text that is no item");
                if (form != null) form.Dispose();
            }
        }

        static void WithoutLibrary()
        {
            // as when the DLL is not found
            FieldInfo there = typeof(Native).GetField("available", BindingFlags.Static | BindingFlags.NonPublic);
            there.SetValue(null, false);
            try
            {
                using (var theme = new UniversalTheme { Theme = "material", Dark = true })
                {
                    Same(theme.Theme, "material", "without uui.dll a form with a theme opens");
                    UniversalTheme.HasDark("w9x");
                    Same(UniversalTheme.DisplayName("w9x"), "w9x", "a name that is not known");
                    using (var form = new Far())
                    {
                        theme.ContainerControl = form;
                        foreach (Type t in typeof(UniversalControl).Assembly.GetTypes().Where(t => t.IsPublic && !t.IsAbstract && typeof(UniversalControl).IsAssignableFrom(t))) form.Controls.Add((Control)Activator.CreateInstance(t));
                        form.Show();
                        Pump(5);
                    }
                }
            }
            finally { there.SetValue(null, true); }
        }

        static void Shipping()
        {
            string folder = Path.GetDirectoryName(typeof(UniversalControl).Assembly.Location);
            string notices = Path.Combine(folder, "UniversalUI.THIRD-PARTY-NOTICES.txt"), licence = Path.Combine(folder, "UniversalUI.LICENSE.txt");
            Check(File.Exists(licence) && File.ReadAllText(licence).Contains("Mozilla Public License"), "the licence goes with the DLLs");
            string text = File.Exists(notices) ? File.ReadAllText(notices) : "";
            foreach (string s in new[] { "The Flutter Authors", "Microsoft Corporation", "The Rust Project Developers", "Redistributions in binary form", "Permission is hereby granted" }) Check(text.Contains(s), "notices: " + s);
            string home = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
            foreach (string file in new[] { @"x64\uui.dll", @"x86\uui.dll", "UniversalUI.WinForms.dll" })
            {
                byte[] all = File.ReadAllBytes(Path.Combine(folder, file));
                foreach (Encoding e in new[] { Encoding.GetEncoding(28591), Encoding.Unicode })
                {
                    string s = e.GetString(all);
                    foreach (string path in new[] { home, home.Replace('\\', '/'), @"universal-ui\bindings", @"universal-ui\crates" })
                        Check(s.IndexOf(path, StringComparison.OrdinalIgnoreCase) < 0, file + " has a folder of the machine that built it");
                }
            }
        }
    }
}
