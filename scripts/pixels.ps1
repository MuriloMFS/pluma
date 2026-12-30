# Lê cores de pontos da janela do Pluma (mesmo fora da tela), sem tocar na tela do usuário.
# Uso: pixels.ps1 <pid> "x,y;x,y;..."  (pixels físicos, relativos à área do cliente)
param([int]$ProcId, [string]$Points)
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @"
using System; using System.Drawing; using System.Runtime.InteropServices; using System.Text;
public static class Px {
  delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  public static string Read(int pid, string pts) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p); var sb = new StringBuilder(64); GetClassName(h, sb, 64);
      if (p == pid && sb.ToString() == "PlumaWindow") { found = h; return false; } return true; }, IntPtr.Zero);
    if (found == IntPtr.Zero) return "sem janela";
    RECT rc; GetClientRect(found, out rc);
    using (var bmp = new Bitmap(rc.R, rc.B)) {
      using (var g = Graphics.FromImage(bmp)) { var dc = g.GetHdc(); PrintWindow(found, dc, 3); g.ReleaseHdc(dc); }
      var sb = new StringBuilder();
      foreach (var s in pts.Split(';')) { var xy = s.Split(','); var c = bmp.GetPixel(int.Parse(xy[0]), int.Parse(xy[1])); sb.Append(string.Format("{0:x2}{1:x2}{2:x2};", c.R, c.G, c.B)); }
      return sb.ToString().TrimEnd(';');
    }
  }
}
"@
[Px]::Read($ProcId, $Points)
