// SPDX-License-Identifier: MPL-2.0
// A form with the original controls, as the designer writes it. The test compiles it as it is, and again after a replace-all.

using System;
using System.Drawing;
using System.Collections.Generic;
using System.Windows.Forms;

namespace Replaced
{
    public class Sample : Form
    {
        internal System.Windows.Forms.TextBox nameBox;
        internal System.Windows.Forms.TextBox codeBox;
        internal System.Windows.Forms.TextBox fixedBox;
        internal System.Windows.Forms.TextBox secretBox;
        internal System.Windows.Forms.TextBox notesBox;
        internal System.Windows.Forms.Button saveButton;
        internal System.Windows.Forms.Button cancelButton;
        internal System.Windows.Forms.CheckBox keepBox;
        internal CheckBox threeBox;
        internal readonly List<string> Log = new List<string>();

        public Sample() { InitializeComponent(); }

        void InitializeComponent()
        {
            this.nameBox = new System.Windows.Forms.TextBox();
            this.codeBox = new System.Windows.Forms.TextBox();
            this.fixedBox = new System.Windows.Forms.TextBox();
            this.secretBox = new System.Windows.Forms.TextBox();
            this.notesBox = new System.Windows.Forms.TextBox();
            this.saveButton = new System.Windows.Forms.Button();
            this.cancelButton = new System.Windows.Forms.Button();
            this.keepBox = new System.Windows.Forms.CheckBox();
            this.threeBox = new CheckBox();
            this.SuspendLayout();
            //
            // nameBox
            //
            this.nameBox.BorderStyle = System.Windows.Forms.BorderStyle.FixedSingle;
            this.nameBox.Location = new System.Drawing.Point(16, 16);
            this.nameBox.MaxLength = 12;
            this.nameBox.Name = "nameBox";
            this.nameBox.Size = new System.Drawing.Size(180, 20);
            this.nameBox.TabIndex = 0;
            this.nameBox.Text = "first";
            this.nameBox.TextChanged += new System.EventHandler(this.Changed);
            this.nameBox.Enter += new System.EventHandler(this.Entered);
            this.nameBox.Leave += new System.EventHandler(this.WentAway);
            this.nameBox.KeyDown += new System.Windows.Forms.KeyEventHandler(this.KeyWentDown);
            //
            // codeBox
            //
            this.codeBox.CharacterCasing = System.Windows.Forms.CharacterCasing.Upper;
            this.codeBox.Location = new System.Drawing.Point(216, 16);
            this.codeBox.Name = "codeBox";
            this.codeBox.Size = new System.Drawing.Size(180, 20);
            this.codeBox.TabIndex = 1;
            this.codeBox.TextAlign = System.Windows.Forms.HorizontalAlignment.Right;
            this.codeBox.TextChanged += new System.EventHandler(this.Changed);
            this.codeBox.KeyPress += new System.Windows.Forms.KeyPressEventHandler(this.KeyTyped);
            this.codeBox.MouseDown += new System.Windows.Forms.MouseEventHandler(this.MouseWentDown);
            //
            // fixedBox
            //
            this.fixedBox.Location = new System.Drawing.Point(16, 80);
            this.fixedBox.Name = "fixedBox";
            this.fixedBox.ReadOnly = true;
            this.fixedBox.Size = new System.Drawing.Size(180, 20);
            this.fixedBox.TabIndex = 2;
            this.fixedBox.Text = "fixed";
            this.fixedBox.TextChanged += new System.EventHandler(this.Changed);
            //
            // secretBox
            //
            this.secretBox.Location = new System.Drawing.Point(216, 80);
            this.secretBox.Name = "secretBox";
            this.secretBox.PasswordChar = '*';
            this.secretBox.Size = new System.Drawing.Size(180, 20);
            this.secretBox.TabIndex = 3;
            this.secretBox.Text = "secret";
            //
            // notesBox
            //
            this.notesBox.AcceptsReturn = true;
            this.notesBox.Location = new System.Drawing.Point(416, 16);
            this.notesBox.Multiline = true;
            this.notesBox.Name = "notesBox";
            this.notesBox.ScrollBars = System.Windows.Forms.ScrollBars.Vertical;
            this.notesBox.Size = new System.Drawing.Size(160, 90);
            this.notesBox.TabIndex = 4;
            this.notesBox.Text = "one\r\ntwo";
            this.notesBox.TextChanged += new System.EventHandler(this.Changed);
            //
            // saveButton
            //
            this.saveButton.FlatStyle = System.Windows.Forms.FlatStyle.Popup;
            this.saveButton.Location = new System.Drawing.Point(16, 180);
            this.saveButton.Name = "saveButton";
            this.saveButton.Size = new System.Drawing.Size(75, 23);
            this.saveButton.TabIndex = 5;
            this.saveButton.Text = "&Save";
            this.saveButton.UseVisualStyleBackColor = true;
            this.saveButton.Click += new System.EventHandler(this.Clicked);
            //
            // cancelButton
            //
            this.cancelButton.DialogResult = System.Windows.Forms.DialogResult.Cancel;
            this.cancelButton.Location = new System.Drawing.Point(100, 180);
            this.cancelButton.Name = "cancelButton";
            this.cancelButton.Size = new System.Drawing.Size(75, 23);
            this.cancelButton.TabIndex = 6;
            this.cancelButton.Text = "Cancel";
            this.cancelButton.UseVisualStyleBackColor = true;
            this.cancelButton.Click += new System.EventHandler(this.Clicked);
            //
            // keepBox
            //
            this.keepBox.Checked = true;
            this.keepBox.CheckState = System.Windows.Forms.CheckState.Checked;
            this.keepBox.Location = new System.Drawing.Point(16, 130);
            this.keepBox.Name = "keepBox";
            this.keepBox.Size = new System.Drawing.Size(160, 24);
            this.keepBox.TabIndex = 7;
            this.keepBox.Text = "&Keep it";
            this.keepBox.UseVisualStyleBackColor = true;
            this.keepBox.CheckedChanged += new System.EventHandler(this.Turned);
            this.keepBox.Click += new System.EventHandler(this.Clicked);
            //
            // threeBox
            //
            this.threeBox.CheckState = CheckState.Indeterminate;
            this.threeBox.Location = new System.Drawing.Point(216, 130);
            this.threeBox.Name = "threeBox";
            this.threeBox.Size = new System.Drawing.Size(160, 24);
            this.threeBox.TabIndex = 8;
            this.threeBox.Text = "Three";
            this.threeBox.ThreeState = true;
            this.threeBox.CheckStateChanged += new System.EventHandler(this.Turned);
            //
            // Sample
            //
            this.AcceptButton = this.saveButton;
            this.CancelButton = this.cancelButton;
            this.ClientSize = new System.Drawing.Size(600, 230);
            this.Controls.Add(this.nameBox);
            this.Controls.Add(this.codeBox);
            this.Controls.Add(this.fixedBox);
            this.Controls.Add(this.secretBox);
            this.Controls.Add(this.notesBox);
            this.Controls.Add(this.saveButton);
            this.Controls.Add(this.cancelButton);
            this.Controls.Add(this.keepBox);
            this.Controls.Add(this.threeBox);
            this.Name = "Sample";
            this.Text = "Sample";
            this.ResumeLayout(false);
            this.PerformLayout();
        }

        internal void Say(string what) { Log.Add(what); }

        // a program has routines that take the classes of Windows Forms
        internal bool IsFilled(TextBoxBase box) { return box.TextLength > 0; }

        void Changed(object sender, EventArgs e) { Say(((TextBox)sender).Name + " changed to \"" + ((TextBox)sender).Text + "\""); }
        void Entered(object sender, EventArgs e) { Say(((Control)sender).Name + " entered"); }
        void WentAway(object sender, EventArgs e) { Say(((Control)sender).Name + " left"); }
        void Clicked(object sender, EventArgs e)
        {
            var button = sender as Button;
            Say(((Control)sender).Name + " clicked" + (button != null ? " " + button.DialogResult : "") + (e is MouseEventArgs ? " by the mouse" : ""));
        }
        void Turned(object sender, EventArgs e) { CheckBox box = (CheckBox)sender; Say(box.Name + " turned: " + box.CheckState); }
        void KeyWentDown(object sender, KeyEventArgs e)
        {
            Say(((Control)sender).Name + " key " + e.KeyCode);
            // a program may take a key for itself
            if (e.KeyCode == Keys.End) e.Handled = true;
        }
        void KeyTyped(object sender, KeyPressEventArgs e)
        {
            Say(((Control)sender).Name + " typed " + (int)e.KeyChar);
            // and only take some characters, or change them
            if (!char.IsDigit(e.KeyChar) && e.KeyChar != '\b' && e.KeyChar != ',') e.Handled = true;
            if (e.KeyChar == ',') e.KeyChar = '.';
        }
        void MouseWentDown(object sender, MouseEventArgs e) { Say(((Control)sender).Name + " pressed " + e.Button + " at " + e.X + ", " + e.Y); }

        protected override bool ShowWithoutActivation { get { return true; } }
    }
}
