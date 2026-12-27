// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Linq;
using System.Threading;
using System.Windows.Automation;
using System.Windows.Forms;

namespace UniversalUI.WinForms.Test
{
    static partial class Program
    {
        static IEnumerable<KeyValuePair<string, Action>> Tests()
        {
            Func<string, Action, KeyValuePair<string, Action>> t = (name, run) => new KeyValuePair<string, Action>(name, run);
            yield return t("events", Events);
            yield return t("fields", Fields);
            yield return t("lists", Lists);
            yield return t("popups", Popups);
            yield return t("motion", Motion);
            yield return t("focus", TabOrder);
            yield return t("dialogs", Dialogs);
            yield return t("themes", Themes);
            yield return t("containers", Containers);
            yield return t("painting", Painting);
            yield return t("button sizes", ButtonSizes);
            yield return t("button edges", ButtonEdges);
            yield return t("button families", ButtonFamilies);
            yield return t("chips and rows", ChipsAndRows);
            yield return t("handles", Handles);
            yield return t("throwing", Throwing);
            yield return t("access", Access);
            yield return t("click focus", ClickFocus);
            yield return t("commits", Commits);
            yield return t("validation", Validation);
            yield return t("designing", Designing);
            yield return t("expanding", Expanding);
            yield return t("pages", Pages);
            yield return t("tab frame", TabFrame);
            yield return t("removing", Removing);
            yield return t("combo", Combo);
            yield return t("without library", WithoutLibrary);
            yield return t("shipping", Shipping);
            yield return t("leaks", Leaks);
        }

        static Far With(params Control[] all)
        {
            var f = new Far();
            int y = 10;
            foreach (Control c in all) { c.Location = new Point(10, y); f.Controls.Add(c); y += c.Height + 10; }
            f.Show();
            Pump();
            return f;
        }

        static UniversalItem Item(string text) { return new UniversalItem(text); }

        static void Events()
        {
            int clicks = 0, changes = 0, values = 0;
            var button = new UniversalButton { Text = "&Save" };
            button.Click += delegate { clicks++; };
            var check = new UniversalCheckBox { Text = "Check" };
            check.CheckedChanged += delegate { changes++; };
            var on = new UniversalSwitch { Text = "Switch" };
            on.CheckedChanged += delegate { changes++; };
            var radio = new UniversalRadioGroup { AccessibleName = "Size" };
            radio.Items.AddRange("Small", "Medium", "Large");
            radio.SelectedIndexChanged += delegate { changes++; };
            var slider = new UniversalSlider { Minimum = 10, Maximum = 20 };
            slider.ValueChanged += delegate { values++; };
            using (With(button, check, on, radio, slider))
            {
                Click(button);
                Same(clicks, 1, "a click");
                Stroke(button, Keys.Space);
                Same(clicks, 2, "a click by the keyboard");
                button.PerformClick();
                Same(clicks, 3, "PerformClick");
                // the press goes out of the button
                PostMessageW(button.Handle, WM_LBUTTONDOWN, (IntPtr)1, At(20, 15));
                PostMessageW(button.Handle, WM_LBUTTONUP, IntPtr.Zero, At(20, 400));
                Pump();
                Same(clicks, 3, "a press that ends outside");
                button.Enabled = false;
                int enabled;
                Native.Check(Native.uui_get_int(((ISkinned)button).Skin.Surface, ((ISkinned)button).Skin.Component, (uint)Prop.Enabled, out enabled));
                Same(enabled, 0, "it is drawn disabled");
                Click(button);
                Same(clicks, 3, "a click when disabled");

                Click(check, 12, check.Height / 2);
                Same(check.Checked, true, "checked by the mouse");
                Stroke(check, Keys.Space);
                Same(check.Checked, false, "by the keyboard");
                check.CheckState = CheckState.Indeterminate;
                Same(check.CheckState, CheckState.Indeterminate, "partly on");
                Same(changes, 3, "CheckedChanged");
                check.AutoCheck = false;
                Click(check, 12, check.Height / 2);
                Same(check.CheckState, CheckState.Indeterminate, "without AutoCheck");
                Click(on, 12, on.Height / 2);
                Same(on.Checked, true, "switch");
                Same(changes, 4, "CheckedChanged of the switch");

                radio.SelectedIndex = 0;
                Focus(radio);
                Key(radio, Keys.Down);
                Same(radio.SelectedIndex, 1, "radio by the arrows");
                Same(radio.SelectedItem.Text, "Medium", "SelectedItem");
                Same(changes, 6, "SelectedIndexChanged");

                Same(slider.Value, 10, "a slider starts at its minimum");
                Focus(slider);
                Key(slider, Keys.Right);
                Same(slider.Value, 11, "slider by the arrows");
                slider.Maximum = 10;
                Same(slider.Value, 10, "the limit brings the value");
                Same(values, 2, "ValueChanged");
                bool refused = false;
                try { slider.Value = 50; } catch (ArgumentOutOfRangeException) { refused = true; }
                Check(refused, "a value out of the limits is refused");
            }
        }

        static void Fields()
        {
            int changes = 0;
            var text = new UniversalTextBox { Label = "Name", MaxLength = 6 };
            text.TextChanged += delegate { changes++; };
            var area = new UniversalTextArea { Label = "Notes" };
            var number = new UniversalNumberBox { Minimum = 1, Maximum = 99, Value = 5 };
            var search = new UniversalSearchBox { PlaceholderText = "Search" };
            string searched = null;
            search.Search += delegate { searched = search.Text; };
            var date = new UniversalDatePicker { Value = new DateTime(2026, 2, 3, 10, 0, 0) };
            var chips = new UniversalChipBox { Chips = new[] { "a", "b" } };
            using (With(text, area, number, search, date, chips))
            {
                Click(text, 30, text.Height - 15);
                Type(text, "Olá mundo");
                Same(text.Text, "Olá mu", "typed, up to MaxLength");
                Same(changes, 6, "TextChanged");
                Key(text, Keys.Back);
                Same(text.Text, "Olá m", "Backspace");
                text.SelectAll();
                Same(text.SelectionLength, 5, "SelectAll");
                Type(text, "x");
                Same(text.Text, "x", "typed over the selection");
                text.ReadOnly = true;
                Type(text, "y");
                Same(text.Text, "x", "read only");
                text.ErrorText = "Wrong";
                Same(text.ErrorText, "Wrong", "ErrorText");

                area.Text = "one\r\ntwo";
                Same(area.Text, "one\r\ntwo", "line breaks of Windows");
                Same(area.Lines.Length, 2, "Lines");
                Click(area, 40, area.Height / 2);
                Key(area, Keys.Enter);
                Same(area.Lines.Length, 3, "Enter breaks the line");

                Click(number, 20, number.Height / 2);
                Key(number, Keys.Up);
                Same(number.Value, 6, "number by the arrows");

                Click(search, 60, search.Height / 2);
                Type(search, "abc");
                Key(search, Keys.Enter);
                Same(searched, "abc", "Search");

                Same(date.Value, new DateTime(2026, 2, 3), "a date without the hour");
                date.Value = null;
                Same(date.Value, null, "no date");
                Same(string.Join(",", chips.Chips), "a,b", "chips");
            }
        }

        static void Lists()
        {
            int selected = 0, activated = 0;
            var list = new UniversalListBox { MultiSelect = true };
            list.Items.AddRange(Enumerable.Range(1, 10000).Select(i => "Row " + i).ToArray());
            list.SelectedIndexChanged += delegate { selected++; };
            list.ItemActivate += delegate { activated++; };
            var table = new UniversalTable();
            table.Columns.Add("Name", 120);
            table.Columns.Add("Size", 80, HorizontalAlignment.Right);
            foreach (string s in new[] { "b", "a", "c" }) table.Rows.Add(s, "1");
            var tree = new UniversalTreeView();
            UniversalItem leaf = Item("Leaf"), top = new UniversalItem("Top", leaf);
            tree.Nodes.Add(top);
            tree.Nodes.Add("Other");
            string told = "";
            tree.AfterSelect += (s, e) => told += "select " + e.Item + ";";
            tree.AfterExpand += (s, e) => told += "expand " + e.Item + ";";
            using (With(list, table, tree))
            {
                Click(list, 50, 20);
                Same(list.SelectedIndex, 0, "first row");
                Key(list, Keys.End);
                Key(list, Keys.Space);
                Same(string.Join(",", list.SelectedIndices), "0,9999", "the last row too, by End and Space");
                Key(list, Keys.Enter);
                Same(activated, 1, "ItemActivate");
                list.SelectedIndices = new[] { 3, 5 };
                Same(string.Join(",", list.SelectedIndices), "3,5", "SelectedIndices");
                Same(selected, 3, "SelectedIndexChanged");
                list.Items.RemoveAt(9999);
                list.Items[3].Text = "Changed";
                list.SelectedIndex = 9998;
                Same(list.SelectedItem.Text, "Row 9999", "after a change of the items");

                Click(table, 40, 14);
                Same(table.SortColumn, 0, "sorted by the header");
                Same(table.SortAscending, true, "ascending");
                Click(table, 40, 50);
                Same(table.SelectedIndex, 1, "the first on the screen is the second row");
                table.Sort(1, false);
                Same(table.SortAscending, false, "Sort");

                Click(tree, 60, 20);
                Same(tree.SelectedNode, top, "node by the mouse");
                Key(tree, Keys.Right);
                Same(top.Expanded, true, "Expanded follows the user");
                Key(tree, Keys.Down);
                Same(tree.SelectedNode, leaf, "node by the arrows");
                Same(told, "select Top;expand Top;select Leaf;", "events of the tree");
            }
        }

        static void Popups()
        {
            var select = new UniversalSelect { Label = "City", Width = 200 };
            select.Items.AddRange("Belém", "Curitiba", "Manaus");
            int changed = 0;
            select.SelectedIndexChanged += delegate { changed++; };
            var menu = new UniversalMenuButton { Text = "Menu", Width = 120 };
            string chosen = null;
            menu.Items.AddRange(new UniversalItem("Cut"), new UniversalItem("More", Item("Inside")), new UniversalItem("Paste"));
            menu.ItemClick += (s, e) => chosen = e.Item.Text;
            var date = new UniversalDatePicker { Value = new DateTime(2026, 2, 3) };
            var other = new UniversalButton { Text = "Other" };
            int pressed = 0;
            other.Click += delegate { pressed++; };
            using (Far form = With(select, menu, date, other))
            {
                Same(select.Popups().Length, 0, "nothing open");
                Click(select);
                Same(select.DroppedDown, true, "the list drops");
                IntPtr[] open = select.Popups();
                Same(open.Length, 1, "in one window");
                if (open.Length == 1)
                {
                    Check(IsWindowVisible(open[0]), "which shows");
                    Same(GetWindowLongW(open[0], -20) & 0x08000080, 0x08000080, "never active, not in the task bar");
                    Native.Box r;
                    GetWindowRect(open[0], out r);
                    Check(r.Left < -20000 && r.Top < -20000, "beside the control, out of the screen: " + r.Left + "," + r.Top);
                    Same((int)SendMessageW(open[0], 0x21, IntPtr.Zero, IntPtr.Zero), 3, "MA_NOACTIVATE");
                    // GCL_HMODULE: with the class of the program, a second copy of the library would use the procedure of the first
                    Same(ModuleOfClass(open[0]), GetModuleHandleW("uui.dll"), "of the library, not of the program");
                    using (Bitmap b = Picture(open[0])) Check(Colors(b) > 5, "the list is painted");
                    int w = r.Right - r.Left, h = r.Bottom - r.Top;
                    PostMessageW(open[0], WM_MOUSEMOVE, IntPtr.Zero, At(w / 2, h / 2));
                    PostMessageW(open[0], WM_LBUTTONDOWN, (IntPtr)1, At(w / 2, h / 2));
                    PostMessageW(open[0], WM_LBUTTONUP, IntPtr.Zero, At(w / 2, h / 2));
                    Pump();
                }
                Same(select.SelectedIndex, 1, "chosen in the popup");
                Same(changed, 1, "one event, from the popup");
                Same(select.Popups().Length, 0, "it closed");

                // by the keyboard
                select.DroppedDown = true;
                Pump();
                Key(select, Keys.Down);
                Key(select, Keys.Enter);
                Same(select.SelectedIndex, 2, "chosen by the keyboard");
                select.DroppedDown = true;
                Pump();
                Key(select, Keys.Escape);
                Same(select.DroppedDown, false, "Escape closes it");

                // a press on another control closes it and still counts there
                select.DroppedDown = true;
                Pump();
                Click(other);
                Same(select.Popups().Length, 0, "a press elsewhere closes it");
                Same(pressed, 1, "and presses the other control");
                select.DroppedDown = true;
                Pump();
                form.Left -= 10;
                Pump();
                Same(select.Popups().Length, 0, "it closes when the form moves");
                select.DroppedDown = true;
                Pump();
                SendMessageW(form.Handle, 0x06, IntPtr.Zero, IntPtr.Zero);
                Pump();
                Same(select.Popups().Length, 0, "and when it is not the active one");

                Click(menu);
                Same(menu.Popups().Length, 1, "a menu");
                Key(menu, Keys.Down);
                Key(menu, Keys.Down);
                Key(menu, Keys.Right);
                Same(menu.Popups().Length, 2, "a submenu");
                Key(menu, Keys.Enter);
                Same(chosen, "Inside", "an entry of the submenu");
                Same(menu.Popups().Length, 0, "all of them closed");

                date.DroppedDown = true;
                Pump();
                Same(date.Popups().Length, 1, "the calendar");
                Key(date, Keys.Right);
                Key(date, Keys.Enter);
                Same(date.Value, new DateTime(2026, 2, 4), "a day by the keyboard");

                select.DroppedDown = true;
                Pump();
                Same(select.Popups().Length, 1, "open when the form goes");
                open = select.Popups();
                form.Close();
                Pump();
                Check(!IsWindowVisible(open[0]), "nothing stays on the screen");
            }
        }

        static void TabOrder()
        {
            var first = new TextBox();
            var button = new UniversalButton { Text = "&Ours" };
            var label = new UniversalLabel { Text = "&Field" };
            var field = new UniversalTextBox();
            var group = new UniversalGroupBox { Text = "Group", Size = new Size(200, 90) };
            var inside = new TextBox();
            group.Controls.Add(inside);
            var last = new Button { Text = "Last" };
            using (Far form = With(first, button, label, field, group, last))
            {
                var order = new List<Control>();
                form.ActiveControl = first;
                for (int i = 0; i < 5; i++)
                {
                    order.Add(Deepest(form));
                    var tab = Message.Create(Deepest(form).Handle, WM_KEYDOWN, (IntPtr)9, (IntPtr)1);
                    // as the loop of WinForms does with a Tab
                    Deepest(form).PreProcessMessage(ref tab);
                    Pump(5);
                }
                Check(order.SequenceEqual(new Control[] { first, button, field, inside, last }), "Tab: " + string.Join(", ", order.Select(c => c.GetType().Name + " " + c.Text)));
                Same(Deepest(form), first, "and round");
                bool used = Mnemonic(form, 'f');
                Check(used && Deepest(form) == field, "Alt+F goes to the field after the label");
                int clicks = 0;
                button.Click += delegate { clicks++; };
                Mnemonic(form, 'o');
                Same(clicks, 1, "Alt+O presses the button");
            }
        }
        static Control Deepest(ContainerControl c) { Control at = c.ActiveControl; while (at is ContainerControl && ((ContainerControl)at).ActiveControl != null) at = ((ContainerControl)at).ActiveControl; return at ?? c; }
        static bool Mnemonic(Control c, char k)
        {
            // protected; the form gives it to the controls as with Alt
            var m = typeof(Control).GetMethod("ProcessMnemonic", System.Reflection.BindingFlags.Instance | System.Reflection.BindingFlags.NonPublic, null, new[] { typeof(char) }, null);
            return (bool)m.Invoke(c, new object[] { k });
        }

        static bool Dialog(Control c, Keys key)
        {
            var m = Message.Create(c.Handle, WM_KEYDOWN, (IntPtr)(int)key, (IntPtr)1);
            return c.PreProcessMessage(ref m);
        }

        static void Dialogs()
        {
            var field = new UniversalTextBox();
            var select = new UniversalSelect();
            select.Items.AddRange("a", "b");
            var ok = new UniversalButton { Text = "OK", DialogResult = DialogResult.OK };
            var cancel = new UniversalButton { Text = "Cancel", DialogResult = DialogResult.Cancel };
            using (Far form = With(field, select, ok, cancel))
            {
                form.AcceptButton = ok;
                form.CancelButton = cancel;
                form.ActiveControl = field;
                Check(Dialog(field, Keys.Enter), "Enter in a field is of the form");
                Same(form.DialogResult, DialogResult.OK, "and presses the default button");
                Check(Dialog(field, Keys.Escape), "Escape too");
                Same(form.DialogResult, DialogResult.Cancel, "and presses the other one");
                form.DialogResult = DialogResult.None;
                form.ActiveControl = select;
                select.DroppedDown = true;
                Pump();
                Check(!Dialog(select, Keys.Escape), "with a list open, Escape is of the list");
                Check(!Dialog(select, Keys.Enter), "and Enter");
                Same(form.DialogResult, DialogResult.None, "the dialog stays");
            }
        }

        static bool Alike(Bitmap a, Bitmap b)
        {
            for (int y = 0; y < a.Height; y++) for (int x = 0; x < a.Width; x++) if (a.GetPixel(x, y) != b.GetPixel(x, y)) return false;
            return true;
        }
        static void Motion()
        {
            var theme = new UniversalTheme();
            Same(theme.Motion, UniversalMotion.Auto, "as Windows says, until somebody chooses");
            var property = System.ComponentModel.TypeDescriptor.GetProperties(theme)["Motion"];
            Check(!property.ShouldSerializeValue(theme), "the designer writes nothing");
            theme.Motion = UniversalMotion.On;
            Check(property.ShouldSerializeValue(theme), "and then what was chosen");
            var select = new UniversalSelect { Label = "City", Width = 200 };
            select.Items.AddRange("Belém", "Curitiba", "Manaus");
            // the list as it is after its button was told to close it
            Func<int> left = () => { select.DroppedDown = true; Pump(600); select.DroppedDown = false; Pump(1); return select.Popups().Length; };
            using (Far form = With(select))
            {
                theme.ContainerControl = form;
                theme.Theme = "material";
                Pump();
                Same(left(), 1, "a list that closes is still seen");
                Same(select.DroppedDown, false, "though it is closed");
                IntPtr going = select.Popups().FirstOrDefault();
                Same(GetWindowLongW(going, -20) & 0x20, 0x20, "and lets the pointer through");
                Check(Pump(2000, () => select.Popups().Length == 0), "and then it is gone");
                Same(IsWindowVisible(going), false, "with its window");
                select.DroppedDown = true;
                Pump(5);
                Same(select.Popups().Length, 1, "it opens again");
                theme.SetToken("uui.motion.open", "off");
                Same(left(), 0, "with this sort off it is gone at once");
                theme.SetToken("uui.motion.open", null);
                theme.Theme = "ios";
                theme.Theme = "material";
                theme.Motion = UniversalMotion.Off;
                Same(left(), 0, "with all of it off too");
                theme.SetToken("uui.motion.open", "on");
                Same(left(), 1, "but for a sort that is on");
                theme.Motion = UniversalMotion.On;
                Same(left(), 1, "one more, for the form to close with it");
                going = select.Popups().FirstOrDefault();
                Same(IsWindowVisible(going), true, "it is there");
                form.Close();
                Same(IsWindowVisible(going), false, "and does not outlive the form");
                theme.ContainerControl = null;
            }
            bool refused = false;
            try { theme.Motion = (UniversalMotion)7; } catch (System.ComponentModel.InvalidEnumArgumentException) { refused = true; }
            Check(refused, "a value that does not exist is refused");
            refused = false;
            try { theme.SetToken("uui.motion.ripple", "no"); } catch (InvalidOperationException) { refused = true; }
            Check(refused, "and so is a word that means nothing");
            theme.Theme = "ios";
            Same(theme.Theme, "ios", "which is not kept: the theme changes after it");
            theme.SetToken("uui.motion", " on ");
            Same(theme.Motion, UniversalMotion.On, "spaces around a value do not count");

            // the height that a control takes is the one at the end of what moves, with and without movement
            foreach (string name in new[] { "material", "winui" })
            {
                Func<UniversalMotion, string> heights = motion =>
                {
                    var box = new UniversalTextBox { Label = "Name", Width = 200 };
                    var panel = new UniversalExpander { Text = "More", Size = new Size(220, 140), Top = 120 };
                    using (Far form = With(box, panel))
                    using (var own = new UniversalTheme { ContainerControl = form, Theme = name, Motion = motion })
                    {
                        Pump();
                        string all = "";
                        foreach (bool on in new[] { true, false })
                        {
                            box.ErrorText = on ? "Too short" : "";
                            panel.Expanded = !on;
                            Pump(700);
                            all += box.Height + " " + panel.Height + " ";
                        }
                        return all;
                    }
                };
                Same(heights(UniversalMotion.On), heights(UniversalMotion.Off), "heights in " + name);
            }

            var loading = new UniversalLoadingIndicator();
            Check(loading.Busy, "a loading indicator is busy from the start");
            using (Far form = With(loading))
            using (var on = new UniversalTheme { ContainerControl = form, Theme = "material-wavy", Motion = UniversalMotion.On })
            {
                using (Bitmap one = Picture(loading))
                {
                    Pump(300);
                    using (Bitmap other = Picture(loading)) Check(!Alike(one, other), "and moves");
                }
                loading.Busy = false;
                loading.Value = 50;
                Pump(600);
                using (Bitmap one = Picture(loading))
                {
                    Pump(300);
                    using (Bitmap other = Picture(loading)) Check(Alike(one, other), "with a value it rests");
                }
            }
        }

        static void Themes()
        {
            Same(UniversalTheme.Names.Length, 15, "themes");
            var a = new UniversalTextBox { Text = "A" };
            var b = new UniversalTextBox { Text = "B", Theme = "w9x" };
            using (Far form = With(a, b))
            using (var theme = new UniversalTheme { ContainerControl = form })
            {
                int winui = a.Height, own = b.Height;
                Check(winui != own, "each theme has its height");
                theme.Theme = "material";
                Check(a.Height != winui, "the height follows the theme of the form");
                Same(b.Height, own, "a control with its own theme stays");
                theme.Dark = true;
                Pump();
                Same(form.BackColor, theme.GetColor(UniversalColor.Window), "the form has the colour of the theme");
                Check(form.BackColor.GetBrightness() < 0.3, "and it is dark");
                using (Bitmap p = Picture(a)) Same(p.GetPixel(0, 0).ToArgb(), form.BackColor.ToArgb(), "behind the field");
                Color before = theme.GetColor(UniversalColor.Accent);
                theme.SetToken("md.sys.color.primary", "#102030");
                Same(theme.GetColor(UniversalColor.Accent), Color.FromArgb(0x10, 0x20, 0x30), "a token");
                theme.SetToken("md.sys.color.primary", null);
                Same(theme.GetColor(UniversalColor.Accent), before, "and the value of the theme again");
                foreach (string name in UniversalTheme.Names)
                {
                    theme.Theme = name;
                    Pump(5);
                    using (Bitmap p = Picture(a)) Check(Colors(p) > 1, name + " is painted");
                }
                bool refused = false;
                try { theme.Theme = "none"; } catch (ArgumentException) { refused = true; }
                Check(refused, "a theme that does not exist is refused");
            }
        }

        static void Containers()
        {
            var card = new UniversalCard { Size = new Size(220, 120) };
            var docked = new TextBox { Multiline = true, Dock = DockStyle.Fill };
            card.Controls.Add(docked);
            var expander = new UniversalExpander { Text = "More", Size = new Size(220, 140) };
            var child = new CheckBox { Text = "Native", Location = new Point(20, 60) };
            expander.Controls.Add(child);
            var tabs = new UniversalTabControl { Size = new Size(260, 120) };
            UniversalTabPage one = tabs.AddPage("One"), two = tabs.AddPage("Two");
            two.Controls.Add(new TextBox());
            int changed = 0;
            tabs.SelectedIndexChanged += delegate { changed++; };
            using (With(card, expander, tabs))
            {
                Check(docked.Left > 4 && docked.Right < card.Width - 4, "docked inside the card: " + docked.Bounds);
                Same(docked.Bounds, card.DisplayRectangle, "in all of DisplayRectangle");
                int open = expander.Height;
                Click(expander, 60, 15);
                Same(expander.Expanded, false, "a press on the title closes it");
                Check(expander.Height < open && !child.Visible, "and it is as high as the title");
                expander.Expanded = true;
                Pump();
                Same(expander.Height, open, "open, it has its height again");
                Check(child.Visible, "and its content");
                Check(one.Visible && !two.Visible, "the first page");
                Focus(tabs);
                Key(tabs, Keys.Right);
                Same(tabs.SelectedTab, two, "the next page");
                Check(two.Visible && !one.Visible, "shows");
                Same(changed, 1, "SelectedIndexChanged");
                Same(two.Bounds, tabs.DisplayRectangle, "under the tabs");
            }
        }

        static void Painting()
        {
            var types = typeof(UniversalControl).Assembly.GetTypes().Where(t => t.IsPublic && !t.IsAbstract && typeof(UniversalControl).IsAssignableFrom(t)).ToArray();
            Check(types.Length >= 30, types.Length + " controls");
            foreach (Type t in types)
            {
                var c = (UniversalControl)Activator.CreateInstance(t);
                if (c.Text == "") c.Text = "Text";
                var items = t.GetProperty("Items") ?? t.GetProperty("Nodes");
                if (items != null) ((UniversalItemCollection)items.GetValue(c, null)).AddRange(new UniversalItem("One", Item("In")), Item("Two"));
                using (Far form = With(c))
                {
                    using (Bitmap b = Picture(c)) Check(Colors(b) > 1 || c is UniversalDivider, t.Name + " is painted");
                    // every one lives through some input
                    Click(c);
                    Key(c, Keys.Down);
                    Key(c, Keys.Escape);
                    PostMessageW(c.Handle, WM_MOUSEWHEEL, (IntPtr)(-120 << 16), IntPtr.Zero);
                    c.Size = new Size(1, 1);
                    c.Size = new Size(300, 200);
                    Pump(5);
                }
            }
        }

        /// <summary>A button fills its window: no shadow has room there, and what is left of one would be a stain in the corners.</summary>
        static void ButtonEdges()
        {
            foreach (string name in UniversalTheme.Names)
            {
                var high = new UniversalButton { Text = "Send", ButtonStyle = UniversalButtonStyle.Elevated, Theme = name, Size = new Size(150, 40) };
                var hot = new UniversalButton { Text = "Send", ButtonStyle = UniversalButtonStyle.Filled, Theme = name, Size = new Size(150, 40) };
                using (Far form = With(high, hot))
                {
                    SendMessageW(hot.Handle, 0x200, IntPtr.Zero, (IntPtr)(20 << 16 | 75));
                    Pump(30);
                    foreach (UniversalButton b in new[] { high, hot })
                        using (Bitmap p = Picture(b))
                        {
                            // round ones only: a square one has its own face there
                            Color middle = p.GetPixel(p.Width / 2, 4), corner = p.GetPixel(3, p.Height - 4), back = form.BackColor;
                            if (p.GetPixel(3, 3).ToArgb() == back.ToArgb() || b.Theme.StartsWith("material") || b.Theme == "ios") Check(Math.Abs(corner.R - back.R) <= 2 && Math.Abs(corner.G - back.G) <= 2, name + " " + b.ButtonStyle + ": the corner is " + corner + " over " + back);
                        }
                }
            }
            // a theme that comes before there is a window
            var early = new UniversalButton { Text = "With an icon", Icon = UniversalIcon.Save, AutoSize = true };
            var row = new FlowLayoutPanel { AutoSize = true };
            row.Controls.Add(early);
            using (var form = new Far())
            using (var theme = new UniversalTheme { ContainerControl = form, Theme = "w9x" })
            {
                form.Controls.Add(row);
                Size old = early.Size;
                theme.Theme = "ios";
                form.Show();
                Pump();
                Check(early.Size != old && early.Size == early.GetPreferredSize(Size.Empty), "the size is that of the theme in use: " + early.Size + ", before " + old);
            }
        }

        /// <summary>The group, the split button and the menu of the floating one.</summary>
        static void ButtonFamilies()
        {
            foreach (string name in new[] { "winui", "w9x", "material" })
            {
                var told = new List<string>();
                var group = new UniversalButtonGroup { Theme = name };
                group.Items.AddRange(new UniversalItem("One") { Checked = true }, new UniversalItem("Two") { Checked = false }, new UniversalItem("Three"));
                group.ItemClick += (s, e) => told.Add(e.Item.Text + " " + e.Item.Checked);
                var split = new UniversalSplitButton { Text = "Send", Theme = name };
                split.Items.AddRange(new UniversalItem("Later"), new UniversalItem("Draft"));
                split.Click += delegate { told.Add("Send"); };
                split.ItemClick += (s, e) => told.Add(e.Item.Text);
                var fab = new UniversalFloatingMenuButton { Text = "Make", Theme = name };
                fab.Items.AddRange(new UniversalItem("Message"), new UniversalItem("Folder"));
                fab.ItemClick += (s, e) => told.Add(e.Item.Text);
                using (With(group, split, fab))
                {
                    Click(group, group.Width - 20, group.Height / 2);
                    Click(group, group.Width / 2, group.Height / 2);
                    Same(string.Join(", ", told.ToArray()), "Three , Two True", name + ": a group");
                    Same(group.Items[0].Checked, false, name + ": one at a time");
                    told.Clear();
                    Click(split, 12, split.Height / 2);
                    Focus(split);
                    Stroke(split, Keys.Down);
                    Pump(200);
                    Check(split.DroppedDown, name + ": the menu is open");
                    Stroke(split, Keys.Down);
                    Stroke(split, Keys.Enter);
                    Pump(200);
                    Same(string.Join(", ", told.ToArray()), "Send, Draft", name + ": a split button");
                    Check(!split.DroppedDown, name + ": and closed");
                    told.Clear();
                    Focus(fab);
                    Stroke(fab, Keys.Down);
                    Pump(200);
                    Stroke(fab, Keys.Enter);
                    Pump(200);
                    Same(string.Join(", ", told.ToArray()), "Message", name + ": the actions of a floating button");
                }
            }
        }

        /// <summary>A set of chips, a chip with a menu, and rows with more in them.</summary>
        static void ChipsAndRows()
        {
            foreach (string name in new[] { "winui", "w9x", "material" })
            {
                var told = new List<string>();
                var set = new UniversalChipSet { Theme = name, SelectionRequired = true };
                set.Items.AddRange("Any", "Bar", "Museum");
                set.SelectedIndex = 0;
                set.SelectedIndexChanged += delegate { told.Add("set " + set.SelectedIndex); };
                var chip = new UniversalChip { Text = "From", Filter = true, Theme = name };
                chip.Items.AddRange(new UniversalItem("Anyone"), new UniversalItem("Known"));
                chip.ItemClick += (s, e) => told.Add(e.Item.Text);
                var list = new UniversalListBox { Theme = name, RowSurfaces = true, RowMark = UniversalRowMark.CheckBox, Size = new Size(300, 240) };
                list.Items.AddRange(new UniversalItem("Ana") { Overline = "Design", Person = "Ana Lima", ActionIcon = UniversalIcon.More, ActionText = "More" }, new UniversalItem("Bruno") { Overline = "Travel" });
                list.ItemAction += (s, e) => told.Add("more " + e.Item.Text);
                using (With(set, chip, list))
                {
                    Focus(set);
                    Stroke(set, Keys.Right);
                    Stroke(set, Keys.Space);
                    Stroke(set, Keys.Space);
                    Same(string.Join(", ", told.ToArray()), "set 1", name + ": a set of chips");
                    told.Clear();
                    Focus(chip);
                    Stroke(chip, Keys.Down);
                    Pump(200);
                    Stroke(chip, Keys.Enter);
                    Pump(200);
                    Same(string.Join(", ", told.ToArray()), "Anyone", name + ": the menu of a chip");
                    // the mark that opens it is a button of its own
                    foreach (Keys k in new[] { Keys.Right, Keys.Enter, Keys.Down, Keys.Enter }) { Stroke(chip, k); Pump(100); }
                    Same(string.Join(", ", told.ToArray()) + " " + chip.Checked, "Anyone, Known False", name + ": and its mark");
                    told.Clear();
                    Focus(list);
                    foreach (Keys k in new[] { Keys.Home, Keys.Space, Keys.Down, Keys.Space }) Stroke(list, k);
                    Same(string.Join(",", list.SelectedIndices), "0,1", name + ": a check box in each row");
                    foreach (Keys k in new[] { Keys.Home, Keys.Right, Keys.Enter }) Stroke(list, k);
                    Same(string.Join(", ", told.ToArray()), "more Ana", name + ": the button of a row");
                }
            }
        }

        static void ButtonSizes()
        {
            // published for each size: height, and the widths narrow, usual and wide
            var table = new[] { new[] { 32, 28, 32, 40 }, new[] { 40, 32, 40, 52 }, new[] { 56, 48, 56, 72 }, new[] { 96, 64, 96, 128 }, new[] { 136, 104, 136, 184 } };
            var widths = new[] { UniversalButtonWidth.Narrow, UniversalButtonWidth.Default, UniversalButtonWidth.Wide };
            var icon = new UniversalIconButton { Text = "Star", Theme = "material", Icon = UniversalIcon.Star, Padding = Padding.Empty };
            using (Far form = With(icon))
            {
                float scale = icon.DeviceDpi / 96f;
                for (int size = 0; size < 5; size++)
                    for (int width = 0; width < 3; width++)
                    {
                        icon.ButtonSize = (UniversalButtonSize)(size + 1);
                        icon.ButtonWidth = widths[width];
                        Size s = icon.GetPreferredSize(Size.Empty) - icon.Padding.Size;
                        Check(Math.Abs(s.Width - table[size][width + 1] * scale) <= 2 && Math.Abs(s.Height - table[size][0] * scale) <= 2, icon.ButtonSize + " " + icon.ButtonWidth + ": " + s);
                    }
            }
            var button = new UniversalButton { Text = "Send", Theme = "material", ButtonStyle = UniversalButtonStyle.Filled, Size = new Size(200, 80) };
            using (Far form = With(button))
            {
                int clicks = 0;
                button.Click += delegate { clicks++; };
                using (Bitmap round = Picture(button))
                {
                    button.Square = true;
                    Pump(300);
                    using (Bitmap square = Picture(button)) Check(round.GetPixel(12, 6) != square.GetPixel(12, 6), "a square button fills more of its corner");
                }
                button.ButtonSize = UniversalButtonSize.Large;
                Same(button.Size, new Size(200, 80), "the form keeps the rectangle");
                Click(button);
                Same(clicks, 1, "and it is pressed as before");
            }
        }

        class Again : UniversalTextBox { public void Recreate() { RecreateHandle(); } }
        static void Handles()
        {
            var text = new Again { Label = "Name" };
            text.Text = "before";
            using (With(text))
            {
                Click(text, 40, text.Height - 15);
                Key(text, Keys.End);
                Type(text, "!");
                IntPtr old = text.Handle;
                text.Recreate();
                Check(text.Handle != old, "another window");
                Same(text.Text, "before!", "what the user typed stays");
                Same(text.Label, "Name", "and the properties");
            }
            // as a TextBox has it
            Same(text.Text, "", "after Dispose the text went with the window");
        }

        static void Throwing()
        {
            var button = new UniversalButton { Text = "Throw" };
            button.Click += delegate { throw new ApplicationException("ours"); };
            var gone = new UniversalButton { Text = "Close" };
            using (Far form = With(button, gone))
            {
                Exception seen = null;
                try { Click(button); } catch (ApplicationException e) { seen = e; }
                Check(seen != null, "an exception of a handler goes through WinForms");
                Pump();
                gone.Click += delegate { form.Close(); form.Dispose(); };
                Click(gone);
                Check(form.IsDisposed, "a handler may destroy the form");
            }
        }

        static void Access()
        {
            var button = new UniversalButton { Text = "&Save" };
            int clicks = 0;
            button.Click += delegate { clicks++; };
            var label = new Label { Text = "&Name" };
            var field = new UniversalTextBox { Text = "Ana" };
            var check = new UniversalCheckBox { Text = "Agree" };
            var list = new UniversalListBox { AccessibleName = "People", Height = 120 };
            list.Items.AddRange("Ana", "Bruno");
            var select = new UniversalSelect { AccessibleName = "City" };
            select.Items.AddRange("Belém", "Curitiba");
            using (With(button, label, field, check, list, select))
            {
                IntPtr[] windows = { button.Handle, field.Handle, check.Handle, list.Handle, select.Handle };
                string problem = null;
                var got = new List<string>();
                var times = new List<long>();
                // the client is in another thread, as one of another program would be
                var client = new Thread(() =>
                {
                    try
                    {
                        Stopwatch w = Stopwatch.StartNew();
                        AutomationElement b = Inside(windows[0], ControlType.Button);
                        times.Add(w.ElapsedMilliseconds);
                        AutomationElement f = Inside(windows[1], ControlType.Edit), c = Inside(windows[2], ControlType.CheckBox), l = Inside(windows[3], ControlType.List), s = Inside(windows[4], ControlType.ComboBox);
                        times.Add(w.ElapsedMilliseconds);
                        got.Add("button " + b.Current.Name);
                        ((InvokePattern)b.GetCurrentPattern(InvokePattern.Pattern)).Invoke();
                        got.Add("edit " + f.Current.Name + "=" + ((ValuePattern)f.GetCurrentPattern(ValuePattern.Pattern)).Current.Value);
                        ((ValuePattern)f.GetCurrentPattern(ValuePattern.Pattern)).SetValue("Bia");
                        got.Add("check " + c.Current.Name);
                        ((TogglePattern)c.GetCurrentPattern(TogglePattern.Pattern)).Toggle();
                        got.Add("list " + l.Current.Name + " " + l.FindAll(TreeScope.Children, new PropertyCondition(AutomationElement.ControlTypeProperty, ControlType.ListItem)).Count);
                        times.Add(w.ElapsedMilliseconds);
                        got.Add("combo " + s.Current.Name);
                        got.Add("root " + AutomationElement.FromHandle(windows[0]).Current.ControlType.ProgrammaticName);
                        ((ExpandCollapsePattern)s.GetCurrentPattern(ExpandCollapsePattern.Pattern)).Expand();
                    }
                    catch (Exception e) { problem = e.ToString(); }
                });
                client.SetApartmentState(ApartmentState.MTA);
                client.Start();
                Stopwatch time = Stopwatch.StartNew();
                Pump(20000, () => !client.IsAlive);
                if (Environment.GetEnvironmentVariable("UUI_TIMES") != null) Console.WriteLine("  client " + time.ElapsedMilliseconds + " ms, " + string.Join(" ", times));
                Pump(5000, () => select.DroppedDown || problem != null);
                Check(problem == null, "client: " + problem);
                Same(string.Join("; ", got), "button Save; edit Name=Ana; check Agree; list People 2; combo City; root ControlType.Pane", "what a client sees");
                Same(clicks, 1, "pressed by a client");
                Same(field.Text, "Bia", "written by a client");
                Same(check.Checked, true, "checked by a client");
                Same(select.DroppedDown, true, "opened by a client");
            }
        }
        static AutomationElement Inside(IntPtr window, ControlType type)
        {
            AutomationElement e = AutomationElement.FromHandle(window).FindFirst(TreeScope.Descendants, new PropertyCondition(AutomationElement.ControlTypeProperty, type));
            if (e == null) throw new Exception("no " + type.ProgrammaticName);
            return e;
        }

        static void Leaks()
        {
            IntPtr me = Process.GetCurrentProcess().Handle;
            Action round = () =>
            {
                var select = new UniversalSelect();
                select.Items.AddRange("a", "b");
                var card = new UniversalCard();
                card.Controls.Add(new UniversalTextBox { Text = "x" });
                using (With(new UniversalButton { Text = "a" }, select, card, new UniversalLabel { Text = "t", TextRole = UniversalTextRole.Title }))
                {
                    select.DroppedDown = true;
                    Pump(1);
                }
            };
            // what is kept for the whole program is there after some
            for (int i = 0; i < 10; i++) round();
            GC.Collect(); GC.WaitForPendingFinalizers(); Pump(5);
            int gdi = GetGuiResources(me, 0), user = GetGuiResources(me, 1);
            for (int i = 0; i < 200; i++) round();
            GC.Collect(); GC.WaitForPendingFinalizers(); Pump(5);
            int gdi2 = GetGuiResources(me, 0), user2 = GetGuiResources(me, 1);
            Check(gdi2 <= gdi + 5, "GDI objects after 200 rounds: " + gdi + " -> " + gdi2);
            Check(user2 <= user + 5, "USER objects after 200 rounds: " + user + " -> " + user2);
        }
    }
}
