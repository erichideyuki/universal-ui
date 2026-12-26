// SPDX-License-Identifier: MPL-2.0
// Uses the sample form as a program and a user would, and writes all that it said. It is compiled twice: with the original controls,
// and with ours after the replace-all. The two texts have to be the same. The window is out of the screen.

using System;
using System.ComponentModel;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace Replaced
{
    static class Probe
    {
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageW(IntPtr h, int m, IntPtr w, IntPtr l);
        static Sample form;

        static void Send(Control c, int m, int w, int l) { SendMessageW(c.Handle, m, (IntPtr)w, (IntPtr)l); Application.DoEvents(); }
        static void Type(Control c, string text) { foreach (char k in text) Send(c, 0x102, k, 1); }
        static void Stroke(Control c, Keys key) { Send(c, 0x100, (int)key, 1); Send(c, 0x101, (int)key, unchecked((int)0xC0000001)); }
        static void Press(Control c, int x, int y) { Send(c, 0x200, 0, y << 16 | x); Send(c, 0x201, 1, y << 16 | x); Send(c, 0x202, 0, y << 16 | x); }

        static void Show(string what, Control c)
        {
            string line = "  " + what + ": " + c.Name + " \"" + c.Text + "\"";
            var t = c as TextBox;
            if (t != null) line += " [" + t.SelectionStart + ", " + t.SelectionLength + "] \"" + t.SelectedText + "\" length " + t.TextLength + " modified " + t.Modified + " max " + t.MaxLength + " read only " + t.ReadOnly + " undo " + t.CanUndo + " lines " + t.Lines.Length;
            var k = c as CheckBox;
            if (k != null) line += " " + k.Checked + " " + k.CheckState;
            form.Say(line + " enabled " + c.Enabled + " focused " + (form.ActiveControl == c));
        }

        /// <summary>Every public member of the original is there, with the same type; and what the designer would write of it.</summary>
        static void Members(Control c, Type original)
        {
            foreach (MemberInfo m in original.GetMembers(BindingFlags.Public | BindingFlags.Instance).OrderBy(m => m.ToString(), StringComparer.Ordinal))
            {
                if (m is Type || m is ConstructorInfo || m.DeclaringType == typeof(object)) continue;
                MemberInfo[] ours = c.GetType().GetMember(m.Name, m.MemberType, BindingFlags.Public | BindingFlags.Instance);
                form.Say(original.Name + ": " + m + (ours.Any(o => o.ToString() == m.ToString()) ? "" : " is missing"));
            }
            foreach (PropertyDescriptor p in TypeDescriptor.GetProperties(original).Cast<PropertyDescriptor>().OrderBy(p => p.Name, StringComparer.Ordinal))
            {
                PropertyDescriptor own = TypeDescriptor.GetProperties(c)[p.Name];
                // the size is of the theme, and who made it is another
                if (p.Name == "Size" || p.Name == "Height" || p.Name.StartsWith("Preferred") || p.Name == "ClientSize" || p.Name == "Bottom" || p.Name == "Bounds" || p.Name == "Region" || p.Name == "CompanyName" || p.Name.StartsWith("Product")) continue;
                bool simple = p.PropertyType.IsEnum || p.PropertyType.IsPrimitive || p.PropertyType == typeof(string);
                form.Say(original.Name + "." + p.Name + " in the designer: " + own.PropertyType.Name + (simple && p.Name != "Handle" && p.Name != "WindowTarget" ? " " + own.GetValue(c) : "") + (own.IsBrowsable || p.Name == "FlatStyle" || p.Name == "AutoSize" ? "" : " hidden")
                    + (own.SerializationVisibility == DesignerSerializationVisibility.Hidden ? "" : " written " + own.ShouldSerializeValue(c)));
            }
        }

        static void Run()
        {
            foreach (Control c in form.Controls) Show("at first", c);
            Members(form.nameBox, typeof(TextBox));
            Members(form.saveButton, typeof(Button));
            Members(form.threeBox, typeof(CheckBox));

            form.Say("-- the program");
            TextBox name = form.nameBox;
            name.Text = "by program";
            Show("given", name);
            name.SelectAll();
            Show("all", name);
            name.Select(3, 4);
            Show("some", name);
            name.SelectedText = "--";
            Show("replaced", name);
            name.Undo();
            Show("undone", name);
            name.ClearUndo();
            name.AppendText("!!");
            Show("appended", name);
            name.DeselectAll();
            name.Modified = false;
            name.Clear();
            Show("cleared", name);
            form.Say("filled " + form.IsFilled(name) + form.IsFilled(form.fixedBox));

            form.Say("-- the user");
            name.Focus();
            Type(name, "typed by hand and more");
            Show("typed", name);
            Stroke(name, Keys.Home);
            Show("home", name);
            // the handler takes End
            Stroke(name, Keys.End);
            Show("end", name);
            Stroke(name, Keys.Delete);
            Show("deleted", name);
            form.codeBox.Focus();
            Type(form.codeBox, "a1,5\bb");
            Show("filtered", form.codeBox);
            Press(form.codeBox, 60, 8);
            Type(form.fixedBox, "x");
            Show("read only", form.fixedBox);
            form.fixedBox.ReadOnly = false;
            Type(form.fixedBox, "x");
            Show("not any more", form.fixedBox);
            Type(form.secretBox, "!");
            Show("secret", form.secretBox);
            Type(form.notesBox, "x");
            Show("several lines", form.notesBox);
            form.fixedBox.Multiline = true;
            form.fixedBox.Text = "a\r\nb";
            Show("now with several lines", form.fixedBox);
            form.fixedBox.Multiline = false;
            form.fixedBox.Text = "one";
            Show("and with one", form.fixedBox);

            form.Say("-- presses");
            // the mouse of a test is not over the window, and the original asks where it is
            Stroke(form.saveButton, Keys.Space);
            Show("pressed", form.saveButton);
            form.saveButton.PerformClick();
            form.saveButton.Enabled = false;
            Show("disabled", form.saveButton);
            form.saveButton.PerformClick();
            form.saveButton.Enabled = true;
            Stroke(form.cancelButton, Keys.Space);
            form.Say("result " + form.DialogResult);
            for (int i = 0; i < 3; i++)
            {
                Stroke(form.keepBox, Keys.Space);
                Show("pressed", form.keepBox);
                Stroke(form.threeBox, Keys.Space);
                Show("pressed", form.threeBox);
            }
            form.keepBox.Checked = false;
            Show("by program", form.keepBox);
            form.threeBox.CheckState = CheckState.Indeterminate;
            Show("by program", form.threeBox);
            form.keepBox.AutoCheck = false;
            Stroke(form.keepBox, Keys.Space);
            Show("without AutoCheck", form.keepBox);
            form.saveButton.Text = "S&tore";
            Show("caption", form.saveButton);

            form.Say("-- another window");
            name.Text = "kept";
            form.Controls.Remove(name);
            form.Controls.Add(name);
            Show("again", name);
            name.BorderStyle = BorderStyle.None;
            Show("another border", name);
            name.PasswordChar = '#';
            Show("a password", name);
            name.UseSystemPasswordChar = true;
            Show("with the character of the system", name);
            name.Enabled = false;
            Show("disabled", name);
        }

        static void Paint(string file)
        {
            using (var b = new Bitmap(form.ClientSize.Width, form.ClientSize.Height))
            {
                foreach (Control c in form.Controls) c.DrawToBitmap(b, c.Bounds);
                b.Save(file);
            }
        }

        [STAThread]
        static int Main(string[] args)
        {
            Application.EnableVisualStyles();
#if OURS
            UniversalUI.WinForms.UniversalTheme.Default.Theme = args[1];
#endif
            form = new Sample { StartPosition = FormStartPosition.Manual, Location = new Point(-9000, -8000), ShowInTaskbar = false };
            try
            {
                form.Show();
                Application.DoEvents();
                if (args.Length > 2) Paint(args[2]);
                Run();
            }
            catch (Exception e) { form.Say("FAILED: " + e); }
            Control[] all = form.Controls.Cast<Control>().ToArray();
            form.Dispose();
            foreach (Control c in all) form.Say("after Dispose: " + c.Name + " \"" + c.Text + "\"");
            File.WriteAllLines(args[0], form.Log);
            return 0;
        }
    }
}
