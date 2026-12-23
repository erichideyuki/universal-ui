// SPDX-License-Identifier: MPL-2.0

// A client of the accessibility of leitor.exe, in another process and only by the public client interfaces: the COM
// UI Automation client, and oleacc for IAccessible. Built and run by test.ps1.
//
//   client.exe LEITOR.EXE [all|uia|msaa] [EXAMPLE...]
//   client.exe LEITOR.EXE tree [ARGUMENTS OF LEITOR...]
//   client.exe LEITOR.EXE shot FILE.PNG [ARGUMENTS OF LEITOR...]
//
// The window of each example is off the screen and never active. Exits with 1 when something failed.

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;
using IAccessible = Accessibility.IAccessible;
using UIA;

static class Win {
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, IntPtr l, uint flags, uint ms, out IntPtr result);
    [DllImport("user32.dll")] public static extern IntPtr SetWinEventHook(uint a, uint b, IntPtr module, HookProc f, uint pid, uint tid, uint flags);
    [DllImport("user32.dll")] public static extern bool UnhookWinEvent(IntPtr hook);
    [DllImport("user32.dll")] public static extern bool PeekMessageW(ref Msg m, IntPtr h, uint a, uint b, uint remove);
    [DllImport("user32.dll")] public static extern IntPtr DispatchMessageW(ref Msg m);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("oleacc.dll")] public static extern int AccessibleObjectFromWindow(IntPtr h, uint id, ref Guid iid, [MarshalAs(UnmanagedType.Interface)] out IAccessible o);
    [DllImport("oleacc.dll")] public static extern int AccessibleObjectFromEvent(IntPtr h, uint id, uint child, [MarshalAs(UnmanagedType.Interface)] out IAccessible o, [MarshalAs(UnmanagedType.Struct)] out object c);
    [DllImport("oleacc.dll")] public static extern int AccessibleChildren(IAccessible a, int start, int count, [Out, MarshalAs(UnmanagedType.LPArray, SizeParamIndex = 2)] object[] children, out int got);
    public delegate void HookProc(IntPtr hook, uint e, IntPtr h, int obj, int child, uint thread, uint time);
    [StructLayout(LayoutKind.Sequential)] public struct Msg { public IntPtr h; public uint m; public IntPtr w, l; public uint t; public int x, y; }

    public static void Key(IntPtr h, int vk) { PostMessageW(h, 0x100, (IntPtr)vk, (IntPtr)1); Idle(h); }
    // the message is answered after those posted before it, and after the one the window posts to itself
    public static void Idle(IntPtr h) { for (int i = 0; i < 2; i++) { PostMessageW(h, 0x8000, IntPtr.Zero, IntPtr.Zero); Thread.Sleep(5); IntPtr r; SendMessageTimeoutW(h, 0, IntPtr.Zero, IntPtr.Zero, 2, 5000, out r); } }
}

sealed class Failure : Exception { public Failure(string m) : base(m) { } }

static class Program {
    const int NotAvailable = unchecked((int)0x80040201), Denied = unchecked((int)0x80070005);
    static readonly IUIAutomation automation = new CUIAutomation8Class();
    static int failures, checks;
    static string where = "";
    static readonly Dictionary<string, int> notes = new Dictionary<string, int>();

    static void Check(bool ok, string what) {
        checks++;
        if (!ok) { failures++; Console.WriteLine("  FAIL " + where + ": " + what); }
    }
    static string Line_(Exception x) { return x.StackTrace.Split('\n').Where(l => l.Contains("Program.")).Select(l => l.Trim()).FirstOrDefault(); }
    static void Note(string what) { int n; notes.TryGetValue(what, out n); notes[what] = n + 1; }
    static bool Until(Func<bool> f, int ms = 2000) {
        var t = Stopwatch.StartNew();
        while (t.ElapsedMilliseconds < ms) { if (f()) return true; Thread.Sleep(10); }
        return f();
    }

    // ----- the window -----

    sealed class Host : IDisposable {
        public Process Process; public IntPtr Window;
        public Host(string exe, string args) {
            Process = Process.Start(new ProcessStartInfo(exe, args + " --test") { UseShellExecute = false, RedirectStandardOutput = true, CreateNoWindow = true });
            var line = Process.StandardOutput.ReadLine();
            if (line == null || !line.StartsWith("window ")) throw new Failure("no window: " + line);
            Window = (IntPtr)long.Parse(line.Substring(7));
            Win.Idle(Window);
        }
        public bool Close() {
            Win.PostMessageW(Window, 0x10, IntPtr.Zero, IntPtr.Zero);
            return Process.WaitForExit(20000);
        }
        public void Dispose() { if (!Process.HasExited) Process.Kill(); Process.Dispose(); }
    }

    // ----- UI Automation -----

    static readonly Dictionary<int, string> Types = typeof(UIA_ControlTypeIds).GetFields().Where(f => f.IsLiteral)
        .ToDictionary(f => (int)f.GetRawConstantValue(), f => f.Name.Replace("UIA_", "").Replace("ControlTypeId", ""));
    static readonly int[] Patterns = { 10000, 10001, 10002, 10003, 10005, 10006, 10007, 10009, 10010, 10012, 10013, 10014, 10015, 10017 };

    // a node that went away gives no pattern
    static T Get<T>(IUIAutomationElement e, int id) where T : class {
        var p = e.GetCurrentPattern(id) as T;
        if (p == null) { var name = e.CurrentName; }
        return p;
    }
    static string Id(IUIAutomationElement e) { return string.Join(".", ((int[])e.GetRuntimeId()).Select(i => i.ToString()).ToArray()); }

    sealed class Node { public IUIAutomationElement E; public string Id, Name, Type; public int TypeId, Depth; public tagRECT R; public bool Off, Enabled; public Node Parent; public HashSet<int> P = new HashSet<int>(); }

    static List<Node> Walk(IntPtr window) {
        var cache = automation.CreateCacheRequest();
        foreach (int p in new[] { 30000, 30001, 30003, 30005, 30010, 30022 }) cache.AddProperty(p);
        foreach (int p in Patterns) cache.AddPattern(p);
        cache.TreeScope = TreeScope.TreeScope_Subtree;
        cache.TreeFilter = automation.RawViewCondition;
        var root = automation.ElementFromHandleBuildCache(window, cache);
        var all = new List<Node>();
        Add(root, null, 0, all);
        return all;
    }
    static void Add(IUIAutomationElement e, Node parent, int depth, List<Node> all) {
        var n = new Node { E = e, Id = Id(e), Name = e.CachedName ?? "", TypeId = e.CachedControlType, Depth = depth, R = e.CachedBoundingRectangle, Off = e.CachedIsOffscreen != 0, Enabled = e.CachedIsEnabled != 0, Parent = parent };
        if (!Types.TryGetValue(n.TypeId, out n.Type)) n.Type = n.TypeId.ToString();
        foreach (int p in Patterns) if (e.GetCachedPattern(p) != null) n.P.Add(p);
        all.Add(n);
        var kids = e.GetCachedChildren();
        for (int i = 0; kids != null && i < kids.Length; i++) Add(kids.GetElement(i), n, depth + 1, all);
    }
    static string Say(Node n) { return n.Type + " \"" + n.Name.Replace("\n", "|") + "\""; }

    sealed class Events : IUIAutomationEventHandler, IUIAutomationFocusChangedEventHandler, IUIAutomationPropertyChangedEventHandler, IUIAutomationStructureChangedEventHandler, IUIAutomationNotificationEventHandler {
        public readonly List<string> All = new List<string>();
        void Add(string s) { lock (All) All.Add(s); }
        static string Of(IUIAutomationElement e) { try { return Id(e); } catch (COMException) { return "gone"; } }
        public void HandleAutomationEvent(IUIAutomationElement e, int id) { Add(id + " " + Of(e)); }
        public void HandleFocusChangedEvent(IUIAutomationElement e) { Add("focus " + Of(e)); }
        public void HandlePropertyChangedEvent(IUIAutomationElement e, int id, object v) { Add(id + " " + Of(e) + " " + v); }
        public void HandleStructureChangedEvent(IUIAutomationElement e, StructureChangeType t, int[] id) { Add("structure " + Of(e)); }
        public void HandleNotificationEvent(IUIAutomationElement e, NotificationKind k, NotificationProcessing p, string text, string id) { Add("say " + p + " " + text); }
        public bool Has(string start) { lock (All) return All.Any(a => a.StartsWith(start)); }
        public void Clear() { lock (All) All.Clear(); }
        public string Text() { lock (All) return string.Join("; ", All.Take(12).ToArray()); }
    }

    static readonly string[] Named = { "Button", "CheckBox", "ComboBox", "Edit", "Hyperlink", "Image", "ListItem", "MenuItem", "RadioButton", "Slider", "Spinner", "TabItem", "TreeItem", "DataItem", "HeaderItem", "ProgressBar", "List", "Tree", "DataGrid", "Tab", "ToolBar", "Text", "Window", "Table" };

    static void Shape(Node n) {
        Func<int, bool> has = n.P.Contains;
        bool ok = true;
        switch (n.Type) {
            case "Button": ok = has(10000) || has(10015) || has(10005); break;
            case "CheckBox": ok = has(10015); break;
            case "RadioButton": case "TabItem": ok = has(10010); break;
            // the chips of a field are items that nobody chooses
            case "ListItem": ok = has(10010) || (n.Parent != null && n.Parent.Type == "Edit"); break;
            case "TreeItem": ok = has(10010) || has(10005); break;
            case "ComboBox": ok = has(10005); break;
            case "Edit": ok = has(10002) && has(10014); break;
            case "Slider": ok = has(10003); break;
            case "Tab": ok = has(10001); break;
            case "DataGrid": ok = has(10006) && has(10012); break;
            case "MenuItem": ok = has(10000) || has(10005) || has(10015); break;
            case "HeaderItem": case "Hyperlink": ok = has(10000); break;
        }
        if (n.Parent == null) return;
        Check(ok, Say(n) + " has no pattern of its type: " + string.Join(",", n.P.Select(p => p.ToString()).ToArray()));
        if (n.Name == "" && Named.Contains(n.Type)) Note("without a name: " + n.Type + " in " + where);
    }

    static void Structure(Host host) {
        var a = Walk(host.Window);
        var b = Walk(host.Window);
        Check(a.Count > 1, "the tree is empty");
        Check(a.Select(n => n.Id).Distinct().Count() == a.Count, "runtime ids repeat");
        Check(a.Select(n => n.Id).SequenceEqual(b.Select(n => n.Id)), "runtime ids are not stable");
        Check(a[0].Type == "Window" || a[0].Type == "Pane", "root is " + Say(a[0]));
        Check(a[0].Name.StartsWith("Universal UI"), "root is called " + a[0].Name);
        int hits = 0;
        foreach (var n in a.Skip(1)) {
            Shape(n);
            Check(n.R.right > n.R.left && n.R.bottom > n.R.top, Say(n) + " has no size");
            var w = a[0].R;
            if (n.Off) continue;
            Check(n.R.left >= w.left && n.R.top >= w.top && n.R.right <= w.right && n.R.bottom <= w.bottom, Say(n) + " is out of the window");
            if (a.Any(m => m.Parent == n)) continue;
            // the point of a leaf gives it, or something over it
            var p = new tagPOINT { x = (n.R.left + n.R.right) / 2, y = (n.R.top + n.R.bottom) / 2 };
            var e = automation.ElementFromPoint(p);
            var id = Id(e);
            var over = a.FirstOrDefault(m => m.Id == id);
            Check(over != null, Say(n) + ": its middle gives " + e.CurrentName + ", of another window");
            if (over == null) return;
            if (over == n) hits++; else Note("the middle gives another node, in " + where + ": " + Say(n) + " -> " + Say(over));
        }
        Check(hits > 0 || a.Skip(1).All(n => n.Off), "no leaf found by its middle");
        // navigation agrees with the tree
        var walker = automation.RawViewWalker;
        var last = a.Last();
        Check(Id(walker.GetParentElement(last.E)) == last.Parent.Id, "the parent of the last node");
    }

    static void Focus(Host host, Events events) {
        string had = "";
        foreach (var n in Walk(host.Window).Where(n => n.Enabled && !n.Off && n.E.CurrentIsKeyboardFocusable != 0 && n.Parent != null).OrderBy(n => n.Type == "TabItem").Take(25).ToList()) {
            events.Clear();
            try {
                had = Walk(host.Window).Where(m => m.E.CurrentHasKeyboardFocus != 0).Select(m => m.Id).FirstOrDefault();
                n.E.SetFocus();
            } catch (COMException x) { Note("SetFocus refused (" + x.ErrorCode.ToString("X") + ") by " + n.Type + " in " + where); continue; } catch (InvalidOperationException) { Note("SetFocus refused by " + n.Type + " in " + where); continue; }
            Win.Idle(host.Window);
            var focused = Walk(host.Window).Where(m => m.E.CurrentHasKeyboardFocus != 0).ToList();
            Check(focused.Count == 1, "after the focus to " + Say(n) + " there are " + focused.Count + " with it");
            if (focused.Count != 1) continue;
            // a component gives the focus to its current item
            var f = focused[0];
            bool inside = false;
            for (var m = f; m != null; m = m.Parent) inside |= m.Id == n.Id;
            if (!inside) { Note("the focus to " + n.Type + " went to " + f.Type + " in " + where); continue; }
            if (f.Id != had) Check(Until(() => events.Has("focus " + f.Id)), "no focus event for " + Say(f) + "; came: " + events.Text());
        }
    }

    static void Act(Host host, Events events) {
        foreach (var n in Walk(host.Window).Where(n => n.Enabled && n.Parent != null).ToList()) {
            string what = Say(n);
            try {
                events.Clear();
                if (n.P.Contains(10015) && n.Type != "MenuItem") {
                    var t = Get<IUIAutomationTogglePattern>(n.E, 10015);
                    var before = t.CurrentToggleState;
                    t.Toggle();
                    Win.Idle(host.Window);
                    Check(t.CurrentToggleState != before, what + " did not toggle");
                    Check(Until(() => events.Has("30086 " + n.Id)), what + ": no event of the toggle; came: " + events.Text());
                    t.Toggle();
                } else if (n.P.Contains(10014) && n.P.Contains(10002)) {
                    var v = Get<IUIAutomationValuePattern>(n.E, 10002);
                    if (n.E.CurrentIsPassword != 0) Password(host, n, v, events);
                    else if (v.CurrentIsReadOnly == 0) {
                        string old = v.CurrentValue, now = n.Type == "Spinner" ? "7" : "Zoé Lima 7";
                        v.SetValue(now);
                        Win.Idle(host.Window);
                        string got = v.CurrentValue;
                        if (got != now) Note("a value was not taken as it is in " + where + ": " + what + " has " + got);
                        else Check(Until(() => events.Has("30045 " + n.Id) && events.Has("20015 " + n.Id)), what + ": no event of the text; came: " + events.Text());
                        if (got == now && now.Length > 1) Text(host, n, events);
                        v.SetValue(old);
                    }
                } else if (n.P.Contains(10003) && Get<IUIAutomationRangeValuePattern>(n.E, 10003).CurrentIsReadOnly == 0) {
                    var r = Get<IUIAutomationRangeValuePattern>(n.E, 10003);
                    double old = r.CurrentValue, to = old == r.CurrentMaximum ? r.CurrentMinimum : r.CurrentMaximum;
                    r.SetValue(to);
                    Win.Idle(host.Window);
                    Check(r.CurrentValue == to, what + ": range " + r.CurrentValue + " instead of " + to);
                    Check(Until(() => events.Has("30047 " + n.Id)), what + ": no event of the range; came: " + events.Text());
                    r.SetValue(old);
                    bool threw = false;
                    try { r.SetValue(r.CurrentMaximum + 1); } catch (Exception) { threw = true; }
                    Check(threw, what + ": a number out of the range was taken");
                } else if (n.P.Contains(10005)) {
                    var x = Get<IUIAutomationExpandCollapsePattern>(n.E, 10005);
                    if (x.CurrentExpandCollapseState == ExpandCollapseState.ExpandCollapseState_LeafNode) continue;
                    bool open = x.CurrentExpandCollapseState == ExpandCollapseState.ExpandCollapseState_Expanded;
                    if (open) x.Collapse(); else x.Expand();
                    Win.Idle(host.Window);
                    Check((x.CurrentExpandCollapseState == ExpandCollapseState.ExpandCollapseState_Expanded) != open, what + " did not open or close");
                    Check(Until(() => events.Has("30070 " + n.Id)), what + ": no event of the opening; came: " + events.Text());
                    if (open) x.Expand(); else x.Collapse();
                    Win.Idle(host.Window);
                    Check((x.CurrentExpandCollapseState == ExpandCollapseState.ExpandCollapseState_Expanded) == open, what + " did not go back");
                } else if (n.P.Contains(10010)) {
                    var s = Get<IUIAutomationSelectionItemPattern>(n.E, 10010);
                    bool was = s.CurrentIsSelected != 0;
                    s.Select();
                    Win.Idle(host.Window);
                    Check(s.CurrentIsSelected != 0, what + " was not selected");
                    if (!was) Check(Until(() => events.Has("20012 " + n.Id) || events.Has("20010 " + n.Id)), what + ": no event of the selection; came: " + events.Text());
                    var c = s.CurrentSelectionContainer;
                    Check(c != null, what + " has no container");
                    if (c != null) {
                        var chosen = Get<IUIAutomationSelectionPattern>(c, 10001).GetCurrentSelection();
                        Check(Enumerable.Range(0, chosen.Length).Any(i => Id(chosen.GetElement(i)) == n.Id), what + " is not in the selection of its container");
                    }
                }
                if (n.P.Contains(10017) && n.Off) {
                    Get<IUIAutomationScrollItemPattern>(n.E, 10017).ScrollIntoView();
                    Win.Idle(host.Window);
                    if (n.E.CurrentIsOffscreen != 0) Note("still out of sight after ScrollIntoView: " + n.Type + " in " + where);
                }
                if (n.P.Contains(10006)) Grid(n);
            } catch (COMException x) {
                if (x.ErrorCode == NotAvailable) Note("a node went away during the test in " + where + ": " + n.Type);
                else Check(false, what + ": " + x.ErrorCode.ToString("X"));
            } catch (InvalidOperationException x) { Check(false, what + ": refused, at " + Line_(x)); }
        }
    }

    // it is written and never read: neither the value nor its length by the value
    static void Password(Host host, Node n, IUIAutomationValuePattern v, Events events) {
        events.Clear();
        v.SetValue("abc");
        Win.Idle(host.Window);
        int error = 0;
        string got = "";
        try { got = v.CurrentValue; } catch (UnauthorizedAccessException) { error = Denied; } catch (COMException x) { error = x.ErrorCode; }
        // the system may give the client an empty string for the error
        Check(error == Denied || (error == 0 && string.IsNullOrEmpty(got)), Say(n) + ": the value of a password gives " + error.ToString("X") + " " + got);
        got = Get<IUIAutomationTextPattern2>(n.E, 10024).DocumentRange.GetText(-1);
        Check(got == "•••", Say(n) + ": the text of a password is " + got);
        Check(Until(() => events.Has("20015 " + n.Id)), Say(n) + ": no event of the text; came: " + events.Text());
        Check(!events.Has("30045 " + n.Id + " •") && !events.Has("30045 " + n.Id + " a"), Say(n) + ": the event tells the value: " + events.Text());
    }

    static void Grid(Node n) {
        var g = Get<IUIAutomationGridPattern>(n.E, 10006);
        Check(g.CurrentRowCount > 0 && g.CurrentColumnCount > 0, Say(n) + " has no rows or columns");
        // the first row may be scrolled away
        IUIAutomationElement e = null;
        int row = 0;
        for (; row < g.CurrentRowCount && row < 100 && e == null; row++) e = g.GetItem(row, 0);
        Check(e != null, Say(n) + " has no cell in its first column");
        if (e == null) return;
        var item = Get<IUIAutomationGridItemPattern>(e, 10007);
        Check(item != null && item.CurrentRow == row - 1 && item.CurrentColumn == 0, Say(n) + ": the first cell says another place");
        if (item != null) Check(Id(item.CurrentContainingGrid) == n.Id, Say(n) + " is not the grid of its cell");
        var t = Get<IUIAutomationTablePattern>(n.E, 10012);
        var heads = t.GetCurrentColumnHeaders();
        if (heads == null || heads.Length != g.CurrentColumnCount) Note("column headers of " + n.Type + " in " + where + ": " + (heads == null ? 0 : heads.Length) + " of " + g.CurrentColumnCount);
        bool threw = false;
        try { g.GetItem(g.CurrentRowCount, 0); } catch (Exception) { threw = true; }
        Check(threw, Say(n) + ": a row after the last one was given");
    }

    const TextUnit Char = TextUnit.TextUnit_Character, Word = TextUnit.TextUnit_Word, Line = TextUnit.TextUnit_Line;
    const TextPatternRangeEndpoint Start = TextPatternRangeEndpoint.TextPatternRangeEndpoint_Start, End = TextPatternRangeEndpoint.TextPatternRangeEndpoint_End;

    // the field holds "Zoé Lima 7"
    static void Text(Host host, Node n, Events events) {
        string what = Say(n), all = "Zoé Lima 7";
        var t = Get<IUIAutomationTextPattern2>(n.E, 10024);
        Check(t != null, what + " has no TextPattern2");
        if (t == null) return;
        var doc = t.DocumentRange;
        Check(doc.GetText(-1) == all, what + ": the document is " + doc.GetText(-1));
        Check(doc.GetText(3) == "Zoé", what + ": the limit gives " + doc.GetText(3));
        // character by character, each with its place, from left to right
        var r = doc.Clone();
        r.ExpandToEnclosingUnit(Char);
        string read = "";
        double x = double.MinValue;
        for (int i = 0; i < 50; i++) {
            read += r.GetText(-1);
            var q = (double[])r.GetBoundingRectangles();
            if (q.Length == 4) { Check(q[0] > x && q[2] > 0 && q[3] > 0, what + ": the place of character " + i); x = q[0]; }
            if (r.Move(Char, 1) == 0) break;
        }
        Check(read == all, what + ": by character it reads " + read);
        Check(x > double.MinValue, what + ": no character has a place");
        r = doc.Clone();
        r.ExpandToEnclosingUnit(Word);
        var words = new List<string>();
        do words.Add(r.GetText(-1)); while (r.Move(Word, 1) == 1 && words.Count < 9);
        Check(string.Join("|", words.ToArray()) == "Zoé |Lima |7", what + ": words " + string.Join("|", words.ToArray()));
        r.ExpandToEnclosingUnit(Line);
        Check(all.EndsWith(r.GetText(-1)) && r.GetText(-1) != "", what + ": the last line is " + r.GetText(-1));
        var found = doc.FindText("LIMA", 0, 1);
        Check(found != null && found.GetText(-1) == "Lima", what + ": the word was not found");
        Check(doc.FindText("LIMA", 0, 0) == null, what + ": found without its case");
        if (found == null) return;
        Check(found.CompareEndpoints(Start, doc, Start) > 0 && found.CompareEndpoints(End, doc, End) < 0, what + ": the order of the ends");
        Check(found.Compare(found.Clone()) != 0 && found.Compare(doc) == 0, what + ": Compare");
        Check(Id(found.GetEnclosingElement()) == n.Id, what + ": the element of the range");
        // the selection
        events.Clear();
        found.Select();
        Win.Idle(host.Window);
        var sel = t.GetSelection();
        Check(sel.Length == 1 && sel.GetElement(0).GetText(-1) == "Lima", what + ": the selection");
        Check(Until(() => events.Has("20014 " + n.Id)), what + ": no event of the selection of text; came: " + events.Text());
        int active;
        var caret = t.GetCaretRange(out active);
        Check(active != 0 && caret.CompareEndpoints(Start, found, End) == 0 && caret.GetText(-1) == "", what + ": the caret");
        // a key moves the caret, and the client hears it
        events.Clear();
        Win.Key(host.Window, 0x24);
        Check(Until(() => events.Has("20014 " + n.Id)), what + ": no event of the caret; came: " + events.Text());
        caret = t.GetCaretRange(out active);
        Check(caret.CompareEndpoints(Start, doc, Start) == 0, what + ": Home did not go to the start");
        caret.ExpandToEnclosingUnit(Char);
        Check(caret.GetText(-1) == "Z", what + ": at the start it reads " + caret.GetText(-1));
        Win.Key(host.Window, 0x27);
        caret = t.GetCaretRange(out active);
        caret.ExpandToEnclosingUnit(Char);
        Check(caret.GetText(-1) == "o", what + ": after Right it reads " + caret.GetText(-1));
        // a point gives the character under it
        r = doc.FindText("7", 0, 0);
        var p = (double[])r.GetBoundingRectangles();
        if (p.Length == 4) {
            var at = t.RangeFromPoint(new tagPOINT { x = (int)(p[0] + p[2] / 2), y = (int)(p[1] + p[3] / 2) });
            Check(at.CompareEndpoints(Start, r, Start) == 0, what + ": the point of the last character");
            at = t.RangeFromPoint(new tagPOINT { x = (int)(p[0] + p[2]), y = (int)(p[1] + p[3] / 2) });
            Check(at.CompareEndpoints(Start, doc, End) == 0, what + ": the point after the last character");
            Check(((double[])at.GetBoundingRectangles()).Length == 0, what + ": an empty range has a rectangle");
        } else Note("the last character has no place in " + where);
        Check(doc.GetAttributeValue(40015) is bool, what + ": read only is not told");
        r = doc.Clone();
        Check(r.MoveEndpointByUnit(Start, Word, 1) == 1 && r.GetText(-1) == "Lima 7", what + ": MoveEndpointByUnit gives " + r.GetText(-1));
        r.MoveEndpointByRange(End, doc, Start);
        Check(r.GetText(-1) == "" && r.CompareEndpoints(Start, doc, Start) == 0, what + ": MoveEndpointByRange");
    }

    // presses every button once; what opens is walked, and closed with Escape
    static void Press(Host host, Events events) {
        foreach (var n in Walk(host.Window).Where(n => n.Enabled && n.P.Contains(10000) && n.Type == "Button").ToList()) {
            if (new[] { "Close", "Minimize", "Maximize", "Restore", "System menu" }.Contains(n.Name) && n.Parent.Parent == null) continue;
            events.Clear();
            var before = new HashSet<string>(Walk(host.Window).Select(m => m.Id));
            try { Get<IUIAutomationInvokePattern>(n.E, 10000).Invoke(); } catch (COMException x) { if (x.ErrorCode != NotAvailable) Check(false, Say(n) + ": Invoke gave " + x.ErrorCode.ToString("X")); continue; } catch (InvalidOperationException) { Check(false, Say(n) + ": Invoke was refused"); continue; }
            Win.Idle(host.Window);
            var after = Walk(host.Window);
            Check(after.Select(m => m.Id).Distinct().Count() == after.Count, "runtime ids repeat after " + Say(n));
            var fresh = after.Where(m => !before.Contains(m.Id)).ToList();
            foreach (var m in fresh) Shape(m);
            foreach (var m in fresh.Where(m => m.Type == "Menu" || (m.Type == "Window" && m.Parent.Parent == null))) {
                string id = m.Type == "Menu" ? "20003 " : "20016 ";
                Check(Until(() => events.Has(id + m.Id)), Say(m) + ": no event of the opening; came: " + events.Text());
                Check(after.Any(o => o.E.CurrentHasKeyboardFocus != 0), "nothing has the focus in " + Say(m));
            }
            if (fresh.Count == 0) continue;
            Win.Key(host.Window, 0x1B);
            var left = new HashSet<string>(Walk(host.Window).Select(m => m.Id));
            foreach (var m in fresh.Where(m => !left.Contains(m.Id)).Take(3)) Gone(m);
        }
    }

    static Node Find(Host host, string type, string name) {
        var n = Walk(host.Window).FirstOrDefault(m => m.Type == type && (name == null || m.Name == name));
        if (n == null) throw new Failure("no " + type + " " + name);
        return n;
    }
    static void Click(Host host, Node n) {
        var root = automation.ElementFromHandle(host.Window).CurrentBoundingRectangle;
        int at = ((n.R.top + n.R.bottom) / 2 - root.top) << 16 | ((n.R.left + n.R.right) / 2 - root.left);
        foreach (uint m in new uint[] { 0x200, 0x201, 0x202 }) Win.PostMessageW(host.Window, m, IntPtr.Zero, (IntPtr)at);
        Win.Idle(host.Window);
    }
    static Node Focused(Host host) { return Walk(host.Window).FirstOrDefault(m => m.E.CurrentHasKeyboardFocus != 0); }

    // what only some examples have, with real messages of the mouse and of the keyboard
    static void Scene(Host host, string example, Events events) {
        if (example == "settings") {
            var box = Find(host, "CheckBox", "Check for updates");
            Click(host, box);
            Check(Get<IUIAutomationTogglePattern>(box.E, 10015).CurrentToggleState == ToggleState.ToggleState_On, "a click did not check the box");
            Check(Until(() => events.Has("30086 " + box.Id) && events.Has("focus " + box.Id)), "a click told nothing: " + events.Text());
            events.Clear();
            Win.PostMessageW(host.Window, 0x100, (IntPtr)0x20, (IntPtr)1);
            Win.PostMessageW(host.Window, 0x102, (IntPtr)0x20, (IntPtr)1);
            Win.Idle(host.Window);
            Check(Get<IUIAutomationTogglePattern>(box.E, 10015).CurrentToggleState == ToggleState.ToggleState_Off, "the space bar did not clear the box");
            Win.Key(host.Window, 9);
            var f = Focused(host);
            Check(f != null && f.Type == "RadioButton", "Tab went to " + (f == null ? "nothing" : Say(f)));
            Check(Until(() => events.Has("focus " + f.Id)), "Tab told nothing: " + events.Text());
        } else if (example == "text_fields") {
            var name = Walk(host.Window).First(m => m.Type == "Edit" && m.Enabled);
            Click(host, name);
            Win.Key(host.Window, 0x23);
            events.Clear();
            var v = Get<IUIAutomationValuePattern>(name.E, 10002);
            string old = v.CurrentValue;
            foreach (char c in "é!") Win.PostMessageW(host.Window, 0x102, (IntPtr)c, (IntPtr)1);
            Win.Idle(host.Window);
            Check(v.CurrentValue == old + "é!", "typing gives " + v.CurrentValue);
            Check(Until(() => events.Has("20015 " + name.Id) && events.Has("20014 " + name.Id)), "typing told: " + events.Text());
        } else if (example == "selects") {
            var select = Find(host, "ComboBox", "City");
            Click(host, select);
            events.Clear();
            Win.Key(host.Window, 0x28);
            var f = Focused(host);
            Check(f != null && f.Type == "ListItem", "Down in the open list has the focus in " + (f == null ? "nothing" : Say(f)));
            if (f != null) Check(Until(() => events.Has("focus " + f.Id)), "no focus event for the option; came: " + events.Text());
            Win.Key(host.Window, 0x1B);
            f = Focused(host);
            Check(f != null && f.Id == select.Id, "after Escape the focus is in " + (f == null ? "nothing" : Say(f)));
        } else if (example == "bars") {
            Win.PostMessageW(host.Window, 0x104, (IntPtr)0x79, (IntPtr)1);
            Win.Idle(host.Window);
            var f = Focused(host);
            Check(f != null && f.Type == "MenuItem", "F10 went to " + (f == null ? "nothing" : Say(f)));
            events.Clear();
            Win.Key(host.Window, 0x28);
            Check(Until(() => events.Has("20003")), "the menu told nothing: " + events.Text());
            f = Focused(host);
            Check(f != null && f.Type == "MenuItem" && f.Parent.Type == "Menu", "in the menu the focus is in " + (f == null ? "nothing" : Say(f)));
            Win.Key(host.Window, 0x1B);
            Check(Until(() => events.Has("20007")), "the end of the menu told nothing: " + events.Text());
        } else if (example == "snackbars") {
            events.Clear();
            Get<IUIAutomationInvokePattern>(Walk(host.Window).First(m => m.Type == "Button" && m.Parent.Parent != null || m.Type == "Button" && !new[] { "Close", "Minimize", "Maximize", "Restore" }.Contains(m.Name)).E, 10000).Invoke();
            Check(Until(() => events.Has("say ")), "the message was not told: " + events.Text() + " in " + string.Join(" / ", Walk(host.Window).Select(m => Say(m)).ToArray()));
        } else if (example == "dialogs") {
            Get<IUIAutomationInvokePattern>(Walk(host.Window).First(m => m.Type == "Button" && !new[] { "Close", "Minimize", "Maximize", "Restore" }.Contains(m.Name)).E, 10000).Invoke();
            Win.Idle(host.Window);
            var d = Walk(host.Window).FirstOrDefault(m => m.Type == "Window" && m.Parent != null);
            Check(d != null, "no dialog");
            if (d == null) return;
            var w = Get<IUIAutomationWindowPattern>(d.E, 10009);
            Check(w.CurrentIsModal != 0, "the dialog is not modal");
            w.Close();
            Win.Idle(host.Window);
            Gone(d);
        } else if (example == "dialog_form") {
            Get<IUIAutomationInvokePattern>(Find(host, "Button", "Edit").E, 10000).Invoke();
            Win.Idle(host.Window);
            var search = Find(host, "Edit", "Company");
            Check(search.E.CurrentAriaProperties.Contains(@"placeholder=Name, city\; key\=value"), "the properties of ARIA are " + search.E.CurrentAriaProperties);
            foreach (var type in new[] { "ComboBox", "Edit" }) {
                var d = Walk(host.Window).First(m => m.Type == "Window" && m.Parent != null);
                var field = Find(host, type, null);
                field.E.SetFocus();
                if (type == "ComboBox") Get<IUIAutomationExpandCollapsePattern>(field.E, 10005).Expand();
                Win.Idle(host.Window);
                events.Clear();
                Get<IUIAutomationWindowPattern>(d.E, 10009).Close();
                Win.Idle(host.Window);
                Gone(d);
                Check(Until(() => events.Has("20017")), "the end of the dialog told nothing: " + events.Text());
                var f = Focused(host);
                Check(f != null && f.Name == "Edit", "after the dialog the focus is in " + (f == null ? "nothing" : Say(f)));
                Get<IUIAutomationInvokePattern>(Find(host, "Button", "Edit").E, 10000).Invoke();
                Win.Idle(host.Window);
            }
            Get<IUIAutomationWindowPattern>(Walk(host.Window).First(m => m.Type == "Window" && m.Parent != null).E, 10009).Close();
            Win.Idle(host.Window);
        } else if (example == "dates") {
            var field = Find(host, "ComboBox", "Due date");
            field.E.SetFocus();
            Win.Idle(host.Window);
            foreach (var how in new[] { "Escape", "Close" }) {
                events.Clear();
                Get<IUIAutomationExpandCollapsePattern>(field.E, 10005).Expand();
                Win.Idle(host.Window);
                var d = Walk(host.Window).FirstOrDefault(m => m.Type == "Window" && m.Parent != null);
                Check(d != null, "the calendar is not in a dialog");
                if (d == null) return;
                Check(Get<IUIAutomationWindowPattern>(d.E, 10009).CurrentIsModal == 0, "the calendar is modal");
                Check(Until(() => events.Has("20016 " + d.Id)), "the calendar told nothing: " + events.Text());
                var f = Focused(host);
                bool inside = false;
                for (var m = f; m != null; m = m.Parent) inside |= m.Id == d.Id;
                Check(inside, "with the calendar open the focus is in " + (f == null ? "nothing" : Say(f)));
                if (f != null) Check(Until(() => events.Has("focus " + f.Id)), "the day told no focus: " + events.Text());
                var flows = field.E.CurrentControllerFor;
                Check(flows != null && flows.Length == 1 && Id(flows.GetElement(0)) == d.Id, "the field does not control the calendar");
                if (how == "Escape") Win.Key(host.Window, 0x1B); else Get<IUIAutomationWindowPattern>(d.E, 10009).Close();
                Win.Idle(host.Window);
                Gone(d);
                Check(Until(() => events.Has("20017")), "the end of the calendar told nothing: " + events.Text());
                f = Focused(host);
                Check(f != null && f.Id == field.Id, "after the calendar the focus is in " + (f == null ? "nothing" : Say(f)));
            }
        } else if (example == "trees") {
            Levels(host, "Folders", new[] { "Documents 1", "Work 2", "Personal 2", "Pictures 1" });
            // the branch opens inside its item
            Get<IUIAutomationExpandCollapsePattern>(Find(host, "TreeItem", "Work").E, 10005).Expand();
            Win.Idle(host.Window);
            Levels(host, "Folders", new[] { "Documents 1", "Work 2", "Clients 3", "Reports 3", "Personal 2", "Pictures 1" });
            var c = Get<IUIAutomationSelectionItemPattern>(Find(host, "TreeItem", "Reports").E, 10010).CurrentSelectionContainer;
            Check(c.CurrentName == "Folders", "the container of an item is " + c.CurrentName);
            Get<IUIAutomationExpandCollapsePattern>(Find(host, "TreeItem", "Work").E, 10005).Collapse();
            Win.Idle(host.Window);
        } else if (example == "side_bars") {
            Levels(host, "Folders", new[] { "Mail 1", "Inbox 2", "Work 3", "Family 3", "Starred 2", "Tags 1" });
            var list = Find(host, "List", "Folders, narrow");
            var items = Walk(host.Window).Where(m => m.Parent != null && m.Parent.Id == list.Id).ToList();
            Check(items.Count == 3 && items.All(m => m.Type == "ListItem" && m.P.Contains(10010)), "the side bar has " + string.Join(", ", items.Select(m => Say(m)).ToArray()));
            Func<string> chosen = () => string.Join(",", items.Where(m => Get<IUIAutomationSelectionItemPattern>(m.E, 10010).CurrentIsSelected != 0).Select(m => m.Name).ToArray());
            Check(chosen() == "Inbox", "the current one is " + chosen());
            events.Clear();
            Click(host, items[1]);
            Check(chosen() == "Starred", "after a click the current one is " + chosen());
            Check(Until(() => events.Has("20012 " + items[1].Id)), "the new current one told: " + events.Text());
        } else if (example == "lists") {
            var rows = Walk(host.Window).Where(m => m.Type == "ListItem" && m.Name.StartsWith("Row ")).ToList();
            Click(host, rows[0]);
            events.Clear();
            Click(host, rows[2]);
            Check(Until(() => events.Has("20012 " + rows[2].Id)), "the only row chosen told: " + events.Text());
            Check(!events.Has("20010") && !events.Has("20011"), "a choice of one told more: " + events.Text());
            // the row with the focus moves with the wheel
            events.Clear();
            int x = (rows[2].R.left + rows[2].R.right) / 2, y = (rows[2].R.top + rows[2].R.bottom) / 2;
            Win.PostMessageW(host.Window, 0x20A, (IntPtr)(-40 << 16), (IntPtr)(y << 16 | x & 0xFFFF));
            Win.Idle(host.Window);
            Check(Until(() => events.Has("30001 " + rows[2].Id)), "the row that moved told: " + events.Text());
        } else if (example == "tables") {
            var head = Find(host, "HeaderItem", "Name");
            var press = Get<IUIAutomationInvokePattern>(head.E, 10000);
            foreach (var order in new[] { "ascending", "descending" }) {
                events.Clear();
                press.Invoke();
                Win.Idle(host.Window);
                Check(head.E.CurrentItemStatus == order, "the order is " + head.E.CurrentItemStatus);
                Check(Until(() => events.Has("30026 " + head.Id + " " + order)), "the order told: " + events.Text());
            }
        } else if (example == "window") {
            var w = Get<IUIAutomationWindowPattern>(automation.ElementFromHandle(host.Window), 10009);
            Check(w.CurrentCanMaximize != 0 && w.CurrentCanMinimize != 0 && w.CurrentWindowVisualState == WindowVisualState.WindowVisualState_Normal, "the state of the window");
        }
    }

    // the items of a tree with their levels; each one is inside the one a level above
    static void Levels(Host host, string tree, string[] wanted) {
        var all = Walk(host.Window);
        var root = all.First(m => m.Type == "Tree" && m.Name == tree);
        var got = new List<string>();
        foreach (var n in all.Where(m => m.Type == "TreeItem")) {
            int depth = 1;
            var up = n.Parent;
            for (; up.Type == "TreeItem"; up = up.Parent) depth++;
            if (up.Id != root.Id) continue;
            got.Add(n.Name + " " + depth);
            Check(((IUIAutomationElement4)n.E).CurrentLevel == depth, Say(n) + " is inside " + (depth - 1) + " and says level " + ((IUIAutomationElement4)n.E).CurrentLevel);
        }
        Check(got.SequenceEqual(wanted), "the items are " + string.Join(", ", got.ToArray()));
    }

    static void Gone(Node n) {
        try { var name = n.E.CurrentName; Check(false, Say(n) + " is gone and still says " + name); }
        catch (COMException x) { Check(x.ErrorCode == NotAvailable, Say(n) + ", gone, gives " + x.ErrorCode.ToString("X")); }
        catch (Exception x) { Check(false, Say(n) + ", gone, gives " + x.GetType().Name); }
    }

    static void Uia(string exe, string example) {
        using (var host = new Host(exe, example)) {
            var root = automation.ElementFromHandle(host.Window);
            var events = new Events();
            automation.AddFocusChangedEventHandler(null, events);
            foreach (int id in new[] { 20003, 20007, 20010, 20011, 20012, 20014, 20015, 20016, 20017, 20024 }) automation.AddAutomationEventHandler(id, root, TreeScope.TreeScope_Subtree, null, events);
            automation.AddPropertyChangedEventHandler(root, TreeScope.TreeScope_Subtree, null, events, new[] { 30001, 30005, 30010, 30022, 30026, 30045, 30047, 30070, 30086 });
            automation.AddStructureChangedEventHandler(root, TreeScope.TreeScope_Subtree, null, events);
            var five = automation as IUIAutomation5;
            Check(five != null, "this system has no notifications");
            if (five != null) five.AddNotificationEventHandler(root, TreeScope.TreeScope_Subtree, null, events);
            Structure(host);
            Scene(host, example, events);
            Focus(host, events);
            Act(host, events);
            Press(host, events);
            Structure(host);
            var held = Walk(host.Window);
            Check(!host.Process.HasExited, "the program ended during the test");
            Check(host.Close(), "the window did not close with a client connected");
            if (host.Process.HasExited) Check(host.Process.ExitCode == 0, "exit code " + host.Process.ExitCode);
            foreach (var n in held.Skip(1).Take(3)) {
                try { var name = n.E.CurrentName; Check(false, "a node of a closed window still says " + name); } catch (COMException) { } catch (Exception) { }
            }
            automation.RemoveAllEventHandlers();
        }
    }

    [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);

    static void Shot(string exe, string file, string args) {
        using (var host = new Host(exe, args)) {
            Thread.Sleep(300);
            var r = automation.ElementFromHandle(host.Window).CurrentBoundingRectangle;
            using (var image = new System.Drawing.Bitmap(r.right - r.left, r.bottom - r.top)) {
                using (var g = System.Drawing.Graphics.FromImage(image)) { var dc = g.GetHdc(); PrintWindow(host.Window, dc, 1); g.ReleaseHdc(dc); }
                image.Save(file);
            }
            host.Close();
        }
    }

    static void Tree(string exe, string args) {
        using (var host = new Host(exe, args)) {
            foreach (var n in Walk(host.Window)) Console.WriteLine(new string(' ', n.Depth * 2) + Say(n) + (n.Enabled ? "" : " disabled") + (n.Off ? " offscreen" : "") + " [" + string.Join(",", n.P.Select(p => p.ToString()).ToArray()) + "]");
            host.Close();
        }
    }

    // ----- IAccessible -----

    sealed class Old { public IAccessible A; public string Name; public int Role, State, Depth, X, Y, W, H; }

    static string Try(Func<string> f) { try { return f() ?? ""; } catch (COMException) { return ""; } catch (ArgumentException) { return ""; } catch (UnauthorizedAccessException) { return ""; } catch (NotImplementedException) { return ""; } }

    static List<Old> WalkOld(IntPtr window) {
        var iid = new Guid("618736e0-3c3d-11cf-810c-00aa00389b71");
        IAccessible root;
        int hr = Win.AccessibleObjectFromWindow(window, 0xFFFFFFFC, ref iid, out root);
        var all = new List<Old>();
        if (hr < 0 || root == null) return all;
        AddOld(root, 0, all);
        return all;
    }
    static void AddOld(IAccessible a, int depth, List<Old> all) {
        var o = new Old { A = a, Depth = depth, Name = Try(() => a.get_accName(0)), Role = Convert.ToInt32(a.get_accRole(0)), State = Convert.ToInt32(a.get_accState(0)) };
        a.accLocation(out o.X, out o.Y, out o.W, out o.H, 0);
        all.Add(o);
        int n = a.accChildCount, got;
        if (n == 0 || depth > 20) return;
        var kids = new object[n];
        Win.AccessibleChildren(a, 0, n, kids, out got);
        Check(got == n, "AccessibleChildren gave " + got + " of " + n);
        foreach (var k in kids.Take(got)) { var c = k as IAccessible; if (c != null) AddOld(c, depth + 1, all); else Check(false, "a child that is no object: " + k); }
    }
    static string SayOld(Old o) { return "role " + o.Role.ToString("X") + " \"" + o.Name + "\""; }

    static readonly List<uint[]> heard = new List<uint[]>();
    static void Hear(IntPtr hook, uint e, IntPtr h, int obj, int child, uint thread, uint time) { heard.Add(new[] { e, (uint)h.ToInt64(), (uint)obj, (uint)child }); }
    static void Pump(int ms) {
        var t = Stopwatch.StartNew();
        var m = new Win.Msg();
        do { while (Win.PeekMessageW(ref m, IntPtr.Zero, 0, 0, 1)) Win.DispatchMessageW(ref m); Thread.Sleep(2); } while (t.ElapsedMilliseconds < ms);
    }
    static bool Heard(Host host, uint code, Func<IAccessible, object, bool> test) {
        Pump(60);
        foreach (var e in heard.Where(e => e[0] == code && e[1] == (uint)host.Window.ToInt64()).ToList()) {
            IAccessible a; object c;
            if (Win.AccessibleObjectFromEvent(host.Window, e[2], e[3], out a, out c) >= 0 && a != null && test(a, c)) return true;
        }
        return false;
    }

    static void SceneOld(Host host, string example, List<Old> all) {
        if (example == "trees") {
            // choosing a closed branch does not open it, also when it is the chosen one
            var work = all.First(o => o.Role == 0x24 && o.Name == "Work").A;
            Func<int> state = () => Convert.ToInt32(work.get_accState(0)) & 0x602;
            foreach (int flags in new[] { 3, 2, 3 }) {
                work.accSelect(flags, 0);
                Win.Idle(host.Window);
                Check(state() == 0x402, "MSAA: after accSelect(" + flags + ") the branch has the state " + state().ToString("X"));
            }
            // the action does what its verb says, on a branch that is not the chosen one
            all.First(o => o.Role == 0x24 && o.Name == "Documents").A.accSelect(2, 0);
            Win.Idle(host.Window);
            foreach (var verb in new[] { "Open", "Close" }) {
                Check(work.get_accDefaultAction(0) == verb, "MSAA: the action of the branch is " + work.get_accDefaultAction(0));
                work.accDoDefaultAction(0);
                Win.Idle(host.Window);
                Check((state() & 0x600) == (verb == "Open" ? 0x200 : 0x400), "MSAA: after " + verb + " the branch has the state " + state().ToString("X"));
            }
        } else if (example == "tables") {
            var head = all.First(o => o.Role == 0x19 && o.Name == "Name").A;
            heard.Clear();
            head.accDoDefaultAction(0);
            Win.Idle(host.Window);
            Check(Try(() => head.get_accDescription(0)).Contains("ascending"), "MSAA: the order is " + Try(() => head.get_accDescription(0)));
            Check(Heard(host, 0x800D, (a, c) => Try(() => a.get_accName(c)) == "Name"), "MSAA: no event of the order");
        } else if (example == "lists") {
            var rows = all.Where(o => o.Role == 0x22 && o.Name.StartsWith("Row ")).ToList();
            rows[0].A.accSelect(2, 0);
            Win.Idle(host.Window);
            Pump(60);
            heard.Clear();
            rows[2].A.accSelect(2, 0);
            Win.Idle(host.Window);
            Check(Heard(host, 0x8006, (a, c) => Try(() => a.get_accName(c)) == rows[2].Name), "MSAA: the only row chosen told nothing");
            Check(!heard.Any(e => e[0] == 0x8007 || e[0] == 0x8008), "MSAA: a choice of one told more");
        }
    }

    static void Msaa(string exe, string example) {
        using (var host = new Host(exe, example + " --msaa")) {
            Win.HookProc proc = Hear;
            var hook = Win.SetWinEventHook(1, 0x80FF, IntPtr.Zero, proc, (uint)host.Process.Id, 0, 0);
            var all = WalkOld(host.Window);
            Check(all.Count > 1, "MSAA: the tree is empty");
            if (all.Count < 2) return;
            Check(all[0].Role == 0x0A, "MSAA: the root is " + SayOld(all[0]));
            var parent = all[0].A.accParent as IAccessible;
            Check(parent != null && Convert.ToInt32(parent.get_accRole(0)) == 9, "MSAA: the parent of the client area");
            SceneOld(host, example, all);
            foreach (var o in all.Skip(1).ToList()) {
                Check(o.Role > 0 && o.W > 0 && o.H > 0, "MSAA: " + SayOld(o) + " has no role or place");
                heard.Clear();
                try {
                    // what was done to the nodes before may have changed it
                    o.State = Convert.ToInt32(o.A.get_accState(0));
                    bool off = (o.State & 0x10000) != 0, disabled = (o.State & 1) != 0;
                    if (o.A.accChildCount == 0 && !off) {
                        o.A.accLocation(out o.X, out o.Y, out o.W, out o.H, 0);
                        var hit = all[0].A.accHitTest(o.X + o.W / 2, o.Y + o.H / 2);
                        Check(hit is IAccessible, "MSAA: the middle of " + SayOld(o) + " gives " + hit);
                    }
                    if (disabled) continue;
                    if (o.Role == 0x2C) {
                        o.A.accDoDefaultAction(0);
                        Win.Idle(host.Window);
                        Check(((Convert.ToInt32(o.A.get_accState(0)) ^ o.State) & 0x30) != 0, "MSAA: " + SayOld(o) + " did not change");
                        Check(Heard(host, 0x800A, (a, c) => Try(() => a.get_accName(c)) == o.Name), "MSAA: " + SayOld(o) + ": no event of the state");
                        o.A.accDoDefaultAction(0);
                    } else if (o.Role == 0x2A && (o.State & 0x20000000) != 0) {
                        o.A.set_accValue(0, "abc");
                        Win.Idle(host.Window);
                        int error = 0;
                        string got = "";
                        try { got = o.A.get_accValue(0); } catch (UnauthorizedAccessException) { error = Denied; } catch (COMException x) { error = x.ErrorCode; }
                        Check(error == Denied, "MSAA: the value of a password gives " + error.ToString("X") + " " + got);
                    } else if (o.Role == 0x2A && (o.State & 0x40) == 0) {
                        var old = Try(() => o.A.get_accValue(0));
                        o.A.set_accValue(0, "Zoé 7");
                        Win.Idle(host.Window);
                        var got = Try(() => o.A.get_accValue(0));
                        if (got != "Zoé 7") Note("MSAA: a value was not taken as it is in " + where + ": " + SayOld(o));
                        else Check(Heard(host, 0x800E, (a, c) => Try(() => a.get_accValue(c)) == "Zoé 7"), "MSAA: " + SayOld(o) + ": no event of the value");
                        o.A.set_accValue(0, old);
                    } else if (o.Role == 0x33) {
                        var old = Try(() => o.A.get_accValue(0));
                        o.A.set_accValue(0, "1");
                        Win.Idle(host.Window);
                        Check(Try(() => o.A.get_accValue(0)).StartsWith("1"), "MSAA: " + SayOld(o) + " did not move");
                        o.A.set_accValue(0, old);
                    } else if ((o.State & 0x200000) != 0 && !off) {
                        o.A.accSelect(2, 0);
                        Win.Idle(host.Window);
                        Check((Convert.ToInt32(o.A.get_accState(0)) & 0x12) != 0, "MSAA: " + SayOld(o) + " was not selected");
                    }
                    if ((o.State & 0x100000) != 0 && !off) {
                        heard.Clear();
                        o.A.accSelect(1, 0);
                        Win.Idle(host.Window);
                        var f = all[0].A.accFocus as IAccessible;
                        Check(f != null, "MSAA: nothing has the focus after " + SayOld(o));
                        if (f != null && heard.Any(e => e[0] == 0x8005)) Check(Heard(host, 0x8005, (a, c) => (Convert.ToInt32(a.get_accState(c)) & 4) != 0), "MSAA: the event of the focus gives an object without it");
                    }
                } catch (COMException x) { Note("MSAA: " + x.ErrorCode.ToString("X") + " from role " + o.Role.ToString("X") + " in " + where); }
                catch (ArgumentException) { Note("MSAA: invalid argument from role " + o.Role.ToString("X") + " in " + where); }
            }
            Win.UnhookWinEvent(hook);
            Check(host.Close(), "MSAA: the window did not close with a client connected");
            if (host.Process.HasExited) Check(host.Process.ExitCode == 0, "MSAA: exit code " + host.Process.ExitCode);
            GC.KeepAlive(proc);
        }
    }

    // a client of MSAA alone, when UI Automation answers
    static void Bridged(string exe) {
        using (var host = new Host(exe, "settings")) {
            Win.HookProc proc = Hear;
            var hook = Win.SetWinEventHook(1, 0x80FF, IntPtr.Zero, proc, (uint)host.Process.Id, 0, 0);
            var all = WalkOld(host.Window);
            heard.Clear();
            for (int i = 0; i < 4; i++) Win.Key(host.Window, 9);
            Pump(200);
            where = "MSAA client of the UIA provider";
            Check(all.Any(o => o.Role == 0x2C) && all.Any(o => o.Role == 0x2A), "only " + all.Count + " objects");
            Check(Heard(host, 0x8005, (a, c) => (Convert.ToInt32(a.get_accState(c)) & 4) != 0 && Try(() => a.get_accName(c)) != ""), "no event of the focus with an object: " + string.Join(" ", heard.Select(e => e[0].ToString("X") + ":" + (int)e[2] + ":" + (int)e[3]).ToArray()));
            Win.UnhookWinEvent(hook);
            host.Close();
        }
    }

    static int Main(string[] args) {
        Win.SetProcessDPIAware();
        string exe = args[0];
        string mode = args.Length > 1 ? args[1] : "";
        var examples = args.Skip(2).ToList();
        if (mode == "shot") { Shot(exe, examples[0], string.Join(" ", examples.Skip(1).ToArray())); return 0; }
        if (mode == "tree") { Tree(exe, string.Join(" ", examples.ToArray())); return 0; }
        if (examples.Count == 0) {
            var p = Process.Start(new ProcessStartInfo(exe, "--list") { UseShellExecute = false, RedirectStandardOutput = true, CreateNoWindow = true });
            examples = p.StandardOutput.ReadToEnd().Split('\n').Where(l => l.StartsWith("example ")).Select(l => l.Substring(8).Trim()).ToList();
        }
        foreach (var e in examples) {
            foreach (var m in new[] { "uia", "msaa" }) {
                if (mode != "" && mode != "all" && mode != m) continue;
                where = e;
                int before = failures, count = checks;
                var t = Stopwatch.StartNew();
                try { if (m == "uia") Uia(exe, e); else Msaa(exe, e); }
                catch (Exception x) { Check(false, m + ": " + x.GetType().Name + " " + x.Message + " " + Line_(x)); }
                Console.WriteLine((failures == before ? "ok   " : "FAIL ") + e + " " + m + ", " + (checks - count) + " checks, " + t.ElapsedMilliseconds + " ms");
            }
        }
        if (mode != "msaa") try { Bridged(exe); } catch (Exception x) { Check(false, x.Message + " " + Line_(x)); }
        foreach (var n in notes.OrderBy(n => n.Key)) Console.WriteLine("  note " + n.Key + (n.Value > 1 ? " (" + n.Value + ")" : ""));
        Console.WriteLine(failures + " failures in " + checks + " checks");
        return failures == 0 ? 0 : 1;
    }
}
