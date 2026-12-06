use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type { Nombre, Texte, Booleen }

pub struct Expression { pub kind: Type, pub c: String }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlType { List, Checklist }

pub fn c_string(s: &str) -> String {
    let mut out = String::from("\"");
    for byte in s.bytes() {
        match byte {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            32..=126 => out.push(byte as char),
            _ => out.push_str(&format!("\\{:03o}", byte)),
        }
    }
    out.push('"');
    out
}

pub fn parse(words: &[String], symbols: &HashMap<String, Type>) -> Result<Expression, String> {
    parse_controls(words, symbols, &HashMap::new())
}

pub fn parse_controls(words: &[String], symbols: &HashMap<String, Type>, controls: &HashMap<String, ControlType>) -> Result<Expression, String> {
    let mut parser = Parser { words, pos: 0, symbols, controls };
    let value = parser.expression(0)?;
    if parser.pos != words.len() { return Err(format!("élément inattendu dans l'expression : {}", words[parser.pos])); }
    Ok(value)
}

struct Parser<'a> { words: &'a [String], pos: usize, symbols: &'a HashMap<String, Type>, controls: &'a HashMap<String, ControlType> }
impl Parser<'_> {
    fn expression(&mut self, minimum: u8) -> Result<Expression, String> {
        let mut left = self.primary()?;
        while let Some(operator) = self.words.get(self.pos).map(String::as_str) {
            let priority = match operator {
                "or" => 1, "and" => 2,
                "==" | "!=" => 3, "<" | "<=" | ">" | ">=" => 4,
                "+" | "-" => 5, "*" | "/" => 6,
                _ => break,
            };
            if priority < minimum { break; }
            let operator = operator.to_owned();
            self.pos += 1;
            let right = self.expression(priority + 1)?;
            let (kind, code) = match operator.as_str() {
                "+" | "-" | "*" | "/" if left.kind == Type::Nombre && right.kind == Type::Nombre =>
                    (Type::Nombre, format!("({} {} {})", left.c, operator, right.c)),
                "and" | "or" if left.kind == Type::Booleen && right.kind == Type::Booleen =>
                    (Type::Booleen, format!("({} {} {})", left.c, if operator == "and" { "&&" } else { "||" }, right.c)),
                "==" | "!=" if left.kind == right.kind => {
                    let code = if left.kind == Type::Texte {
                        format!("(strcmp({}, {}) {} 0)", left.c, right.c, operator)
                    } else { format!("({} {} {})", left.c, operator, right.c) };
                    (Type::Booleen, code)
                }
                "<" | "<=" | ">" | ">=" if left.kind == Type::Nombre && right.kind == Type::Nombre =>
                    (Type::Booleen, format!("({} {} {})", left.c, operator, right.c)),
                _ => return Err(format!("types incompatibles avec l'opérateur {operator}")),
            };
            left = Expression { kind, c: code };
        }
        Ok(left)
    }
    fn primary(&mut self) -> Result<Expression, String> {
        let word = self.words.get(self.pos).ok_or("expression incomplète")?;
        self.pos += 1;
        if ["selected_text", "selected_index", "count"].contains(&word.as_str()) && self.words.get(self.pos).map(String::as_str) == Some("of") {
            if self.words.get(self.pos).map(String::as_str) != Some("of") { return Err(format!("of attendu après {word}")); }
            self.pos += 1;
            let name=self.words.get(self.pos).ok_or("nom de liste attendu")?;
            if !self.controls.contains_key(name) { return Err(format!("liste ou checklist inconnue : {name}")); }
            self.pos += 1;
            return Ok(match word.as_str() {
                "selected_text" => Expression { kind:Type::Texte, c:format!("vex_selected_text(field_{name}, selected_{name}, sizeof(selected_{name}))") },
                "selected_index" => Expression { kind:Type::Nombre, c:format!("((double)SendMessageA(field_{name}, LB_GETCURSEL, 0, 0))") },
                _ => Expression { kind:Type::Nombre, c:format!("((double)SendMessageA(field_{name}, LB_GETCOUNT, 0, 0))") },
            });
        }
        if word == "is_checked" && self.words.get(self.pos).map(String::as_str) == Some("(") {
            if self.words.get(self.pos).map(String::as_str) != Some("(") { return Err("parenthèse ouvrante attendue après is_checked".into()); }
            self.pos+=1;
            let name=self.words.get(self.pos).ok_or("nom de checklist attendu")?;
            if self.controls.get(name) != Some(&ControlType::Checklist) { return Err(format!("checklist inconnue : {name}")); }
            self.pos+=1;
            if self.words.get(self.pos).map(String::as_str) != Some(",") { return Err("virgule attendue dans is_checked".into()); }
            self.pos+=1; let index=self.expression(0)?;
            if index.kind != Type::Nombre { return Err("is_checked attend un indice numérique".into()); }
            if self.words.get(self.pos).map(String::as_str) != Some(")") { return Err("parenthèse fermante attendue après is_checked".into()); }
            self.pos+=1;
            return Ok(Expression { kind:Type::Booleen, c:format!("vex_is_checked(field_{name}, {})",index.c) });
        }
        if word == "file_exists" {
            if self.words.get(self.pos).map(String::as_str) != Some("(") { return Err("parenthèse ouvrante attendue après file_exists".into()); }
            self.pos += 1;
            let path = self.expression(0)?;
            if path.kind != Type::Texte { return Err("file_exists attend un chemin texte".into()); }
            if self.words.get(self.pos).map(String::as_str) != Some(")") { return Err("parenthèse fermante attendue après file_exists".into()); }
            self.pos += 1;
            return Ok(Expression { kind: Type::Booleen, c: format!("vex_file_exists({})",path.c) });
        }
        if word == "collides" {
            if self.words.get(self.pos).map(String::as_str) != Some("(") { return Err("parenthèse ouvrante attendue après collides".into()); }
            self.pos += 1;
            let mut args=Vec::new();
            for i in 0..8 {
                let arg=self.expression(0)?;
                if arg.kind != Type::Nombre { return Err("collides attend huit nombres".into()); }
                args.push(arg.c);
                let expected=if i == 7 { ")" } else { "," };
                if self.words.get(self.pos).map(String::as_str) != Some(expected) { return Err(format!("{expected} attendu dans collides")); }
                self.pos += 1;
            }
            return Ok(Expression { kind: Type::Booleen, c: format!("(({2}) > 0 && ({3}) > 0 && ({6}) > 0 && ({7}) > 0 && ({0}) < ({4}) + ({6}) && ({0}) + ({2}) > ({4}) && ({1}) < ({5}) + ({7}) && ({1}) + ({3}) > ({5}))", args[0],args[1],args[2],args[3],args[4],args[5],args[6],args[7]) });
        }
        if word == "key_down" {
            if self.words.get(self.pos).map(String::as_str) != Some("(") { return Err("parenthèse ouvrante attendue après key_down".into()); }
            self.pos += 1;
            let key = self.words.get(self.pos).and_then(|v| v.strip_prefix('"')).and_then(crate::key_code).ok_or("touche key_down invalide")?;
            self.pos += 1;
            if self.words.get(self.pos).map(String::as_str) != Some(")") { return Err("parenthèse fermante attendue après key_down".into()); }
            self.pos += 1;
            return Ok(Expression { kind: Type::Booleen, c: format!("((GetAsyncKeyState({key}) & 0x8000) != 0)") });
        }
        if word == "(" {
            let result = self.expression(0)?;
            if self.words.get(self.pos).map(String::as_str) != Some(")") { return Err("parenthèse fermante attendue".into()); }
            self.pos += 1;
            return Ok(result);
        }
        if word == "-" || word == "not" {
            let inner = self.primary()?;
            let expected = if word == "-" { Type::Nombre } else { Type::Booleen };
            if inner.kind != expected { return Err(format!("type incompatible avec {word}")); }
            return Ok(Expression { kind: expected, c: format!("({}{})", if word == "-" { "-" } else { "!" }, inner.c) });
        }
        if let Some(text) = word.strip_prefix('"') { return Ok(Expression { kind: Type::Texte, c: c_string(text) }); }
        if word == "true" || word == "false" { return Ok(Expression { kind: Type::Booleen, c: if word == "true" { "1" } else { "0" }.into() }); }
        if let Ok(number) = word.parse::<f64>() {
            if !number.is_finite() { return Err("nombre non fini interdit".into()); }
            return Ok(Expression { kind: Type::Nombre, c: format!("{number:.17}") });
        }
        match self.symbols.get(word) {
            Some(kind) => Ok(Expression { kind: *kind, c: format!("var_{word}") }),
            None => Err(format!("variable inconnue ou expression invalide : {word}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn words(items: &[&str]) -> Vec<String> { items.iter().map(|s| s.to_string()).collect() }
    #[test] fn priorite_et_types() {
        let mut symbols = HashMap::new(); symbols.insert("x".into(), Type::Nombre);
        let e = parse(&words(&["x", "+", "2", "*", "3", ">", "0", "and", "true"]), &symbols).unwrap();
        assert_eq!(e.kind, Type::Booleen); assert!(e.c.contains("&&"));
        assert!(parse(&words(&["x", "+", "true"]), &symbols).is_err());
        assert!(parse(&words(&["absent"]), &symbols).is_err());
    }
    #[test] fn texte_et_comparaison() {
        let e = parse(&words(&["\"oui", "==", "\"non"]), &HashMap::new()).unwrap();
        assert_eq!(e.kind, Type::Booleen); assert!(e.c.contains("strcmp"));
    }
}
