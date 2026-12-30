//! Favoritos em árvore, como nos outros navegadores: "Barra de favoritos", "Outros favoritos"
//! e pastas; e importação do Firefox, Chrome, Edge, Brave, Opera e de arquivos HTML.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Pasta raiz mostrada na barra.
pub const BAR: u64 = 0;
/// Pasta raiz "Outros favoritos" (fora do alcance dos ids comuns).
pub const OTHER: u64 = 4_000_000_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: u64,
    /// Vazio nas pastas.
    #[serde(default)]
    pub url: String,
    pub title: String,
    /// Ícone guardado por versões antigas (hoje vem do cache por site).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub favicon: Option<String>,
    /// `BAR`, `OTHER` ou o id de uma pasta. Ausente (versões antigas) = barra.
    #[serde(default)]
    pub parent: u64,
    #[serde(default)]
    pub folder: bool,
}

/// A ordem entre irmãos é a ordem na lista.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Bookmarks {
    pub items: Vec<Bookmark>,
}

/// Nó lido de outro navegador.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Link { title: String, url: String },
    Folder { title: String, children: Vec<Node> },
}

/// Favoritos de outro navegador, já separados pelas raízes.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Imported {
    pub bar: Vec<Node>,
    pub other: Vec<Node>,
}

impl Bookmarks {
    fn next_id(&self) -> u64 {
        // Único também entre janelas: elas juntam as listas pelo id.
        crate::merge::unique_id(self.items.iter().map(|b| b.id).max().unwrap_or(0))
    }

    pub fn get(&self, id: u64) -> Option<&Bookmark> {
        self.items.iter().find(|b| b.id == id)
    }

    pub fn find_url(&self, url: &str) -> Option<&Bookmark> {
        self.items.iter().find(|b| !b.folder && b.url == url)
    }

    fn is_folder(&self, id: u64) -> bool {
        id == BAR || id == OTHER || self.get(id).is_some_and(|b| b.folder)
    }

    fn push(&mut self, title: &str, url: &str, parent: u64, folder: bool) -> u64 {
        let id = self.next_id();
        let title = if title.trim().is_empty() { url } else { title.trim() };
        let parent = if self.is_folder(parent) { parent } else { BAR };
        self.items.push(Bookmark { id, url: url.into(), title: title.chars().take(300).collect(), favicon: None, parent, folder });
        id
    }

    pub fn add(&mut self, title: &str, url: &str, parent: u64) -> u64 {
        self.push(title, url, parent, false)
    }

    pub fn add_folder(&mut self, title: &str, parent: u64) -> u64 {
        self.push(title, "", parent, true)
    }

    /// Remove o item; uma pasta leva junto tudo o que há dentro dela.
    pub fn remove(&mut self, id: u64) {
        let mut gone = vec![id];
        let mut i = 0;
        while i < gone.len() {
            let p = gone[i];
            gone.extend(self.items.iter().filter(|b| b.parent == p && b.id != p).map(|b| b.id).filter(|c| !gone.contains(c)).collect::<Vec<_>>());
            i += 1;
        }
        self.items.retain(|b| !gone.contains(&b.id));
    }

    /// Edita nome e endereço (vazios são ignorados).
    pub fn edit(&mut self, id: u64, title: &str, url: &str) {
        if let Some(b) = self.items.iter_mut().find(|b| b.id == id) {
            if !title.trim().is_empty() {
                b.title = title.trim().chars().take(300).collect();
            }
            if !b.folder && !url.trim().is_empty() {
                b.url = url.trim().to_string();
            }
        }
    }

    /// `inner` está dentro de `folder` (ou é ela mesma)?
    fn inside(&self, mut inner: u64, folder: u64) -> bool {
        for _ in 0..=self.items.len() {
            if inner == folder {
                return true;
            }
            match self.get(inner) {
                Some(b) => inner = b.parent,
                None => return false,
            }
        }
        true // ciclo: trata como dentro, para não piorar
    }

    /// Leva o item para a pasta `parent`, antes de `before` (ou no fim).
    pub fn move_to(&mut self, id: u64, parent: u64, before: Option<u64>) {
        if !self.is_folder(parent) || self.inside(parent, id) || before == Some(id) {
            return;
        }
        let Some(i) = self.items.iter().position(|b| b.id == id) else { return };
        let mut b = self.items.remove(i);
        b.parent = parent;
        let at = before.and_then(|t| self.items.iter().position(|x| x.id == t && x.parent == parent)).unwrap_or(self.items.len());
        self.items.insert(at, b);
    }

    /// Junta favoritos de outro navegador. Repetidos (mesmo endereço na mesma pasta) não entram
    /// de novo, então importar duas vezes não duplica. Devolve quantos links entraram.
    ///
    /// Como no Chrome e no Firefox: se a barra já tem favoritos, tudo entra numa pasta `folder`
    /// na barra (ex.: "Do Firefox"), para não espalhar centenas de itens no meio dos que já estavam.
    pub fn import(&mut self, from: &Imported, folder: &str) -> usize {
        if !self.items.iter().any(|b| b.parent == BAR) {
            return self.import_into(&from.bar, BAR) + self.import_into(&from.other, OTHER);
        }
        // Endereços que já estão em qualquer lugar não entram de novo (reimportar não duplica).
        fn fresh(nodes: &[Node], known: &std::collections::HashSet<String>) -> Vec<Node> {
            nodes
                .iter()
                .filter_map(|n| match n {
                    Node::Link { url, .. } => (!known.contains(url)).then(|| n.clone()),
                    Node::Folder { title, children } => {
                        let children = fresh(children, known);
                        (!children.is_empty()).then(|| Node::Folder { title: title.clone(), children })
                    }
                })
                .collect()
        }
        let known = self.items.iter().filter(|b| !b.folder).map(|b| b.url.clone()).collect();
        let all = fresh(&from.bar.iter().chain(&from.other).cloned().collect::<Vec<_>>(), &known);
        if all.is_empty() {
            return 0;
        }
        self.import_into(&[Node::Folder { title: folder.to_string(), children: all }], BAR)
    }

    fn import_into(&mut self, nodes: &[Node], parent: u64) -> usize {
        let mut n = 0;
        for node in nodes {
            match node {
                Node::Link { title, url } => {
                    if !self.items.iter().any(|b| b.parent == parent && !b.folder && b.url == *url) {
                        self.add(title, url, parent);
                        n += 1;
                    }
                }
                Node::Folder { title, children } => {
                    let same = self.items.iter().find(|b| b.parent == parent && b.folder && b.title == *title).map(|b| b.id);
                    let id = same.unwrap_or_else(|| self.add_folder(title, parent));
                    n += self.import_into(children, id);
                }
            }
        }
        n
    }
}

// =====================================================================
// Leitura de outros navegadores
// =====================================================================

fn web(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

/// Arquivo `Bookmarks` do Chrome, Edge, Brave e Opera (JSON).
pub fn parse_chromium(text: &str) -> Option<Imported> {
    fn nodes(v: &Value) -> Vec<Node> {
        let text = |n: &Value, k: &str| n[k].as_str().unwrap_or("").to_string();
        v["children"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|n| match n["type"].as_str()? {
                "url" => web(&text(n, "url")).then(|| Node::Link { title: text(n, "name"), url: text(n, "url") }),
                "folder" => Some(Node::Folder { title: text(n, "name"), children: nodes(n) }),
                _ => None,
            })
            .collect()
    }
    let v: Value = serde_json::from_str(text).ok()?;
    let roots = v.get("roots")?;
    let mut other = nodes(&roots["other"]);
    other.extend(nodes(&roots["synced"]));
    Some(Imported { bar: nodes(&roots["bookmark_bar"]), other })
}

/// Cópia de segurança do Firefox (JSON já descomprimido).
pub fn parse_firefox(text: &str) -> Option<Imported> {
    fn nodes(v: &Value) -> Vec<Node> {
        v["children"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|n| {
                let title = n["title"].as_str().unwrap_or("").to_string();
                match n["type"].as_str()? {
                    "text/x-moz-place" => n["uri"].as_str().filter(|u| web(u)).map(|u| Node::Link { title, url: u.to_string() }),
                    "text/x-moz-place-container" => Some(Node::Folder { title, children: nodes(n) }),
                    _ => None, // separadores
                }
            })
            .collect()
    }
    let v: Value = serde_json::from_str(text).ok()?;
    let mut out = Imported::default();
    for root in v["children"].as_array()? {
        match root["root"].as_str().unwrap_or("") {
            "toolbarFolder" => out.bar = nodes(root),
            "bookmarksMenuFolder" | "unfiledBookmarksFolder" | "mobileFolder" => out.other.extend(nodes(root)),
            _ => {} // etiquetas
        }
    }
    Some(out)
}

/// Descomprime `mozLz4` (cabeçalho de 12 bytes + um bloco LZ4), o formato das cópias do Firefox.
pub fn unpack_mozlz4(data: &[u8]) -> Option<Vec<u8>> {
    let rest = data.strip_prefix(b"mozLz40\0")?;
    let (size, src) = rest.split_first_chunk::<4>()?;
    let size = u32::from_le_bytes(*size) as usize;
    if size > 256 * 1024 * 1024 {
        return None;
    }
    let mut out = Vec::with_capacity(size);
    let mut i = 0;
    // Comprimentos ≥ 15 continuam em bytes extras, até vir um diferente de 255.
    let extra = |i: &mut usize, base: usize| -> Option<usize> {
        let mut n = base;
        if base == 15 {
            loop {
                let b = *src.get(*i)?;
                *i += 1;
                n += b as usize;
                if b != 255 {
                    break;
                }
            }
        }
        Some(n)
    };
    while i < src.len() {
        let token = src[i];
        i += 1;
        let lit = extra(&mut i, (token >> 4) as usize)?;
        out.extend_from_slice(src.get(i..i + lit)?);
        i += lit;
        if i >= src.len() {
            break; // o último bloco só tem literais
        }
        let off = u16::from_le_bytes([*src.get(i)?, *src.get(i + 1)?]) as usize;
        i += 2;
        let len = extra(&mut i, (token & 15) as usize)? + 4;
        let start = out.len().checked_sub(off).filter(|_| off > 0)?;
        if out.len() + len > size {
            return None;
        }
        for k in 0..len {
            out.push(out[start + k]); // pode se sobrepor: byte a byte
        }
    }
    (out.len() == size).then_some(out)
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&")
}

/// Arquivo HTML exportado por qualquer navegador (formato Netscape).
pub fn parse_html(text: &str) -> Option<Imported> {
    if !text.to_ascii_uppercase().contains("<DL") {
        return None;
    }
    // (título, é a pasta da barra?, filhos)
    let mut stack: Vec<(String, bool, Vec<Node>)> = vec![(String::new(), false, Vec::new())];
    let mut pending: Option<(String, bool)> = None;
    let mut bar = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find('<') {
        rest = &rest[i + 1..];
        let Some(end) = rest.find('>') else { break };
        let tag = &rest[..end];
        let name = tag.split(|c: char| c.is_whitespace()).next().unwrap_or("").to_ascii_uppercase();
        rest = &rest[end + 1..];
        let inner = || unescape(rest[..rest.find('<').unwrap_or(rest.len())].trim());
        match name.as_str() {
            "H3" => pending = Some((inner(), tag.to_ascii_uppercase().contains("PERSONAL_TOOLBAR_FOLDER=\"TRUE\""))),
            "A" => {
                let up = tag.to_ascii_uppercase();
                let url = up.find("HREF=\"").and_then(|p| tag[p + 6..].split('"').next()).map(unescape).unwrap_or_default();
                if web(&url) {
                    stack.last_mut()?.2.push(Node::Link { title: inner(), url });
                }
            }
            "DL" => {
                let (title, is_bar) = pending.take().unwrap_or_default();
                stack.push((title, is_bar, Vec::new()));
            }
            "/DL" if stack.len() > 1 => {
                let (title, is_bar, children) = stack.pop()?;
                if is_bar {
                    bar = children;
                } else if title.is_empty() {
                    stack.last_mut()?.2.extend(children);
                } else {
                    stack.last_mut()?.2.push(Node::Folder { title, children });
                }
            }
            _ => {}
        }
    }
    let mut other = Vec::new();
    for (_, _, children) in stack {
        other.extend(children);
    }
    Some(Imported { bar, other })
}

/// Navegadores de onde dá para importar neste computador: (id, nome, arquivo).
/// Um item por perfil, com a conta ou o nome do perfil quando há mais de um (como no Chrome e no Firefox).
pub fn sources() -> Vec<(String, String, PathBuf)> {
    let dir = |var: &str| std::env::var_os(var).map(PathBuf::from).unwrap_or_default();
    let (roaming, local) = (dir("APPDATA"), dir("LOCALAPPDATA"));
    let mut out = Vec::new();
    // Firefox: a cópia de segurança mais recente de cada perfil (o Firefox faz uma por dia).
    let mut profiles: Vec<(PathBuf, PathBuf)> = subdirs(&roaming.join(r"Mozilla\Firefox\Profiles"))
        .into_iter()
        .filter_map(|p| newest(files(&p.join("bookmarkbackups")).into_iter().filter(|f| f.extension().is_some_and(|e| e == "jsonlz4"))).map(|f| (p, f)))
        .collect();
    profiles.sort_by_key(|(_, f)| std::cmp::Reverse(modified(f)));
    let many = profiles.len() > 1;
    for (p, f) in profiles {
        let folder = file_name(&p);
        // "xxxxxxxx.default-release" → "default-release"
        let label = folder.split_once('.').map_or(folder.as_str(), |(_, n)| n).to_string();
        out.push((format!("firefox:{folder}"), if many { format!("Firefox — {label}") } else { "Firefox".into() }, f));
    }
    for (id, name, base) in [
        ("chrome", "Google Chrome", local.join(r"Google\Chrome\User Data")),
        ("edge", "Microsoft Edge", local.join(r"Microsoft\Edge\User Data")),
        ("brave", "Brave", local.join(r"BraveSoftware\Brave-Browser\User Data")),
        ("opera", "Opera", roaming.join(r"Opera Software\Opera Stable")),
    ] {
        let mut found: Vec<PathBuf> = subdirs(&base).into_iter().chain([base.clone()]).filter(|p| p.join("Bookmarks").is_file()).collect();
        found.sort_by_key(|p| std::cmp::Reverse(modified(&p.join("Bookmarks"))));
        let many = found.len() > 1;
        for p in found {
            let label = if many { format!("{name} — {}", chromium_account(&base, &p)) } else { name.to_string() };
            out.push((format!("{id}:{}", file_name(&p)), label, p.join("Bookmarks")));
        }
    }
    out
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn modified(p: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// Como o perfil aparece para o usuário: o e-mail da conta conectada ou o nome dado ao perfil.
fn chromium_account(base: &Path, profile: &Path) -> String {
    let json = |f: PathBuf| std::fs::read_to_string(f).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    let email = json(profile.join("Preferences")).and_then(|v| v["account_info"].as_array()?.iter().find_map(|a| a["email"].as_str().filter(|e| !e.is_empty()).map(String::from)));
    let named = || json(base.join("Local State")).and_then(|v| v["profile"]["info_cache"][file_name(profile)]["name"].as_str().map(String::from));
    email.or_else(named).unwrap_or_else(|| file_name(profile))
}

/// Lê o arquivo de um navegador (ou um HTML exportado).
pub fn read(path: &Path) -> Option<Imported> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.starts_with(b"mozLz40\0") {
        return parse_firefox(&String::from_utf8(unpack_mozlz4(&bytes)?).ok()?);
    }
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');
    if text.trim_start().starts_with('{') {
        return parse_chromium(text).or_else(|| parse_firefox(text));
    }
    parse_html(text)
}

fn list(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect()
}

fn subdirs(dir: &Path) -> Vec<PathBuf> {
    list(dir).into_iter().filter(|p| p.is_dir()).collect()
}

fn files(dir: &Path) -> Vec<PathBuf> {
    list(dir).into_iter().filter(|p| p.is_file()).collect()
}

fn newest(it: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    it.max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(t: &str, u: &str) -> Node {
        Node::Link { title: t.into(), url: u.into() }
    }

    #[test]
    fn old_flat_file_goes_to_the_bar() {
        let b: Bookmarks = serde_json::from_str(r#"[{"id":1,"url":"https://a.com/","title":"A","favicon":null}]"#).unwrap();
        assert_eq!((b.items[0].parent, b.items[0].folder), (BAR, false));
    }

    #[test]
    fn folders_move_and_remove() {
        let mut b = Bookmarks::default();
        let f = b.add_folder("Pasta", BAR);
        let g = b.add_folder("Dentro", f);
        let a = b.add("A", "https://a.com/", BAR);
        let c = b.add("C", "https://c.com/", BAR);
        b.move_to(c, BAR, Some(a));
        let bar: Vec<_> = b.items.iter().filter(|x| x.parent == BAR).map(|x| x.id).collect();
        assert_eq!(bar, [f, c, a]);
        b.move_to(a, g, None);
        assert_eq!(b.get(a).unwrap().parent, g);
        b.move_to(f, g, None);
        assert_eq!(b.get(f).unwrap().parent, BAR, "pasta não entra nela mesma");
        b.move_to(c, 999, None);
        assert_eq!(b.get(c).unwrap().parent, BAR, "pasta inexistente");
        b.remove(f);
        assert_eq!(b.items.iter().map(|x| x.id).collect::<Vec<_>>(), [c], "leva o conteúdo junto");
    }

    #[test]
    fn import_twice_does_not_duplicate() {
        let i = Imported { bar: vec![link("A", "https://a.com/"), Node::Folder { title: "P".into(), children: vec![link("B", "https://b.com/")] }], other: vec![link("C", "https://c.com/")] };
        let mut b = Bookmarks::default();
        assert_eq!(b.import(&i, "Do X"), 3);
        assert_eq!(b.import(&i, "Do X"), 0);
        assert_eq!(b.items.len(), 4);
        assert_eq!(b.find_url("https://c.com/").unwrap().parent, OTHER);
    }

    #[test]
    fn import_into_a_folder_when_the_bar_has_bookmarks() {
        let mut b = Bookmarks::default();
        b.add("Meu", "https://meu.com/", BAR);
        let i = Imported { bar: vec![link("A", "https://a.com/")], other: vec![link("C", "https://c.com/")] };
        assert_eq!(b.import(&i, "Do Firefox"), 2);
        assert_eq!(b.import(&i, "Do Firefox"), 0, "de novo não duplica");
        let f = b.items.iter().find(|x| x.folder && x.title == "Do Firefox").unwrap().id;
        assert_eq!(b.items.iter().filter(|x| x.parent == BAR).count(), 2, "o que já estava + a pasta");
        assert_eq!((b.find_url("https://a.com/").unwrap().parent, b.find_url("https://c.com/").unwrap().parent), (f, f));
    }

    #[test]
    fn reads_chromium_and_firefox() {
        let c = r#"{"roots":{"bookmark_bar":{"type":"folder","children":[{"type":"url","name":"A","url":"https://a.com/"},{"type":"folder","name":"P","children":[{"type":"url","name":"J","url":"javascript:1"}]}]},"other":{"children":[{"type":"url","name":"B","url":"https://b.com/"}]}}}"#;
        let want_bar = vec![link("A", "https://a.com/"), Node::Folder { title: "P".into(), children: vec![] }];
        assert_eq!(parse_chromium(c).unwrap(), Imported { bar: want_bar, other: vec![link("B", "https://b.com/")] });
        let f = r#"{"children":[{"root":"toolbarFolder","children":[{"type":"text/x-moz-place","title":"A","uri":"https://a.com/"},{"type":"text/x-moz-place-separator"}]},{"root":"unfiledBookmarksFolder","children":[{"type":"text/x-moz-place","title":"Q","uri":"place:x"}]}]}"#;
        assert_eq!(parse_firefox(f).unwrap(), Imported { bar: vec![link("A", "https://a.com/")], other: vec![] });
    }

    #[test]
    fn unpacks_firefox_backup() {
        // "abcabcabcabcabcX": 3 literais, repetição sobreposta de 12, e um bloco final.
        let mut d = b"mozLz40\0".to_vec();
        d.extend(16u32.to_le_bytes());
        d.extend([0x38, b'a', b'b', b'c', 3, 0, 0x10, b'X']);
        assert_eq!(unpack_mozlz4(&d).unwrap(), b"abcabcabcabcabcX");
        assert!(unpack_mozlz4(&d[..d.len() - 3]).is_none(), "cortado");
        assert!(unpack_mozlz4(b"outra coisa").is_none());
    }

    #[test]
    fn reads_exported_html() {
        let h = "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<DL><p>\n<DT><H3 PERSONAL_TOOLBAR_FOLDER=\"true\">Barra</H3>\n<DL><p>\n<DT><A HREF=\"https://a.com/?x=1&amp;y=2\" ICON=\"data:x\">A &amp; B</A>\n</DL><p>\n<DT><H3>Pasta</H3><DL><p><DT><A HREF=\"https://c.com/\">C</A></DL><p>\n</DL><p>";
        let i = parse_html(h).unwrap();
        assert_eq!(i.bar, [link("A & B", "https://a.com/?x=1&y=2")]);
        assert_eq!(i.other, [Node::Folder { title: "Pasta".into(), children: vec![link("C", "https://c.com/")] }]);
        assert!(parse_html("<html>oi</html>").is_none());
    }
}
