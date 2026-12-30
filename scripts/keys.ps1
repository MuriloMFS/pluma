# Aperta teclas de verdade na janela de um processo (para scripts/e2e-keys.mjs).
# Lê de stdin uma linha por vez com os códigos das teclas ("17,16,84" = Ctrl+Shift+T) e responde
# "ok", ou "fora" sem apertar nada quando a janela não está na frente.
param([int]$ProcessId)
Add-Type @'
using System; using System.Runtime.InteropServices; using System.Text;
public static class K {
  delegate bool Each(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each e, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] static extern void keybd_event(byte v, byte s, uint f, UIntPtr e);
  static uint Pid(IntPtr h) { uint p; GetWindowThreadProcessId(h, out p); return p; }
  public static bool Front(uint pid) {
    if (Pid(GetForegroundWindow()) == pid) return true;
    IntPtr w = IntPtr.Zero; EnumWindows((h, l) => { if (IsWindowVisible(h) && Pid(h) == pid) { w = h; return false; } return true; }, IntPtr.Zero);
    if (!SetForegroundWindow(w)) { ShowWindow(w, 6); ShowWindow(w, 9); }
    System.Threading.Thread.Sleep(300);
    return Pid(GetForegroundWindow()) == pid;
  }
  // Teclas "estendidas": setas, Home, PageUp/Down, Delete.
  static uint Ext(byte v) { return v >= 0x21 && v <= 0x2E ? 1u : 0u; }
  public static void Press(byte[] keys) {
    foreach (byte k in keys) keybd_event(k, 0, Ext(k), UIntPtr.Zero);
    System.Threading.Thread.Sleep(30);
    for (int i = keys.Length - 1; i >= 0; i--) keybd_event(keys[i], 0, Ext(keys[i]) | 2u, UIntPtr.Zero);
  }
}
'@
while ($null -ne ($line = [Console]::In.ReadLine())) {
  if ([K]::Front([uint32]$ProcessId)) { [K]::Press([byte[]]($line -split ',')); [Console]::Out.WriteLine('ok') } else { [Console]::Out.WriteLine('fora') }
}
