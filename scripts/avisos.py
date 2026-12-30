"""Junta as licenças de tudo o que vai dentro do Pluma.exe (as licenças pedem que o texto acompanhe o programa).
Uso: python scripts/avisos.py <arquivo de saída>"""
import json
import pathlib
import subprocess
import sys

meta = json.loads(subprocess.run(
    ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", "x86_64-pc-windows-msvc"],
    capture_output=True, check=True, encoding="utf-8").stdout)
pacotes = {p["id"]: p for p in meta["packages"]}
nos = {n["id"]: n for n in meta["resolve"]["nodes"]}
fila, vistos = [i for i in meta["workspace_members"] if pacotes[i]["name"] == "pluma"], set()
while fila:  # só dependências normais: as de compilação e de teste não vão no programa
    i = fila.pop()
    if i in vistos:
        continue
    vistos.add(i)
    fila += [d["pkg"] for d in nos[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]

raiz = pathlib.Path(__file__).resolve().parent.parent
saida = [(raiz / "THIRD_PARTY_NOTICES.md").read_text(encoding="utf-8"), "\n# Bibliotecas Rust incluídas no programa\n"]
sem = []
for p in sorted((pacotes[i] for i in vistos if pacotes[i]["source"]), key=lambda p: p["name"]):
    saida.append(f"\n{'=' * 78}\n{p['name']} {p['version']} ({p['license']}) {p['repository'] or ''}\n")
    pasta = pathlib.Path(p["manifest_path"]).parent
    textos = sorted(a for a in pasta.iterdir() if a.is_file() and a.name.lower().startswith(("license", "licence", "copying", "notice", "unlicense")))
    if not textos:
        sem.append(p["name"])
    saida += [t.read_text(encoding="utf-8", errors="replace") for t in textos]
pathlib.Path(sys.argv[1]).write_text("\n".join(saida), encoding="utf-8", newline="\n")
print(f"{len(vistos)} pacotes; sem arquivo de licença próprio (vale a sigla indicada): {', '.join(sem) or 'nenhum'}")
