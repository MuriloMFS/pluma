"""Recusa um Pluma.exe que não abriria em outro PC ou que leve caminhos do PC onde foi compilado.
Uso: python scripts/conferir-exe.py <Pluma.exe>"""
import re
import sys

dados = open(sys.argv[1], "rb").read()
erros = []
dlls = {m.decode().lower() for m in re.findall(rb"[A-Za-z0-9_\-]+\.dll", dados)}
fora = sorted(d for d in dlls if re.match(r"(vcruntime|msvcp|ucrtbase|api-ms-win-crt)", d))
if fora:
    erros.append("precisa de bibliotecas que nem todo PC tem: " + ", ".join(fora))
pessoas = {m.decode("latin-1") for m in re.findall(rb"[A-Za-z]:[\\/]Users[\\/]([A-Za-z0-9_.\- ]+)", dados)}
pessoas -= {"runneradmin"}  # usuário das máquinas do GitHub
if pessoas:
    erros.append("traz a pasta de usuário de quem compilou: " + ", ".join(sorted(pessoas)))
for e in erros:
    print("ERRO:", e)
print(f"{len(dados)} bytes, {'recusado' if erros else 'ok'}")
sys.exit(bool(erros))
