// SPDX-License-Identifier: MPL-2.0

using System;
using System.Windows.Forms;

namespace UniversalUI.Demo
{
    static class Program
    {
        [STAThread]
        static void Main(string[] args)
        {
#if NET
            Application.SetHighDpiMode(HighDpiMode.PerMonitorV2);
#endif
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            var form = new DemoForm();
            // UniversalUI.Demo.exe [theme] [dark] [page]
            foreach (string a in args) form.Choose(a);
            Application.Run(form);
        }
    }
}
