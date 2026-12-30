# Segurança

Achou uma falha no Pluma ou na página de download? Não abra uma issue pública: use **Security > Report a vulnerability** neste repositório.

Baixe o Pluma só pela página oficial ou pelos [Releases](https://github.com/MuriloMFS/pluma/releases). Para conferir o arquivo, compare o SHA-256 com o da página:

```powershell
Get-FileHash .\Pluma.exe
```

Cada versão é compilada pelo GitHub a partir deste código, com comprovante de origem:

```powershell
gh attestation verify .\Pluma.exe --repo MuriloMFS/pluma
```
