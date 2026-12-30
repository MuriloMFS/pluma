# Publicação: página de download e versões

```
etiqueta vX.Y.Z ─► GitHub Actions compila, testa e confere ─► Releases (Pluma.exe, SHA256SUMS)
                                                                  │
visitante ─► GitHub Pages (HTML e CSS, sem script) ─── botão ─────┘
```

Nenhum servidor próprio participa: não há porta, túnel, API, banco nem formulário.

## O que protege o quê

| Risco | Como está tratado |
|---|---|
| Invasão do servidor pela página | Não existe servidor: a página é estática, no GitHub Pages |
| Abuso do download (robôs, tráfego) | O arquivo sai dos Releases do GitHub, que não têm limite de banda; o custo e o bloqueio de abuso são do GitHub |
| Injeção na página | Sem JavaScript, sem formulário, sem nada de terceiros; CSP `default-src 'none'` |
| Arquivo trocado | SHA-256 na página e em `SHA256SUMS`, link para a versão exata e comprovante de origem do GitHub |
| Ação do GitHub comprometida | Ações fixadas pelo código do commit; cada etapa com a permissão mínima; nenhuma roda em pull request |
| Segredo vazado | O processo não usa nenhum segredo: só o token temporário que o GitHub cria a cada execução |
| DLL plantada na pasta Downloads | C++ dentro do `.exe` e `/DEPENDENTLOADFLAG:0x800` (`.cargo/config.toml`) |

O que continua em aberto:
- O `.exe` não tem assinatura digital, então o Windows avisa que o editor é desconhecido.
- O Pluma ainda não se atualiza sozinho.
- Quem controla a conta do GitHub controla o download: use verificação em duas etapas.
- O GitHub Pages não permite cabeçalhos próprios, então a página pode ser aberta dentro de outra. Ela não tem login nem formulário a explorar.

## Uma vez só, no GitHub

1. **Settings > Pages > Source:** GitHub Actions.
2. **Settings > General > Releases:** ligar versões imutáveis (a etiqueta e os arquivos publicados não mudam mais).
3. **Settings > Advanced Security:** ligar o aviso privado de falhas e a proteção contra envio de segredos.

Endereço próprio (opcional): informar o domínio em Settings > Pages **antes** de criar o CNAME `pluma` → `murilomfs.github.io`. Se a página for desligada, apagar o CNAME.

## Publicar uma versão

1. Subir a versão em `Cargo.toml`, `Cargo.lock` e `app/pluma.rc`.
2. `git tag vX.Y.Z` e `git push origin vX.Y.Z`.

A página é remontada sozinha com a versão, o tamanho e o SHA-256 novos. Para republicar só a página: Actions > Publicar página > Run workflow.

## Ver a página neste PC

```powershell
node site/montar.mjs v0.4.18 dist/Pluma.exe
```

O resultado fica em `site/pronto/index.html`.
