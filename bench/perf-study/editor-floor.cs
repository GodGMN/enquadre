using System;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Windows.Forms;

// A measurement floor. Both actions show the same empty, already-created window.
// This fixture has no access to the desktop image or the system clipboard.
class EditorFloor : NativeWindow {
    [DllImport("user32.dll")] static extern bool RegisterHotKey(IntPtr hwnd, int id, uint modifiers, uint key);
    readonly Form capture = new Form();
    readonly Form editor = new Form();

    EditorFloor(string action) {
        capture.FormBorderStyle = FormBorderStyle.None;
        capture.StartPosition = FormStartPosition.Manual;
        capture.Bounds = Screen.PrimaryScreen.Bounds;
        capture.BackColor = Color.Navy;
        capture.TopMost = true;
        capture.KeyPreview = true;
        editor.StartPosition = FormStartPosition.Manual;
        editor.Bounds = new Rectangle(80, 80, 600, 400);
        editor.Text = "Editor floor";
        editor.BackColor = Color.White;
        editor.FormClosing += (s,e) => { e.Cancel = true; editor.Hide(); };
        int releases = 0;
        if (action != "keyboard") capture.MouseUp += (s,e) => {
            if (e.Button == MouseButtons.Left && ++releases == (action == "click" ? 2 : 1)) {
                releases = 0;
                ShowEditor();
            }
        };
        else capture.KeyDown += (s,e) => { if (e.KeyCode == Keys.Space) ShowEditor(); };
        CreateHandle(new CreateParams());
        if (!RegisterHotKey(Handle, 1, 2, 0x7a)) throw new InvalidOperationException("Ctrl+F11 in use");
    }

    void ShowEditor() { capture.Hide(); editor.Show(); editor.Activate(); editor.Update(); }
    protected override void WndProc(ref Message msg) {
        if (msg.Msg == 0x0312) { capture.Show(); capture.Activate(); capture.Focus(); }
        base.WndProc(ref msg);
    }
    [STAThread] static void Main(string[] args) {
        Application.EnableVisualStyles();
        var app = new EditorFloor(args[0]);
        Application.Run();
        GC.KeepAlive(app);
    }
}
