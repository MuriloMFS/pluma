// Monta a página em site/pronto com a versão, o tamanho e o SHA-256 do arquivo publicado.
// Uso: node site/montar.mjs <vX.Y.Z> <Pluma.exe>
import { createHash } from 'node:crypto';
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const [etiqueta, exe] = process.argv.slice(2);
if (!/^v\d+\.\d+\.\d+$/.test(etiqueta || '') || !exe) throw new Error('uso: montar.mjs <vX.Y.Z> <Pluma.exe>');
const aqui = dirname(fileURLToPath(import.meta.url)), pronto = join(aqui, 'pronto'), dados = readFileSync(exe);
const troca = {
  VERSAO: etiqueta.slice(1),
  TAMANHO: (dados.length / 1048576).toLocaleString('pt-BR', { maximumFractionDigits: 1 }) + ' MB',
  SHA256: createHash('sha256').update(dados).digest('hex'),
  // endereço da versão exata: o arquivo baixado é sempre o do SHA-256 mostrado
  BAIXAR: `https://github.com/MuriloMFS/pluma/releases/download/${etiqueta}/Pluma.exe`,
};
const html = readFileSync(join(aqui, 'index.html'), 'utf8').replace(/\{\{(\w+)\}\}/g, (tudo, nome) => {
  if (!(nome in troca)) throw new Error('marca desconhecida: ' + tudo);
  return troca[nome];
});
rmSync(pronto, { recursive: true, force: true });
mkdirSync(pronto, { recursive: true });
writeFileSync(join(pronto, 'index.html'), html);
for (const nome of ['site.css', 'img']) cpSync(join(aqui, nome), join(pronto, nome), { recursive: true });
console.log(`página pronta: ${troca.VERSAO}, ${troca.TAMANHO}, ${troca.SHA256}`);
