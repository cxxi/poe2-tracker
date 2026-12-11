//! Lecture d'une table Lua littérale (`return { … }`) en JSON : PoB ne publie plus l'arbre des
//! talents qu'en `tree.lua` depuis la 1.0. Une table dont les clés sont 1..n devient une liste,
//! toute autre un objet aux clés texte (comme dans l'ancien `tree.json`).

use serde_json::{Map, Number, Value};

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

pub fn to_json(src: &str) -> Result<Value, String> {
    let mut p = Parser { s: src.as_bytes(), i: 0 };
    p.ws();
    if p.s[p.i..].starts_with(b"return") {
        p.i += 6;
    }
    let v = p.value()?;
    p.ws();
    if p.i < p.s.len() {
        return Err(p.err("fin attendue"));
    }
    Ok(v)
}

impl Parser<'_> {
    fn err(&self, what: &str) -> String {
        format!("tree.lua : {what} à l'octet {}", self.i)
    }

    fn ws(&mut self) {
        loop {
            while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
                self.i += 1;
            }
            if self.s[self.i..].starts_with(b"--") {
                while self.i < self.s.len() && self.s[self.i] != b'\n' {
                    self.i += 1;
                }
            } else {
                return;
            }
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        if self.s.get(self.i) == Some(&c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn value(&mut self) -> Result<Value, String> {
        self.ws();
        match self.s.get(self.i) {
            Some(b'{') => self.table(),
            Some(b'"') | Some(b'\'') => Ok(Value::String(self.string()?)),
            Some(c) if c.is_ascii_digit() || *c == b'-' || *c == b'.' => self.number(),
            Some(c) if c.is_ascii_alphabetic() || *c == b'_' => match self.ident().as_str() {
                "true" => Ok(Value::Bool(true)),
                "false" => Ok(Value::Bool(false)),
                "nil" => Ok(Value::Null),
                _ => Err(self.err("valeur inconnue")),
            },
            _ => Err(self.err("valeur attendue")),
        }
    }

    fn ident(&mut self) -> String {
        let start = self.i;
        while self.i < self.s.len() && (self.s[self.i].is_ascii_alphanumeric() || self.s[self.i] == b'_') {
            self.i += 1;
        }
        String::from_utf8_lossy(&self.s[start..self.i]).into_owned()
    }

    fn number(&mut self) -> Result<Value, String> {
        let start = self.i;
        while self.i < self.s.len() && matches!(self.s[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E' | b'x' | b'X' | b'a'..=b'f' | b'A'..=b'F') {
            // Un « e » suivi d'autre chose qu'un chiffre/signe n'est pas un exposant : on s'arrête.
            self.i += 1;
        }
        let text = std::str::from_utf8(&self.s[start..self.i]).map_err(|_| self.err("nombre"))?;
        if let Ok(n) = text.parse::<i64>() {
            return Ok(Value::Number(n.into()));
        }
        text.parse::<f64>().ok().and_then(Number::from_f64).map(Value::Number).ok_or_else(|| self.err("nombre invalide"))
    }

    fn string(&mut self) -> Result<String, String> {
        let quote = self.s[self.i];
        self.i += 1;
        let mut out = Vec::new();
        while let Some(&c) = self.s.get(self.i) {
            self.i += 1;
            match c {
                c if c == quote => return String::from_utf8(out).map_err(|_| self.err("texte non UTF-8")),
                b'\\' => {
                    let e = *self.s.get(self.i).ok_or_else(|| self.err("échappement"))?;
                    self.i += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'0'..=b'9' => {
                            let mut n = (e - b'0') as u32;
                            for _ in 0..2 {
                                match self.s.get(self.i) {
                                    Some(d) if d.is_ascii_digit() => {
                                        n = n * 10 + (d - b'0') as u32;
                                        self.i += 1;
                                    }
                                    _ => break,
                                }
                            }
                            out.push(n as u8);
                        }
                        other => out.push(other),
                    }
                }
                c => out.push(c),
            }
        }
        Err(self.err("texte non terminé"))
    }

    fn table(&mut self) -> Result<Value, String> {
        self.i += 1; // {
        let mut entries: Vec<(Option<String>, Option<i64>, Value)> = Vec::new();
        let mut next_pos = 1i64;
        loop {
            self.ws();
            if self.eat(b'}') {
                break;
            }
            let c = self.s.get(self.i).copied().ok_or_else(|| self.err("table non terminée"))?;
            let save = self.i;
            if c == b'[' {
                self.i += 1;
                let key = self.value()?;
                if !self.eat(b']') || !self.eat(b'=') {
                    return Err(self.err("clé [..]= attendue"));
                }
                let v = self.value()?;
                match key {
                    Value::Number(n) if n.is_i64() => entries.push((None, n.as_i64(), v)),
                    Value::Number(n) => entries.push((Some(n.to_string()), None, v)),
                    Value::String(s) => entries.push((Some(s), None, v)),
                    _ => return Err(self.err("clé invalide")),
                }
            } else if c.is_ascii_alphabetic() || c == b'_' {
                let id = self.ident();
                if self.eat(b'=') {
                    let v = self.value()?;
                    entries.push((Some(id), None, v));
                } else {
                    self.i = save;
                    let v = self.value()?;
                    entries.push((None, Some(next_pos), v));
                    next_pos += 1;
                }
            } else {
                let v = self.value()?;
                entries.push((None, Some(next_pos), v));
                next_pos += 1;
            }
            if !self.eat(b',') && !self.eat(b';') {
                self.ws();
                if !self.eat(b'}') {
                    return Err(self.err("« , » ou « } » attendu"));
                }
                break;
            }
        }
        let is_list = entries.iter().all(|(k, _, _)| k.is_none()) && {
            let mut idx: Vec<i64> = entries.iter().filter_map(|(_, n, _)| *n).collect();
            idx.sort_unstable();
            idx.iter().enumerate().all(|(k, n)| *n == k as i64 + 1)
        };
        if is_list {
            entries.sort_by_key(|(_, n, _)| *n);
            Ok(Value::Array(entries.into_iter().map(|(_, _, v)| v).collect()))
        } else {
            let mut m = Map::new();
            for (k, n, v) in entries {
                m.insert(k.unwrap_or_else(|| n.unwrap_or_default().to_string()), v);
            }
            Ok(Value::Object(m))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_lua_tables() {
        let v = to_json("return {\n\ta={[1]=\"x\",[2]=\"y\\\"z\"},\n\t[\"b c\"]=-1.5e2, d={[4]={n=true}, [16]=nil}, e={1,2,3}, f={} -- fin\n}").unwrap();
        assert_eq!(v["a"], serde_json::json!(["x", "y\"z"]));
        assert_eq!(v["b c"].as_f64(), Some(-150.0));
        assert_eq!(v["d"]["4"]["n"], Value::Bool(true));
        assert_eq!(v["e"], serde_json::json!([1, 2, 3]));
        assert_eq!(v["f"], serde_json::json!([]));
    }

    /// L'arbre 0.5 publié en Lua et en JSON doit donner la même chose (là où le catalogue lit).
    #[test]
    #[ignore]
    fn tree_lua_matches_json() {
        let base = "https://raw.githubusercontent.com/PathOfBuildingCommunity/PathOfBuilding-PoE2/dev/src/TreeData/0_5";
        let get = |f: &str| ureq::get(&format!("{base}/{f}")).call().unwrap().into_string().unwrap();
        let lua = to_json(&get("tree.lua")).unwrap();
        let json: Value = serde_json::from_str(&get("tree.json")).unwrap();
        assert_eq!(lua["constants"]["orbitRadii"], json["constants"]["orbitRadii"]);
        let (ln, jn) = (lua["nodes"].as_object().unwrap(), json["nodes"].as_object().unwrap());
        assert_eq!(ln.len(), jn.len());
        for (id, n) in jn {
            for k in ["stringId", "name", "group", "orbit", "orbitIndex", "skill", "stats", "connections", "ascendancyName", "isNotable", "isKeystone", "isJewelSocket"] {
                assert_eq!(ln[id][k], n[k], "{id}.{k}");
            }
        }
        for (k, g) in json["groups"].as_array().unwrap().iter().enumerate() {
            assert_eq!(lua["groups"][(k + 1).to_string()]["x"].as_f64(), g["x"].as_f64(), "groupe {k}");
        }
    }
}
