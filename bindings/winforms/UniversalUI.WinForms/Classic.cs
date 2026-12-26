// SPDX-License-Identifier: MPL-2.0

using System;
using System.ComponentModel;
using System.Drawing;
using System.Windows.Forms;

namespace UniversalUI.WinForms
{
    // What each control over an original one has besides what is in Generated.cs.

    /// <remarks>With <see cref="TextBoxBase.Multiline"/> it is the control of Windows, as it was: the library has a text area of its
    /// own, <see cref="UniversalTextArea"/>.</remarks>
    public partial class UniversalTextBox
    {
        bool auto = true;

        public UniversalTextBox()
        {
            skin = new Skin(this, Kind.TextField);
            skin.Resized += delegate { Fit(); };
            // that of the original takes the height from the font; ours is from the theme
            base.AutoSize = false;
            MultilineChanged += delegate { Fit(); };
            Fit();
        }

        bool Skinned { get { return skin != null && Native.Available && !Multiline; } }
        bool TakesHeight { get { return auto && Skinned && Dock != DockStyle.Fill && Dock != DockStyle.Left && Dock != DockStyle.Right; } }

        /// <summary>The height follows the theme.</summary>
        [DefaultValue(true)]
        public override bool AutoSize
        {
            get { return auto; }
            set
            {
                // the inherited constructor comes here too
                if (skin == null) { base.AutoSize = value; return; }
                if (auto == value) return;
                auto = value;
                Fit();
                OnAutoSizeChanged(EventArgs.Empty);
            }
        }

        void Fit()
        {
            SetStyle(ControlStyles.FixedHeight, TakesHeight);
            int before = Height;
            if (Skinned) SetBoundsCore(Left, Top, Width, Height, BoundsSpecified.Height);
            // the control of Windows, with several lines, has the height it was given
            else base.AutoSize = auto && !Native.Available;
            if (Height != before && Parent != null) Parent.PerformLayout(this, "Bounds");
        }

        protected override void SetBoundsCore(int x, int y, int width, int height, BoundsSpecified specified)
        {
            if (TakesHeight)
            {
                height = skin.Natural(width).Height;
                if (specified != BoundsSpecified.None) specified |= BoundsSpecified.Height;
            }
            base.SetBoundsCore(x, y, width, height, specified);
        }

        public override Size GetPreferredSize(Size proposed)
        {
            return Skinned ? new Size(Math.Max(Width, MinimumSize.Width), Math.Max(skin.Natural(Width).Height, MinimumSize.Height)) : base.GetPreferredSize(proposed);
        }
    }

    public partial class UniversalButton
    {
        public UniversalButton()
        {
            // the one that leaves it all to the window
            base.FlatStyle = FlatStyle.System;
            skin = new Skin(this, Kind.Button);
            skin.Resized += delegate { if (AutoSize && Parent != null) Parent.PerformLayout(this, "AutoSize"); };
        }

        bool Skinned { get { return skin != null && Native.Available; } }

        FlatStyle flat = FlatStyle.Standard;
        /// <summary>Kept, and says nothing: the theme draws the button.</summary>
        [DefaultValue(FlatStyle.Standard), Browsable(false), EditorBrowsable(EditorBrowsableState.Never)]
        public new FlatStyle FlatStyle { get { return flat; } set { flat = value; } }

        public override Size GetPreferredSize(Size proposed) { return Skinned ? Larger(skin.Natural(0), MinimumSize) : base.GetPreferredSize(proposed); }
        internal static Size Larger(Size a, Size b) { return new Size(Math.Max(a.Width, b.Width), Math.Max(a.Height, b.Height)); }

        protected override void OnClick(EventArgs e) { base.OnClick(skin == null ? e : skin.OfClick(e)); }
        // the click comes first here, and its handler may have closed the form
        protected override void OnMouseUp(MouseEventArgs e) { if (!IsDisposed && !Disposing) base.OnMouseUp(e); }
    }

    public partial class UniversalCheckBox
    {
        public UniversalCheckBox()
        {
            base.FlatStyle = FlatStyle.System;
            skin = new Skin(this, Kind.CheckBox);
            skin.Resized += delegate { if (AutoSize && Parent != null) Parent.PerformLayout(this, "AutoSize"); };
        }

        bool Skinned { get { return skin != null && Native.Available; } }

        FlatStyle flat = FlatStyle.Standard;
        /// <summary>Kept, and says nothing: the theme draws the box.</summary>
        [DefaultValue(FlatStyle.Standard), Browsable(false), EditorBrowsable(EditorBrowsableState.Never)]
        public new FlatStyle FlatStyle { get { return flat; } set { flat = value; } }

        public override Size GetPreferredSize(Size proposed) { return Skinned ? UniversalButton.Larger(skin.Natural(0), MinimumSize) : base.GetPreferredSize(proposed); }

        protected override void OnClick(EventArgs e) { base.OnClick(skin == null ? e : skin.OfClick(e)); }
        // the click comes first here, and its handler may have closed the form
        protected override void OnMouseUp(MouseEventArgs e) { if (!IsDisposed && !Disposing) base.OnMouseUp(e); }
    }
}
