// SPDX-License-Identifier: MPL-2.0

using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Drawing;
using System.Runtime.CompilerServices;
using System.Windows.Forms;

namespace UniversalUI.WinForms
{
    /// <summary>Semantic colours of a theme.</summary>
    public enum UniversalColor { Window, Backdrop, View, Text, TextDim, Placeholder, TextDisabled, Accent, OnAccent, Link, Line, Selection, OnSelection, Error, OnError, SideBar, InverseLink }

    /// <summary>Whether the controls move.</summary>
    public enum UniversalMotion
    {
        /// <summary>As Windows says ("Animation effects").</summary>
        Auto,
        /// <summary>Always, in a theme that has movement.</summary>
        On,
        /// <summary>Never.</summary>
        Off
    }

    /// <summary>The look of the controls: <see cref="Default"/> is that of all of them, and a component on a form is that of the
    /// form. A control may have its own.</summary>
    [DefaultProperty("Theme"), DefaultEvent("Changed"), ToolboxItemFilter("System.Windows.Forms"), Description("Theme of the UniversalUI controls of a form.")]
    public class UniversalTheme : Component, ISupportInitialize
    {
        // the theme of each container that has one; it goes away with the container
        static readonly ConditionalWeakTable<Control, UniversalTheme> Containers = new ConditionalWeakTable<Control, UniversalTheme>();
        static readonly UniversalTheme shared = new UniversalTheme();

        readonly Dictionary<string, string> tokens = new Dictionary<string, string>();
        string theme = "winui";
        bool dark, paint = true, loading;
        Color accent = Color.Empty;
        ContainerControl container;

        public UniversalTheme() { }
        public UniversalTheme(IContainer container) { if (container != null) container.Add(this); }

        /// <summary>The theme of the controls whose form has none.</summary>
        public static UniversalTheme Default { get { return shared; } }

        /// <summary>Names of the themes.</summary>
        public static string[] Names { get { return Array.ConvertAll(List(), t => t[0]); } }

        /// <summary>A theme as people read it.</summary>
        public static string DisplayName(string name) { return Of(name)[1]; }
        /// <summary>It has a dark version.</summary>
        public static bool HasDark(string name) { return (int.Parse(Of(name)[2]) & 1) != 0; }
        /// <summary>It takes an accent colour. Material uses the nearest of its palettes.</summary>
        public static bool HasAccent(string name) { return (int.Parse(Of(name)[2]) & 2) != 0; }

        static string[] Of(string name)
        {
            foreach (string[] t in List()) if (t[0] == name) return t;
            // the names are in uui.dll; without it nothing is drawn, and the form still opens
            if (!Native.Available && !string.IsNullOrEmpty(name)) return new[] { name, name, "0" };
            throw new ArgumentException("There is no theme \"" + name + "\"; see UniversalTheme.Names.", "name");
        }
        static string[][] List()
        {
            if (!Native.Available) return new[] { new[] { "winui", "WinUI 3", "3" } };
            return Array.ConvertAll(Native.Themes().Split('\x1E'), t => t.Split('\x1F'));
        }

        /// <summary>After a change of any of its properties.</summary>
        public event EventHandler Changed;

        [DefaultValue("winui"), Category("Appearance"), TypeConverter(typeof(ThemeNames)), Description("Name of the theme.")]
        public string Theme
        {
            get { return theme; }
            set
            {
                if (value == theme) return;
                Of(value ?? "");
                theme = value;
                OnChanged(EventArgs.Empty);
            }
        }

        [DefaultValue(false), Category("Appearance"), Description("The dark version, in a theme that has one.")]
        public bool Dark { get { return dark; } set { if (dark != value) { dark = value; OnChanged(EventArgs.Empty); } } }

        [DefaultValue(typeof(Color), ""), Category("Appearance"), Description("Accent colour; empty is that of the theme.")]
        public Color Accent { get { return accent; } set { if (accent != value) { accent = value; OnChanged(EventArgs.Empty); } } }

        /// <summary>Whether the controls move. Each sort of movement can also be set alone, with <see cref="SetToken"/>:
        /// "uui.motion.ripple", "uui.motion.open" and the others of docs/motion.md, as "auto", "on" or "off".</summary>
        [DefaultValue(UniversalMotion.Auto), Category("Behavior"), Description("Whether the controls move: as Windows says, always, or never.")]
        public UniversalMotion Motion
        {
            get
            {
                string now;
                if (!tokens.TryGetValue("uui.motion", out now)) return UniversalMotion.Auto;
                return now == "on" ? UniversalMotion.On : now == "off" ? UniversalMotion.Off : UniversalMotion.Auto;
            }
            set
            {
                if (value < UniversalMotion.Auto || value > UniversalMotion.Off) throw new InvalidEnumArgumentException("value", (int)value, typeof(UniversalMotion));
                if (value != Motion) SetToken("uui.motion", value == UniversalMotion.Auto ? null : value == UniversalMotion.On ? "on" : "off");
            }
        }

        /// <summary>The container that follows this theme.</summary>
        [DefaultValue(null), Browsable(false)]
        public ContainerControl ContainerControl
        {
            get { return container; }
            set
            {
                if (container == value) return;
                if (this == shared) throw new InvalidOperationException("The default theme has no container.");
                ContainerControl old = container;
                if (old != null) Containers.Remove(old);
                container = value;
                if (value != null) { Containers.Remove(value); Containers.Add(value, this); }
                if (old != null) { UniversalControl.RefreshThemes(old); Skin.RefreshThemes(old); }
                OnChanged(EventArgs.Empty);
            }
        }

        [DefaultValue(true), Category("Behavior"), Description("The container takes the colours of the theme too, for the native controls to go with it.")]
        public bool PaintContainer { get { return paint; } set { if (paint != value) { paint = value; OnChanged(EventArgs.Empty); } } }

        /// <summary>Changes a token of the theme by its name ("uui.radius.control", "md.sys.color.primary"), as "8px", "#6750A4" or
        /// "500"; null gives it back. It stays when the theme changes. A value that means nothing is refused, and nothing changes.</summary>
        public void SetToken(string name, string value)
        {
            if (value != null) { value = value.Trim(); Measuring.Try(name, value); }
            if (value == null) tokens.Remove(name); else tokens[name] = value;
            OnChanged(EventArgs.Empty);
        }

        internal IDictionary<string, string> Tokens { get { return tokens; } }

        /// <summary>A colour of the theme as it is now.</summary>
        public Color GetColor(UniversalColor role) { return Measuring.Color(this, role); }

        // the designer gives the form when the component is put on it
        [Browsable(false)]
        public override ISite Site
        {
            get { return base.Site; }
            set
            {
                base.Site = value;
                var host = value == null ? null : value.GetService(typeof(System.ComponentModel.Design.IDesignerHost)) as System.ComponentModel.Design.IDesignerHost;
                if (host != null && container == null) ContainerControl = host.RootComponent as ContainerControl;
            }
        }

        void ISupportInitialize.BeginInit() { loading = true; }
        void ISupportInitialize.EndInit() { loading = false; OnChanged(EventArgs.Empty); }

        protected virtual void OnChanged(EventArgs e)
        {
            if (loading) return;
            if (container != null && paint && Native.Available)
            {
                container.BackColor = GetColor(UniversalColor.Window);
                container.ForeColor = GetColor(UniversalColor.Text);
            }
            UniversalControl.RefreshThemes(container);
            Skin.RefreshThemes(container);
            if (Changed != null) Changed(this, e);
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing && container != null) { Containers.Remove(container); container = null; }
            base.Dispose(disposing);
        }

        /// <summary>The theme of a control: that of the nearest container with one.</summary>
        internal static UniversalTheme For(Control control)
        {
            for (Control at = control; at != null; at = at.Parent)
            {
                UniversalTheme found;
                if (Containers.TryGetValue(at, out found)) return found;
            }
            return shared;
        }
    }

    /// <summary>The list of themes in the property grid.</summary>
    public class ThemeNames : StringConverter
    {
        public override bool GetStandardValuesSupported(ITypeDescriptorContext context) { return true; }
        public override StandardValuesCollection GetStandardValues(ITypeDescriptorContext context) { return new StandardValuesCollection(UniversalTheme.Names); }
    }

    /// <summary>A surface without a window for each thread: it tells sizes and colours before there is a control on the screen.</summary>
    internal static class Measuring
    {
        [ThreadStatic] static uint surface;

        static uint Surface
        {
            get
            {
                if (surface == 0) surface = Native.Create(IntPtr.Zero, true);
                return surface;
            }
        }

        /// <summary>Throws when no token takes this value.</summary>
        internal static void Try(string name, string value)
        {
            if (!Native.Available) return;
            Native.Check(Native.uui_set_token(Surface, name, value));
            Native.uui_set_token(Surface, name, null);
        }

        internal static Color Color(UniversalTheme t, UniversalColor role)
        {
            if (!Native.Available) return SystemColors.Control;
            uint s = Surface;
            Dress(s, t.Theme, t.Dark, t.Accent, t.Tokens);
            Color c = ToColor(Native.Check(Native.uui_color(s, (uint)role)));
            Undress(s, t.Tokens);
            return c;
        }

        internal static Size Size(UniversalControl control, Size max)
        {
            uint s = Surface;
            control.Dress(s);
            Native.Check(Native.uui_set_int(s, 0, (uint)Prop.Scale, Math.Max(100, control.Dpi * 1000 / 96)));
            uint made = control.Build(s);
            Native.Pair size;
            Native.Check(Native.uui_measure(s, 0, max.Width, max.Height, out size));
            Native.uui_component_destroy(s, made);
            Undress(s, control.Source.Tokens);
            return new Size(size.X, size.Y);
        }

        /// <summary>Does something with the surface as it would be on a display.</summary>
        internal static T With<T>(IDictionary<string, string> tokens, int dpi, Func<uint, T> f)
        {
            uint s = Surface;
            Native.Check(Native.uui_set_int(s, 0, (uint)Prop.Scale, Math.Max(100, dpi * 1000 / 96)));
            // the controls that descend from no original one have room for the ring of the focus
            Native.uui_set_int(s, 0, (uint)Prop.Inset, 0);
            T answer = f(s);
            Undress(s, tokens);
            return answer;
        }

        internal static void Dress(uint s, string theme, bool dark, Color accent, IDictionary<string, string> tokens)
        {
            Native.SetText(s, 0, (uint)Prop.Theme, theme);
            Native.uui_set_int(s, 0, (uint)Prop.Dark, dark ? 1 : 0);
            Native.uui_set_int(s, 0, (uint)Prop.Accent, accent.IsEmpty ? -1 : ToNumber(accent));
            foreach (KeyValuePair<string, string> t in tokens) Native.Check(Native.uui_set_token(s, t.Key, t.Value));
        }

        // the next one to be measured may have other tokens
        static void Undress(uint s, IDictionary<string, string> tokens)
        {
            foreach (string name in tokens.Keys) Native.uui_set_token(s, name, null);
        }

        internal static int ToNumber(Color c) { return c.ToArgb() & 0xFFFFFF; }
        internal static Color ToColor(int c) { return System.Drawing.Color.FromArgb(unchecked((int)0xFF000000) | c); }
    }
}
