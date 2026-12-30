# Uso: python scripts/simbolos.py <Pluma.exe da versão> <pasta com o .pdb da mesma versão> <lentidao.log>
# Ex.: python scripts/simbolos.py dist/simbolos/0.4.8/Pluma.exe dist/simbolos/0.4.8 lentidao.log
# Traduz "pluma-novo.exe+0x..." do lentidao.log em nomes de função, com o .pdb da mesma versão.
import ctypes, sys, re
from ctypes import wintypes as W
exe, pdbdir, log = sys.argv[1], sys.argv[2], sys.argv[3]
d = ctypes.WinDLL('dbghelp.dll')
h = W.HANDLE(0x1234)
d.SymSetOptions(0x2)  # UNDNAME
assert d.SymInitializeW(h, ctypes.c_wchar_p(pdbdir), False)
d.SymLoadModuleExW.restype = ctypes.c_uint64
d.SymLoadModuleExW.argtypes = [W.HANDLE, W.HANDLE, ctypes.c_wchar_p, ctypes.c_wchar_p, ctypes.c_uint64, W.DWORD, ctypes.c_void_p, W.DWORD]
d.SymFromAddrW.argtypes = [W.HANDLE, ctypes.c_uint64, ctypes.c_void_p, ctypes.c_void_p]
base = d.SymLoadModuleExW(h, None, exe, None, 0x10000000, 0, None, 0)
class SI(ctypes.Structure):
    _fields_ = [('SizeOfStruct', W.ULONG), ('TypeIndex', W.ULONG), ('Reserved', ctypes.c_uint64*2), ('Index', W.ULONG), ('Size', W.ULONG), ('ModBase', ctypes.c_uint64), ('Flags', W.ULONG), ('Value', ctypes.c_uint64), ('Address', ctypes.c_uint64), ('Register', W.ULONG), ('Scope', W.ULONG), ('Tag', W.ULONG), ('NameLen', W.ULONG), ('MaxNameLen', W.ULONG), ('Name', ctypes.c_wchar*1024)]
def short(n):
    if not n.startswith('_R') and not n.startswith('R'): return n
    out=[];i=0
    while i<len(n):
        m=re.match(r'(\d+)',n[i:])
        if m:
            L=int(m.group(1)); j=i+len(m.group(1))
            if n[j:j+1]=='_': j+=1
            out.append(n[j:j+L]); i=j+L
        else: i+=1
    return '::'.join(x for x in out if x and not x.startswith('Cs') )
class LN(ctypes.Structure):
    _fields_ = [('SizeOfStruct', W.DWORD), ('Key', ctypes.c_void_p), ('LineNumber', W.DWORD), ('FileName', ctypes.c_wchar_p), ('Address', ctypes.c_uint64)]
d.SymGetLineFromAddrW64.argtypes = [W.HANDLE, ctypes.c_uint64, ctypes.c_void_p, ctypes.c_void_p]
def line_of(rva):
    ln = LN(); ln.SizeOfStruct = ctypes.sizeof(LN); disp = W.DWORD()
    if d.SymGetLineFromAddrW64(h, base + rva, ctypes.byref(disp), ctypes.byref(ln)):
        f = ln.FileName.replace('\\', '/'); f = f[f.find('/app/') + 1:] if '/app/' in f else f.split('/')[-1]
        return f' ({f}:{ln.LineNumber})'
    return ''
def name(rva):
    si = SI(); si.SizeOfStruct = 88; si.MaxNameLen = 1024; disp = ctypes.c_uint64()
    if d.SymFromAddrW(h, base + rva, ctypes.byref(disp), ctypes.byref(si)): return f'{short(si.Name[:si.NameLen])}{line_of(rva)}'
    return '?'
for line in open(log, encoding='utf-8'):
    m = re.search(r'(\S+\.exe)\+0x([0-9a-f]+)', line)
    print(line.rstrip() + (f'   ← {name(int(m.group(2), 16))}' if m else ''))
