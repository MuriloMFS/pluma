//! Junta duas edições do mesmo arquivo JSON feitas a partir de um conteúdo comum.
//!
//! Cada janela do Pluma tem a sua cópia em memória. Gravar o arquivo inteiro apagaria o que a
//! outra janela fez; aqui aplicamos só o que esta janela mudou (`base` → `mine`) sobre o que está
//! no disco (`theirs`).

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};

/// Contadores: as duas partes somam.
const COUNTERS: [&str; 1] = ["blocked_total"];

pub fn merge(base: &Value, mine: &Value, theirs: &Value) -> Value {
    if mine == base || mine == theirs {
        return theirs.clone();
    }
    if theirs == base {
        return mine.clone();
    }
    match (mine, theirs) {
        (Value::Object(m), Value::Object(t)) => Value::Object(objects(base.as_object().unwrap_or(&Map::new()), m, t)),
        (Value::Array(m), Value::Array(t)) => {
            let b = base.as_array().map_or(&[][..], Vec::as_slice);
            match (keys(b), keys(m), keys(t)) {
                (Some(kb), Some(km), Some(kt)) => Value::Array(lists((b, &kb), (m, &km), (t, &kt))),
                _ => mine.clone(),
            }
        }
        _ => mine.clone(),
    }
}

/// Um campo ou item, com ausência contando como valor. None = não existe no resultado.
fn slot(base: Option<&Value>, mine: Option<&Value>, theirs: Option<&Value>) -> Option<Value> {
    match (base, mine, theirs) {
        (_, None, None) => None,
        (None, Some(v), None) | (None, None, Some(v)) => Some(v.clone()),
        // Uma parte apagou: continua apagado, a não ser que a outra tenha mexido nele depois.
        (Some(b), Some(m), None) => (m != b).then(|| m.clone()),
        (Some(_), None, Some(_)) => None,
        (b, Some(m), Some(t)) => Some(merge(b.unwrap_or(&Value::Null), m, t)),
    }
}

fn objects(base: &Map<String, Value>, mine: &Map<String, Value>, theirs: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    for k in theirs.keys().chain(mine.keys().filter(|k| !theirs.contains_key(*k))) {
        let (b, m, t) = (base.get(k), mine.get(k), theirs.get(k));
        if let (true, Some(b), Some(m), Some(t)) = (COUNTERS.contains(&k.as_str()), b.and_then(Value::as_u64), m.and_then(Value::as_u64), t.and_then(Value::as_u64)) {
            out.insert(k.clone(), (t + m.saturating_sub(b)).into());
        } else if let Some(v) = slot(b, m, t) {
            out.insert(k.clone(), v);
        }
    }
    out
}

/// O que identifica cada item: o texto, o `id` ou o endereço. None = lista sem identidade.
fn keys(items: &[Value]) -> Option<Vec<String>> {
    let mut seen = HashSet::new();
    let out: Vec<String> = items
        .iter()
        .map(|v| match v {
            Value::String(s) => Some(s.clone()),
            Value::Object(o) => match (o.get("id"), o.get("url")) {
                (Some(id), _) => Some(id.to_string()),
                (None, Some(url)) => Some(url.to_string()),
                _ => None,
            },
            _ => None,
        })
        .collect::<Option<_>>()?;
    out.iter().all(|k| seen.insert(k.clone())).then_some(out)
}

type Keyed<'a> = (&'a [Value], &'a [String]);

fn lists(base: Keyed, mine: Keyed, theirs: Keyed) -> Vec<Value> {
    fn index<'a>((v, k): Keyed<'a>) -> HashMap<&'a str, &'a Value> {
        k.iter().map(String::as_str).zip(v).collect()
    }
    let (b, m, t) = (index(base), index(mine), index(theirs));
    // Vale a ordem de quem reordenou; sem isso, a do disco. O que só o outro lado tem entra
    // depois do vizinho que tinha lá.
    let common = |k: &&String| b.contains_key(k.as_str()) && m.contains_key(k.as_str());
    let moved = !base.1.iter().filter(common).eq(mine.1.iter().filter(common));
    let (first, second) = if moved { (mine.1, theirs.1) } else { (theirs.1, mine.1) };
    let present: HashSet<&str> = first.iter().map(String::as_str).collect();
    // Itens novos agrupados pelo vizinho anterior (None = começo da lista).
    let mut after: HashMap<Option<&str>, Vec<&str>> = HashMap::new();
    let mut anchor = None;
    for k in second {
        if present.contains(k.as_str()) {
            anchor = Some(k.as_str());
        } else {
            after.entry(anchor).or_default().push(k);
        }
    }
    let mut order: Vec<&str> = after.remove(&None).unwrap_or_default();
    for k in first {
        order.push(k);
        order.extend(after.remove(&Some(k.as_str())).unwrap_or_default());
    }
    order.into_iter().filter_map(|k| slot(b.get(k).copied(), m.get(k).copied(), t.get(k).copied())).collect()
}

/// Número novo para um item, que outra janela não vá usar também: hora e processo.
/// Cabe com folga nos números exatos do JavaScript (2^53).
pub fn unique_id(biggest: u64) -> u64 {
    let ms = std::time::SystemTime::now().duration_since(std::time::SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    (ms * 1000 + std::process::id() as u64 % 1000).max(biggest + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ids(v: &Value) -> Vec<u64> {
        v.as_array().unwrap().iter().map(|x| x["id"].as_u64().unwrap()).collect()
    }

    #[test]
    fn both_sides_add_edit_and_remove() {
        let base = json!([{"id":1,"t":"a"},{"id":2,"t":"b"},{"id":3,"t":"c"}]);
        let mine = json!([{"id":1,"t":"A"},{"id":3,"t":"c"},{"id":10,"t":"meu"}]);
        let theirs = json!([{"id":1,"t":"a"},{"id":2,"t":"b"},{"id":3,"t":"C"},{"id":20,"t":"deles"}]);
        let r = merge(&base, &mine, &theirs);
        assert_eq!(r[0]["t"], "A");
        assert_eq!(r[1], json!({"id":3,"t":"C"}));
        let mut got = ids(&r);
        got.sort();
        assert_eq!(got, [1, 3, 10, 20]);
    }

    #[test]
    fn cleared_list_does_not_come_back() {
        let base = json!({"entries":[{"url":"a","v":1},{"url":"b","v":1}]});
        let mine = json!({"entries":[{"url":"a","v":1},{"url":"b","v":1},{"url":"nova","v":1}]});
        assert_eq!(merge(&base, &mine, &json!({"entries":[]})), json!({"entries":[{"url":"nova","v":1}]}));
        // E o contrário: quem limpa não apaga o que não viu.
        assert_eq!(merge(&base, &json!({"entries":[]}), &mine), json!({"entries":[{"url":"nova","v":1}]}));
    }

    #[test]
    fn order_follows_who_moved() {
        let base = json!([{"id":1},{"id":2},{"id":3}]);
        let mine = json!([{"id":3},{"id":1},{"id":2}]);
        let theirs = json!([{"id":1},{"id":9},{"id":2},{"id":3}]);
        assert_eq!(ids(&merge(&base, &mine, &theirs)), [3, 1, 9, 2]);
        assert_eq!(ids(&merge(&base, &theirs, &mine)), [3, 1, 9, 2]);
    }

    #[test]
    fn settings_merge_by_field() {
        let base = json!({"zoom":1.0,"lang":"pt","sites":["a","b"],"blocked_total":10});
        let mine = json!({"zoom":1.1,"lang":"pt","sites":["a","b","c"],"blocked_total":15});
        let theirs = json!({"zoom":1.0,"lang":"en","sites":["b"],"blocked_total":12});
        assert_eq!(merge(&base, &mine, &theirs), json!({"zoom":1.1,"lang":"en","sites":["b","c"],"blocked_total":17}));
    }

    #[test]
    fn unreadable_other_side_loses() {
        assert_eq!(merge(&json!({"a":1}), &json!({"a":2}), &Value::Null), json!({"a":2}));
    }
}
