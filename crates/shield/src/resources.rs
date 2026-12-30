//! Neutralizadores e substitutos embutidos (código próprio, em `resources/`).

use adblock::resources::{MimeType, PermissionMask, Resource, ResourceType};

const SCRIPTLETS: &str = include_str!("../resources/scriptlets.js");
const STUBS: &str = include_str!("../resources/stubs.js");

/// Permissão exigida pelos neutralizadores `trusted-*`.
pub const TRUSTED: PermissionMask = PermissionMask::from_bits(1);

pub fn base64_encode(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { A[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    out
}

pub fn base64_decode(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in text.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        acc = acc << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

/// Separa um arquivo em blocos `/// nomes...` + corpo.
fn blocks(text: &str) -> Vec<(Vec<&str>, String)> {
    let mut out: Vec<(Vec<&str>, String)> = Vec::new();
    for line in text.lines() {
        if let Some(names) = line.strip_prefix("/// ") {
            out.push((names.split_whitespace().collect(), String::new()));
        } else if let Some((_, body)) = out.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}

fn function_name(body: &str) -> Option<&str> {
    body.strip_prefix("function ")?.split('(').next()
}

/// Todos os recursos para o motor. As dependências são descobertas pelo uso:
/// um bloco que chama a função de outro bloco depende dele.
pub fn all() -> Vec<Resource> {
    let scriptlets = blocks(SCRIPTLETS);
    let helpers: Vec<(String, String)> = scriptlets
        .iter()
        .filter(|(n, _)| n[0].ends_with(".fn"))
        .filter_map(|(n, b)| Some((n[0].to_string(), function_name(b)?.to_string())))
        .collect();
    let mut out: Vec<Resource> = scriptlets
        .into_iter()
        .map(|(names, body)| {
            let body = body.trim().to_string();
            let trusted = names[0].starts_with('!');
            let name = names[0].trim_start_matches('!').to_string();
            let helper = name.ends_with(".fn");
            let deps = helpers.iter().filter(|(n, f)| *n != name && body.contains(&format!("{f}("))).map(|(n, _)| n.clone()).collect();
            Resource {
                aliases: names[1..].iter().map(|s| s.to_string()).collect(),
                kind: ResourceType::Mime(if helper { MimeType::FnJavascript } else { MimeType::ApplicationJavascript }),
                content: base64_encode(body.as_bytes()),
                dependencies: deps,
                permission: if trusted { TRUSTED } else { PermissionMask::default() },
                name,
            }
        })
        .collect();
    out.extend(blocks(STUBS).into_iter().map(|(names, body)| file(&names, MimeType::ApplicationJavascript, body.trim().as_bytes())));
    // GIF e PNG transparentes de 1×1 (os tamanhos 2×2/32×32 só evitam a checagem "carregou?").
    let gif = base64_decode("R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7");
    let png = base64_decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==");
    out.push(file(&["1x1.gif", "1x1-transparent.gif"], MimeType::ImageGif, &gif));
    out.push(file(&["2x2.png", "2x2-transparent.png", "3x2.png", "3x2-transparent.png", "32x32.png", "32x32-transparent.png"], MimeType::ImagePng, &png));
    out.push(file(&["noop.txt", "nooptext", "empty", "none"], MimeType::TextPlain, b""));
    out.push(file(&["noop.css", "noopcss", "blank-css"], MimeType::TextCss, b""));
    out.push(file(&["noop.json", "noopjson"], MimeType::ApplicationJson, b"{}"));
    out.push(file(&["noop.html", "noopframe", "blank-html"], MimeType::TextHtml, b"<!doctype html><html><head></head><body></body></html>"));
    out.push(file(&["noop-0.1s.mp3", "noopmp3-0.1s", "blank-mp3"], MimeType::AudioMp3, &silent_wav()));
    out.push(file(&["noop-vast2.xml", "noopvast-2.0"], MimeType::TextXml, b"<VAST version=\"2.0\"></VAST>"));
    out.push(file(&["noop-vast3.xml", "noopvast-3.0"], MimeType::TextXml, b"<VAST version=\"3.0\"></VAST>"));
    out.push(file(&["noop-vast4.xml", "noopvast-4.0"], MimeType::TextXml, b"<VAST version=\"4.0\"></VAST>"));
    out.push(file(&["noop-vmap1.xml", "noopvmap-1.0"], MimeType::TextXml, b"<vmap:VMAP xmlns:vmap=\"http://www.iab.net/videosuite/vmap\" version=\"1.0\"></vmap:VMAP>"));
    out
}

fn file(names: &[&str], kind: MimeType, body: &[u8]) -> Resource {
    Resource {
        name: names[0].to_string(),
        aliases: names[1..].iter().map(|s| s.to_string()).collect(),
        kind: ResourceType::Mime(kind),
        content: base64_encode(body),
        dependencies: vec![],
        permission: PermissionMask::default(),
    }
}

/// 0,1 s de silêncio (WAV 8 kHz mono): o player identifica pelo conteúdo, não pela extensão.
fn silent_wav() -> Vec<u8> {
    let n = 800u32;
    let mut v = Vec::with_capacity(44 + n as usize);
    v.extend(b"RIFF");
    v.extend((36 + n).to_le_bytes());
    v.extend(b"WAVEfmt ");
    v.extend(16u32.to_le_bytes());
    v.extend([1, 0, 1, 0]);
    v.extend(8000u32.to_le_bytes());
    v.extend(8000u32.to_le_bytes());
    v.extend([1, 0, 8, 0]);
    v.extend(b"data");
    v.extend(n.to_le_bytes());
    v.resize(44 + n as usize, 128);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_roundtrip() {
        for s in ["", "f", "fo", "foo", "foob", "fooba", "foobar"] {
            assert_eq!(base64_decode(&base64_encode(s.as_bytes())), s.as_bytes());
        }
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"f"), "Zg==");
    }

    #[test]
    fn scriptlets_have_function_bodies_and_unique_names() {
        let mut seen = std::collections::HashSet::new();
        for r in all() {
            for n in std::iter::once(&r.name).chain(&r.aliases) {
                assert!(seen.insert(n.clone()), "nome repetido: {n}");
            }
        }
        for (names, body) in blocks(SCRIPTLETS) {
            assert!(function_name(&body).is_some(), "{names:?} precisa começar com function");
        }
        let all = all();
        let set = all.iter().find(|r| r.name == "set-constant.js").unwrap();
        assert!(set.dependencies.contains(&"lib.fn".to_string()) && set.dependencies.contains(&"set-constant-core.fn".to_string()));
    }
}
