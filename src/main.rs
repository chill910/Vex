mod expressions;
#[cfg(test)]
mod studio_library;
#[cfg(test)]
mod studio_design;
use std::collections::{HashMap, HashSet};
use expressions::{Type, ControlType};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
struct Line { file: PathBuf, number: usize, indent: usize, words: Vec<String> }

fn tokens(s: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() { chars.next(); continue; }
        if c == '#' {
            let tail: String = chars.clone().take(7).collect();
            let next = chars.clone().nth(7);
            let color_expected = out.last().map(String::as_str).map_or(false, |w| ["color","bg","background","border"].contains(&w)) || (out.len() == 5 && out[0] == "set" && ["color","bg","background"].contains(&out[1].as_str()) && out[4] == "to");
            if color_expected && tail.len()==7 && tail[1..].bytes().all(|b| b.is_ascii_hexdigit()) && next.map_or(true, |ch| ch.is_whitespace() || ch == ',') {
                for _ in 0..7 { chars.next(); }
                out.push(tail); continue;
            }
            break;
        }
        if c == '"' {
            chars.next();
            let mut value = String::new();
            let mut closed = false;
            while let Some(ch) = chars.next() {
                match ch {
                    '"' => { closed = true; break; }
                    '\\' => match chars.next() {
                        Some('n') => value.push('\n'), Some('t') => value.push('\t'),
                        Some('"') => value.push('"'), Some('\\') => value.push('\\'),
                        _ => return Err("séquence d'échappement invalide".into()),
                    },
                    _ => value.push(ch),
                }
            }
            if !closed { return Err("chaîne non terminée".into()); }
            out.push(format!("\"{}", value));
        } else if c == ',' || c == '[' || c == ']' || c == '(' || c == ')' || "+-*/=!<>".contains(c) {
            chars.next();
            let mut op = c.to_string();
            if "=!<>".contains(c) && chars.peek() == Some(&'=') { chars.next(); op.push('='); }
            out.push(op);
        } else {
            let mut value = String::new();
            while let Some(&ch) = chars.peek() {
                if ch.is_whitespace() || ch == ',' || ch == '[' || ch == ']' || ch == '(' || ch == ')' || "+-*/=!<>".contains(ch) || ch == '#' || ch == '"' { break; }
                value.push(ch); chars.next();
            }
            if value.is_empty() { return Err("caractère inattendu".into()); }
            out.push(value);
        }
    }
    Ok(out)
}

fn read_lines(path: &Path, stack: &mut Vec<PathBuf>, loaded: &mut HashSet<PathBuf>, out: &mut Vec<Line>) -> Result<(), String> {
    let path = fs::canonicalize(path).map_err(|e| format!("{} : {e}", path.display()))?;
    if stack.contains(&path) { return Err(format!("import circulaire : {}", path.display())); }
    if !loaded.insert(path.clone()) { return Ok(()); }
    stack.push(path.clone());
    let source = fs::read_to_string(&path).map_err(|e| format!("{} : {e}", path.display()))?;
    for (i, raw) in source.lines().enumerate() {
        let raw = raw.trim_end_matches('\r');
        let indent = raw.chars().take_while(|c| *c == ' ').count();
        if raw[indent..].starts_with('\t') { return Err(format!("{}:{} : tabulation interdite", path.display(), i+1)); }
        let words = tokens(&raw[indent..]).map_err(|e| format!("{}:{} : {e}", path.display(), i+1))?;
        if words.is_empty() { continue; }
        if words[0] == "import" {
            if indent != 0 || words.len() != 2 || !words[1].starts_with('"') { return Err(format!("{}:{} : import invalide", path.display(), i+1)); }
            let target = path.parent().unwrap_or(Path::new(".")).join(&words[1][1..]);
            read_lines(&target, stack, loaded, out)?;
        } else { out.push(Line { file: path.clone(), number: i+1, indent, words }); }
    }
    stack.pop();
    Ok(())
}
fn err(line: &Line, msg: &str) -> String { format!("{}:{} : {msg}", line.file.display(), line.number) }
fn literal<'a>(line: &Line, word: &'a str) -> Result<&'a str, String> { word.strip_prefix('"').ok_or_else(|| err(line, "chaîne entre guillemets attendue")) }
fn number(line: &Line, word: &str) -> Result<u32, String> { word.parse::<u32>().ok().filter(|n| *n <= 32767).ok_or_else(|| err(line, "entier attendu entre 0 et 32767")) }
fn ident(line: &Line, word: &str) -> Result<(), String> {
    if ["true", "false", "and", "or", "not"].contains(&word) { return Err(err(line, "mot réservé interdit comme identifiant")); }
    let mut c = word.chars();
    if !matches!(c.next(), Some('a'..='z' | 'A'..='Z' | '_')) || !c.all(|x| x.is_ascii_alphanumeric() || x == '_') { return Err(err(line, "identifiant invalide")); }
    Ok(())
}
fn control_ident(line: &Line, word: &str) -> Result<(), String> {
    ident(line,word)?;
    if word == "status" { return Err(err(line,"status est réservé à la barre d'état")); }
    Ok(())
}
fn cstr(s: &str) -> String {
    let mut out = String::from("\"");
    for b in s.as_bytes() { match b { b'"' => out.push_str("\\\""), b'\\' => out.push_str("\\\\"), 32..=126 => out.push(*b as char), _ => out.push_str(&format!("\\{:03o}", b)) } }
    out.push('"'); out
}
fn key_code(name: &str) -> Option<u32> {
    match name.to_ascii_lowercase().as_str() {
        "left" => Some(0x25), "up" => Some(0x26), "right" => Some(0x27), "down" => Some(0x28),
        "space" => Some(0x20), "escape" | "esc" => Some(0x1b), "enter" => Some(0x0d),
        "tab" => Some(0x09), "delete" => Some(0x2e), "backspace" => Some(0x08),
        key if key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric() => Some(key.as_bytes()[0].to_ascii_uppercase() as u32),
        key if key.starts_with('f') => key[1..].parse::<u32>().ok().filter(|n| (1..=12).contains(n)).map(|n| 0x6f+n),
        _ => None,
    }
}
fn shortcut(value: &str, require_modifier: bool) -> Result<(u32,u8),String> {
    let mut modifiers=0u8; let mut key=None;
    for part in value.split('+') {
        let part=part.trim();
        let flag=match part.to_ascii_lowercase().as_str() { "ctrl" | "control" => 1, "shift" => 2, "alt" => 4, _ => 0 };
        if flag != 0 { if modifiers & flag != 0 { return Err("modificateur répété".into()); } modifiers |= flag; }
        else if key.is_some() { return Err("une seule touche est attendue".into()); }
        else { key=Some(key_code(part).ok_or_else(|| format!("touche inconnue : {part}"))?); }
    }
    if require_modifier && modifiers == 0 { return Err("un raccourci doit avoir au moins un modificateur".into()); }
    Ok((key.ok_or("touche manquante")?,modifiers))
}
#[derive(Clone, Debug)]
struct Style { color: u32, bg: u32, border: u32, border_width: u32, padding: u32, font: String, size: u32, bold: bool, italic: bool }
fn color(line: &Line, word: &str) -> Result<u32,String> {
    let rgb = match word.to_ascii_lowercase().as_str() {
        "red" => 0xff0000, "green" => 0x008000, "blue" => 0x0000ff, "white" => 0xffffff,
        "black" => 0, "gold" => 0xffd700, "gray" | "grey" => 0x808080,
        s if s.starts_with('#') && s.len()==7 => u32::from_str_radix(&s[1..],16).map_err(|_|err(line,"couleur invalide"))?,
        _ => return Err(err(line,"couleur attendue : #RRGGBB ou nom reconnu")),
    };
    Ok(((rgb & 0xff) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 0xff))
}
fn parse_style(line: &Line, words: &[String], dark: bool) -> Result<Style,String> {
    let mut style=Style { color: if dark {0xffffff} else {0}, bg: if dark {0x282828} else {0xffffff}, border:0, border_width:0, padding:0, font:"Segoe UI".into(), size:16, bold:false, italic:false };
    let mut seen=HashSet::new(); let mut i=0;
    while i < words.len() {
        let key=words[i].as_str(); let canonical=if key=="background" {"bg"} else {key};
        if !seen.insert(canonical.to_string()) { return Err(err(line,"propriété de style répétée")); }
        match canonical {
            "bold" => { style.bold=true; i+=1; }, "italic" => { style.italic=true; i+=1; },
            "color" | "bg" | "border" => {
                let value=words.get(i+1).ok_or_else(||err(line,"couleur manquante"))?;
                let value=color(line,value)?;
                match canonical { "color" => style.color=value, "bg" => style.bg=value, _ => { style.border=value; if !seen.contains("border_width") { style.border_width=1; } } }
                i+=2;
            }
            "border_width" | "padding" | "size" => {
                let value=number(line,words.get(i+1).ok_or_else(||err(line,"valeur de style manquante"))?)?;
                match canonical { "border_width" => style.border_width=value, "padding" => style.padding=value, _ => { if value==0 || value>512 { return Err(err(line,"taille de police hors limites")); } style.size=value; } }
                i+=2;
            }
            "font" => { style.font=literal(line,words.get(i+1).ok_or_else(||err(line,"police manquante"))?)?.to_owned(); if style.font.is_empty() { return Err(err(line,"police vide")); } i+=2; },
            _ => return Err(err(line,"propriété de style inconnue")),
        }
    }
    Ok(style)
}
#[derive(Debug)]
enum Action { Focus(String), SetItem(String,Vec<String>,String), SetChecked(String,Vec<String>,Vec<String>), InsertItem(String,Vec<String>,String,bool,bool), SaveChecklist(String,String,Option<String>), LoadChecklist(String,String), AddChecklist(String,String,bool), ClearChecklist(String), RemoveChecklist(String), AddList(String,String), RemoveList(String), StyleColor(String,bool,u32), ClearList(String), Beep(Vec<String>,Vec<String>), Move(String,u32,u32), Resize(String,u32,u32), SetText(String,String), Visible(String,bool), Enabled(String,bool), EditFile(bool,String,Option<String>), WriteFile(bool,String,Vec<String>), If(Vec<(Vec<String>,Vec<Action>)>,Vec<Action>), While(Vec<String>,Vec<Action>), Repeat(Vec<String>,Vec<Action>), Assign(String,Vec<String>), Popup(String, String), Clear(String), Close, AddTask(String,String,String), RemoveSelected(String), SaveList(String,String,Option<String>), LoadList(String,String) }
#[derive(Debug)]
enum Control {
    Panel(String,u32,u32,u32,u32),
    Variable(String,Vec<String>),
    Text(Option<String>,String,u32,u32), Input(String,String,u32,u32,u32), Textarea(String,u32,u32,u32,u32),
    Button(Option<String>,String,u32,u32,Vec<Action>), Checkbox(String,String,u32,u32,bool),
    Dropdown(String,Vec<String>,u32,u32,u32), List(String,u32,u32,u32,u32), Checklist(String,u32,u32,u32,u32), Status(String),
    Shortcut(u32,u8,Vec<Action>), Start(Vec<Action>), Timer(u32,bool,Vec<Action>), Close(Vec<Action>), Event(String,String,Vec<Action>),
}
#[derive(Clone,Copy,Debug)]
enum InterpControl { Text, Checkbox, Dropdown, List, Status }
#[derive(Debug)]
struct Program { title: String, width: u32, height: u32, dark: bool, controls: Vec<Control>, variables: HashMap<String,Type>, styles: HashMap<String,Style> }
fn actions(control: &Control) -> Option<&Vec<Action>> {
    match control { Control::Button(_,_,_,_,a) | Control::Shortcut(_,_,a) | Control::Start(a) | Control::Timer(_,_,a) | Control::Close(a) | Control::Event(_,_,a) => Some(a), _ => None }
}
fn actions_mut(control: &mut Control) -> Option<&mut Vec<Action>> {
    match control { Control::Button(_,_,_,_,a) | Control::Shortcut(_,_,a) | Control::Start(a) | Control::Timer(_,_,a) | Control::Close(a) | Control::Event(_,_,a) => Some(a), _ => None }
}
fn nested_actions(lines: &[Line], index: &mut usize, parent: &Line) -> Result<Vec<Action>, String> {
    let next = lines.get(*index).ok_or_else(|| err(parent,"bloc indenté attendu"))?;
    if next.indent <= parent.indent { return Err(err(parent,"bloc indenté attendu")); }
    parse_action_block(lines,index,next.indent)
}
fn parse_action_block(lines: &[Line], index: &mut usize, indent: usize) -> Result<Vec<Action>, String> {
    let mut result = Vec::new();
    while *index < lines.len() {
        let line = &lines[*index];
        if line.indent < indent { break; }
        if line.indent > indent { return Err(err(line,"indentation inattendue")); }
        let w = &line.words;
        *index += 1;
        let action = match w[0].as_str() {
            "if" if w.len() >= 2 => {
                let mut branches = vec![(w[1..].to_vec(), nested_actions(lines,index,line)?)];
                let mut otherwise = Vec::new();
                while let Some(next) = lines.get(*index) {
                    if next.indent != indent || next.words[0] != "else" { break; }
                    let words = &next.words;
                    *index += 1;
                    if words.len() >= 3 && words[1] == "if" {
                        branches.push((words[2..].to_vec(), nested_actions(lines,index,next)?));
                    } else if words.len() == 1 {
                        otherwise = nested_actions(lines,index,next)?;
                        break;
                    } else { return Err(err(next,"syntaxe else invalide")); }
                }
                Action::If(branches,otherwise)
            }
            "while" if w.len() >= 2 => Action::While(w[1..].to_vec(),nested_actions(lines,index,line)?),
            "repeat" if w.len() >= 3 && w.last().map(String::as_str) == Some("times") => Action::Repeat(w[1..w.len()-1].to_vec(),nested_actions(lines,index,line)?),
            "set" if w.len()==7 && w[1]=="item" && w[3]=="of" && w[5]=="to" => Action::SetItem(w[4].clone(),vec![w[2].clone()],literal(line,&w[6])?.into()),
            "set" if w.len()>=9 && w[1]=="checked" && w[2]=="of" && w[3]=="item" && w[5]=="of" && w[7]=="to" => Action::SetChecked(w[6].clone(),vec![w[4].clone()],w[8..].to_vec()),
            "insert" if w.len()==7 && w[2]=="at" && w[4]=="into" && ["list","checklist"].contains(&w[5].as_str()) => Action::InsertItem(w[6].clone(),vec![w[3].clone()],literal(line,&w[1])?.into(),w[5]=="checklist",false),
            "insert" if w.len()==8 && w[2]=="checked" && w[3]=="at" && w[5]=="into" && w[6]=="checklist" => Action::InsertItem(w[7].clone(),vec![w[4].clone()],literal(line,&w[1])?.into(),true,true),
            "set" if w.len() >= 4 && w[2] == "=" => Action::Assign(w[1].clone(),w[3..].to_vec()),
            "beep" if w.len() >= 4 => {
                let comma=w.iter().position(|v|v==",").ok_or_else(||err(line,"virgule attendue pour beep"))?;
                if comma<=1 || comma+1>=w.len() { return Err(err(line,"fréquence et durée attendues")); }
                Action::Beep(w[1..comma].to_vec(),w[comma+1..].to_vec())
            }
            "popup" if w.len()==3 => Action::Popup(literal(line,&w[1])?.into(),literal(line,&w[2])?.into()),
            "clear" if w.len()==3 && w[1]=="checklist" => Action::ClearChecklist(w[2].clone()),
            "remove" if w.len()==5 && w[1]=="selected" && w[2]=="from" && w[3]=="checklist" => Action::RemoveChecklist(w[4].clone()),
            "add" if w.len()==5 && w[2]=="to" && w[3]=="checklist" => Action::AddChecklist(w[4].clone(),literal(line,&w[1])?.into(),false),
            "add" if w.len()==6 && w[2]=="checked" && w[3]=="to" && w[4]=="checklist" => Action::AddChecklist(w[5].clone(),literal(line,&w[1])?.into(),true),
            "clear" if w.len()==3 && w[1]=="list" => Action::ClearList(w[2].clone()),
            "set" if w.len()==6 && ["color","bg","background"].contains(&w[1].as_str()) && w[2]=="of" && w[4]=="to" => Action::StyleColor(w[3].clone(),w[1]=="color",color(line,&w[5])?),
            "clear" if w.len()==3 && w[1]=="input" => Action::Clear(w[2].clone()),
            "set" if w.len()==6 && w[1]=="text" && w[2]=="of" && w[4]=="to" => Action::SetText(w[3].clone(),literal(line,&w[5])?.into()),
            "move" if w.len()==6 && w[2]=="to" && w[4]=="," => Action::Move(w[1].clone(),number(line,&w[3])?,number(line,&w[5])?),
            "resize" if w.len()==4 && w[2]=="to" => {
                let (width,height)=w[3].split_once('x').ok_or_else(||err(line,"taille attendue sous la forme largeurxhauteur"))?;
                let (width,height)=(number(line,width)?,number(line,height)?);
                if width==0 || height==0 { return Err(err(line,"taille nulle interdite")); }
                Action::Resize(w[1].clone(),width,height)
            }
            "show" | "hide" if w.len()==2 => Action::Visible(w[1].clone(),w[0]=="show"),
            "enable" | "disable" if w.len()==2 => Action::Enabled(w[1].clone(),w[0]=="enable"),
            "close" if w.len()==1 => Action::Close,
            "focus" if w.len()==2 => Action::Focus(w[1].clone()),
            "add" if w.len()==5 && w[2]=="to" && w[3]=="list" => Action::AddList(w[4].clone(),literal(line,&w[1])?.into()),
            "remove" if w.len()==5 && w[1]=="selected" && w[2]=="from" && w[3]=="list" => Action::RemoveList(w[4].clone()),
            "add" if w.len()==9 && w[1]=="input" && w[3]=="with" && w[4]=="dropdown" && w[6]=="to" && w[7]=="list" => Action::AddTask(w[2].clone(),w[5].clone(),w[8].clone()),
            "remove" if w.len()==6 && w[1]=="selected" && w[2]=="from" && w[3]=="list" && w[5]=="confirmed" => Action::RemoveSelected(w[4].clone()),
            "load" if w.len()==5 && w[1]=="input" && w[3]=="from" => Action::EditFile(false,w[2].clone(),if w[4]=="dialog" { None } else { Some(literal(line,&w[4])?.to_owned()) }),
            "save" if w.len()==5 && w[1]=="input" && w[3]=="to" => Action::EditFile(true,w[2].clone(),if w[4]=="dialog" { None } else { Some(literal(line,&w[4])?.to_owned()) }),
            "save" | "append" if w.len() >= 4 && w[1].starts_with('"') && w[2] == "with" => Action::WriteFile(w[0] == "append",literal(line,&w[1])?.to_owned(),w[3..].to_vec()),
            "save" if w.len()==5 && w[1]=="checklist" && w[3]=="to" => Action::SaveChecklist(w[2].clone(),literal(line,&w[4])?.into(),None),
            "save" if w.len()==8 && w[1]=="checklist" && w[3]=="to" && w[5]=="if" && w[6]=="checked" => Action::SaveChecklist(w[2].clone(),literal(line,&w[4])?.into(),Some(w[7].clone())),
            "load" if w.len()==5 && w[1]=="checklist" && w[3]=="from" => Action::LoadChecklist(w[2].clone(),literal(line,&w[4])?.into()),
            "save" if w.len()==5 && w[1]=="list" && w[3]=="to" => Action::SaveList(w[2].clone(),literal(line,&w[4])?.into(),None),
            "save" if w.len()==8 && w[1]=="list" && w[3]=="to" && w[5]=="if" && w[6]=="checked" => Action::SaveList(w[2].clone(),literal(line,&w[4])?.into(),Some(w[7].clone())),
            "load" if w.len()==5 && w[1]=="list" && w[3]=="from" => Action::LoadList(w[2].clone(),literal(line,&w[4])?.into()),
            _ => return Err(err(line,"action inconnue ou mal formée")),
        };
        result.push(action);
    }
    Ok(result)
}
fn parse(lines: &[Line]) -> Result<Program, String> {
    let first = lines.first().ok_or("fichier vide")?;
    let w = &first.words;
    if first.indent != 0 || w.len() != 5 || w[0] != "window" || w[2] != "size" || !["dark", "light"].contains(&w[4].as_str()) { return Err(err(first, "attendu : window \"titre\" size largeurxhauteur dark|light")); }
    let title = literal(first, &w[1])?.to_string();
    let (x,y) = w[3].split_once('x').ok_or_else(|| err(first, "taille attendue sous la forme 400x200"))?;
    let (width,height) = (number(first,x)?,number(first,y)?);
    if width == 0 || height == 0 { return Err(err(first, "taille de fenêtre nulle")); }
    let mut program = Program { title, width, height, dark: w[4] == "dark", controls: Vec::new(), variables: HashMap::new(), styles: HashMap::new() };
    let mut inputs = HashSet::new();
    let mut names = HashSet::new();
    let mut checkboxes = HashSet::new();
    let mut dropdowns = HashSet::new();
    let mut lists = HashSet::new();
    let mut checklists = HashSet::new();
    let mut has_status = false;
    let mut has_start = false;
    let mut has_close = false;
    let mut child_indent = None;
    let mut index = 1;
    while index < lines.len() {
        let line = &lines[index];
        let w = &line.words;
        if line.indent == 0 { return Err(err(line, "une seule fenêtre est permise")); }
        let base = *child_indent.get_or_insert(line.indent);
        if line.indent == base {
            let control = match w[0].as_str() {
                "set" if w.len() >= 4 && w[2] == "=" => {
                    ident(line,&w[1])?;
                    if !names.insert(w[1].clone()) { return Err(err(line,"nom déjà déclaré")); }
                    let expr = expressions::parse(&w[3..], &program.variables).map_err(|e| err(line,&e))?;
                    program.variables.insert(w[1].clone(),expr.kind);
                    Control::Variable(w[1].clone(),w[3..].to_vec())
                }
                "text" | "label" if w.len() == 6 && w[2] == "at" && w[4] == "," => Control::Text(None,literal(line,&w[1])?.into(),number(line,&w[3])?,number(line,&w[5])?),
                "text" | "label" if w.len()>=7 && w[3]=="at" && w[5]=="," => {
                    control_ident(line,&w[1])?;
                    if !names.insert(w[1].clone()) { return Err(err(line,"nom déjà déclaré")); }
                    if w.len()>7 { program.styles.insert(w[1].clone(),parse_style(line,&w[7..],program.dark)?); }
                    Control::Text(Some(w[1].clone()),literal(line,&w[2])?.into(),number(line,&w[4])?,number(line,&w[6])?)
                }
                "panel" if w.len()>=8 && w[2]=="at" && w[4]=="," && w[6]=="size" => {
                    control_ident(line,&w[1])?; if !names.insert(w[1].clone()) { return Err(err(line,"nom déjà déclaré")); }
                    let (width,height)=w[7].split_once('x').ok_or_else(||err(line,"taille de panneau invalide"))?;
                    let (width,height)=(number(line,width)?,number(line,height)?);
                    if width==0 || height==0 { return Err(err(line,"taille de panneau nulle")); }
                    program.styles.insert(w[1].clone(),parse_style(line,&w[8..],program.dark)?);
                    Control::Panel(w[1].clone(),number(line,&w[3])?,number(line,&w[5])?,width,height)
                }
                "input" if w.len() >= 9 && w[3] == "at" && w[5] == "," && w[7] == "width" => {
                    control_ident(line,&w[1])?;
                    if !names.insert(w[1].clone()) { return Err(err(line,"nom de contrôle déjà déclaré")); }
                    inputs.insert(w[1].clone());
                    if w.len()>9 {
                        if w[9..].iter().any(|key| key=="border" || key=="border_width") { return Err(err(line,"bordure personnalisée non prise en charge pour input")); }
                        program.styles.insert(w[1].clone(),parse_style(line,&w[9..],program.dark)?);
                    }
                    Control::Input(w[1].clone(),literal(line,&w[2])?.into(),number(line,&w[4])?,number(line,&w[6])?,number(line,&w[8])?)
                }
                "textarea" if w.len()>=8 && w[2]=="at" && w[4]=="," && w[6]=="size" => {
                    control_ident(line,&w[1])?;
                    if !names.insert(w[1].clone()) { return Err(err(line,"nom de contrôle déjà déclaré")); }
                    inputs.insert(w[1].clone());
                    if w.len()>8 {
                        if w[8..].iter().any(|key| key=="border" || key=="border_width") { return Err(err(line,"bordure personnalisée non prise en charge pour textarea")); }
                        program.styles.insert(w[1].clone(),parse_style(line,&w[8..],program.dark)?);
                    }
                    let (width,height)=w[7].split_once('x').ok_or_else(||err(line,"taille de textarea invalide"))?;
                    Control::Textarea(w[1].clone(),number(line,&w[3])?,number(line,&w[5])?,number(line,width)?,number(line,height)?)
                }
                "button" if w.len() == 6 && w[2] == "at" && w[4] == "," => Control::Button(None,literal(line,&w[1])?.into(),number(line,&w[3])?,number(line,&w[5])?,Vec::new()),
                "button" if w.len()>=7 && w[3]=="at" && w[5]=="," => {
                    control_ident(line,&w[1])?;
                    if !names.insert(w[1].clone()) { return Err(err(line,"nom déjà déclaré")); }
                    if w.len()>7 { program.styles.insert(w[1].clone(),parse_style(line,&w[7..],program.dark)?); }
                    Control::Button(Some(w[1].clone()),literal(line,&w[2])?.into(),number(line,&w[4])?,number(line,&w[6])?,Vec::new())
                }
                "checkbox" if (w.len() == 7 || w.len() == 8 && w[7] == "checked") && w[3] == "at" && w[5] == "," => {
                    control_ident(line,&w[1])?; if !names.insert(w[1].clone()) { return Err(err(line,"nom de contrôle déjà déclaré")); }
                    checkboxes.insert(w[1].clone());
                    Control::Checkbox(w[1].clone(),literal(line,&w[2])?.into(),number(line,&w[4])?,number(line,&w[6])?,w.len()==8)
                }
                "dropdown" if w.len() >= 11 && w[2] == "[" => {
                    control_ident(line,&w[1])?; if !names.insert(w[1].clone()) { return Err(err(line,"nom de contrôle déjà déclaré")); }
                    let end = w.iter().position(|v| v == "]").ok_or_else(|| err(line,"liste de choix non terminée"))?;
                    if end < 4 || w.len() != end+7 || w[end+1] != "at" || w[end+3] != "," || w[end+5] != "width" { return Err(err(line,"dropdown mal formé")); }
                    let mut items=Vec::new();
                    for (i,word) in w[3..end].iter().enumerate() {
                        if i%2==0 { items.push(literal(line,word)?.to_string()); } else if word != "," { return Err(err(line,"virgule attendue")); }
                    }
                    if (end-3)%2 == 0 { return Err(err(line,"choix manquant")); }
                    dropdowns.insert(w[1].clone());
                    Control::Dropdown(w[1].clone(),items,number(line,&w[end+2])?,number(line,&w[end+4])?,number(line,&w[end+6])?)
                }
                "list" if w.len()>=8 && w[2]=="at" && w[4]=="," && w[6]=="size" => {
                    control_ident(line,&w[1])?; if !names.insert(w[1].clone()) { return Err(err(line,"nom de contrôle déjà déclaré")); }
                    if w.len()>8 {
                        if w[8..].iter().any(|key| key=="border" || key=="border_width" || key=="padding") { return Err(err(line,"bordure ou marge personnalisée non prise en charge pour list")); }
                        program.styles.insert(w[1].clone(),parse_style(line,&w[8..],program.dark)?);
                    }
                    let (x,y)=w[7].split_once('x').ok_or_else(||err(line,"taille de liste invalide"))?;
                    lists.insert(w[1].clone());
                    Control::List(w[1].clone(),number(line,&w[3])?,number(line,&w[5])?,number(line,x)?,number(line,y)?)
                }
                "checklist" if w.len()==8 && w[2]=="at" && w[4]=="," && w[6]=="size" => {
                    control_ident(line,&w[1])?; if !names.insert(w[1].clone()) { return Err(err(line,"nom de contrôle déjà déclaré")); }
                    let (width,height)=w[7].split_once('x').ok_or_else(||err(line,"taille de checklist invalide"))?;
                    let (width,height)=(number(line,width)?,number(line,height)?);
                    if width==0 || height==0 { return Err(err(line,"taille de checklist nulle")); }
                    checklists.insert(w[1].clone());
                    Control::Checklist(w[1].clone(),number(line,&w[3])?,number(line,&w[5])?,width,height)
                }
                "status" if w.len()==4 && w[2]=="at" && w[3]=="bottom" => {
                    if has_status { return Err(err(line,"une seule barre d'état est permise")); } has_status=true;
                    Control::Status(literal(line,&w[1])?.into())
                }
                "on" if w.len()==3 && ["change","select","double_click","check","uncheck"].contains(&w[1].as_str()) => Control::Event(w[1].clone(),w[2].clone(),Vec::new()),
                "on" if w.len()==3 && (w[1]=="key" || w[1]=="shortcut") => {
                    let (key,mods)=shortcut(literal(line,&w[2])?, w[1]=="shortcut").map_err(|e|err(line,&e))?;
                    if w[1]=="key" && mods != 0 { return Err(err(line,"on key attend une touche sans modificateur")); }
                    Control::Shortcut(key,mods,Vec::new())
                }
                "on" if w.len()==2 && w[1]=="start" => { if has_start { return Err(err(line,"on start déjà déclaré")); } has_start=true; Control::Start(Vec::new()) }
                "on" if w.len()==2 && w[1]=="close" => { if has_close { return Err(err(line,"on close déjà déclaré")); } has_close=true; Control::Close(Vec::new()) }
                "every" if w.len()==3 && w[2]=="ms" => { let n=number(line,&w[1])?; if n==0 { return Err(err(line,"période nulle")); } Control::Timer(n,false,Vec::new()) }
                "every" if w.len()==3 && w[2]=="seconds" => { let n=number(line,&w[1])?; if n==0 { return Err(err(line,"période nulle")); } Control::Timer(n * 1000,false,Vec::new()) }
                "after" if w.len()==3 && w[2]=="ms" => { let n=number(line,&w[1])?; if n==0 { return Err(err(line,"période nulle")); } Control::Timer(n,true,Vec::new()) }
                _ => return Err(err(line,"instruction de fenêtre inconnue ou mal formée")),
            };
            program.controls.push(control);
            index += 1;
            if let Some(next) = lines.get(index) {
                if next.indent > base {
                    let list = parse_action_block(lines,&mut index,next.indent)?;
                    match program.controls.last_mut().and_then(actions_mut) {
                        Some(actions) => *actions = list,
                        None => return Err(err(next,"action attendue sous un bouton ou un événement")),
                    }
                }
            }
        } else { return Err(err(line,"indentation incohérente")); }
    }
    if program.controls.len() > 65435 { return Err("trop de contrôles".into()); }
    let mut event_names = HashSet::new();
    let mut shortcut_names = HashSet::new();
    let mut ui_names = HashSet::new();
    let mut text_targets = inputs.clone();
    for control in &program.controls {
        match control {
            Control::Text(Some(name),_,_,_) | Control::Button(Some(name),_,_,_,_) => { ui_names.insert(name.clone()); text_targets.insert(name.clone()); },
            Control::Panel(name,_,_,_,_) | Control::Input(name,_,_,_,_) | Control::Textarea(name,_,_,_,_) | Control::Checkbox(name,_,_,_,_) | Control::Dropdown(name,_,_,_,_) | Control::List(name,_,_,_,_) | Control::Checklist(name,_,_,_,_) => { ui_names.insert(name.clone()); },
            Control::Status(_) => { ui_names.insert("status".into()); text_targets.insert("status".into()); },
            _ => ()
        }
    }
    let controls: HashMap<String,ControlType> = lists.iter().map(|n|(n.clone(),ControlType::List)).chain(checklists.iter().map(|n|(n.clone(),ControlType::Checklist))).collect();
    for control in &program.controls {
        if let Control::Shortcut(key,mods,_) = control { if !shortcut_names.insert((*key,*mods)) { return Err("raccourci déjà déclaré".into()); } }
        if let Control::Event(kind,name,_) = control {
            let valid = match kind.as_str() { "change" => inputs.contains(name), "select" => lists.contains(name) || checklists.contains(name) || dropdowns.contains(name), "double_click" => lists.contains(name) || checklists.contains(name), "check" | "uncheck" => checklists.contains(name), _ => false };
            if !valid { return Err(format!("événement {kind} incompatible avec le contrôle {name}")); }
            if !event_names.insert((kind.clone(),name.clone())) { return Err(format!("événement {kind} déjà déclaré pour {name}")); }
        }
        if let Some(list) = actions(control) {
            validate_actions(list,&program.variables,&controls,&inputs,&checkboxes,&dropdowns,&lists,&checklists,&ui_names,&text_targets,&program.styles,matches!(control,Control::Close(_)))?;
        }
    }
    Ok(program)
}
fn validate_actions(list: &[Action], variables: &HashMap<String,Type>, controls: &HashMap<String,ControlType>, inputs: &HashSet<String>, checkboxes: &HashSet<String>, dropdowns: &HashSet<String>, lists: &HashSet<String>, checklists: &HashSet<String>, ui_names: &HashSet<String>, text_targets: &HashSet<String>, styles: &HashMap<String,Style>, in_close: bool) -> Result<(),String> {
    for action in list { match action {
        Action::SetItem(name,index,text) => {
            if !controls.contains_key(name) { return Err(format!("liste ou checklist inconnue : {name}")); }
            if expressions::parse_controls(index,variables,controls)?.kind != Type::Nombre { return Err("indice numérique attendu".into()); }
            let allowed=ui_names.iter().cloned().chain(variables.keys().cloned()).collect(); interpolation(text,&allowed)?;
        },
        Action::SetChecked(name,index,checked) => {
            if !checklists.contains(name) { return Err(format!("checklist inconnue : {name}")); }
            if expressions::parse_controls(index,variables,controls)?.kind != Type::Nombre || expressions::parse_controls(checked,variables,controls)?.kind != Type::Booleen { return Err("set checked attend un indice numérique et une valeur booléenne".into()); }
        },
        Action::InsertItem(name,index,text,checklist,_) => {
            if if *checklist { !checklists.contains(name) } else { !lists.contains(name) } { return Err(format!("liste de type incorrect ou inconnue : {name}")); }
            if expressions::parse_controls(index,variables,controls)?.kind != Type::Nombre { return Err("indice numérique attendu".into()); }
            let allowed=ui_names.iter().cloned().chain(variables.keys().cloned()).collect(); interpolation(text,&allowed)?;
        },
        Action::SaveChecklist(name,_,checkbox) => { if !checklists.contains(name) { return Err(format!("checklist inconnue : {name}")); } if let Some(name) = checkbox { if !checkboxes.contains(name) { return Err(format!("case inconnue : {name}")); } } },
        Action::LoadChecklist(name,_) => if !checklists.contains(name) { return Err(format!("checklist inconnue : {name}")); },
        Action::AddChecklist(name,text,_) => { if !checklists.contains(name) { return Err(format!("checklist inconnue : {name}")); } let allowed=ui_names.iter().cloned().chain(variables.keys().cloned()).collect(); interpolation(text,&allowed)?; },
        Action::ClearChecklist(name) | Action::RemoveChecklist(name) => if !checklists.contains(name) { return Err(format!("checklist inconnue : {name}")); },
        Action::AddList(name,text) => { if !lists.contains(name) { return Err(format!("liste inconnue : {name}")); } let allowed=ui_names.iter().cloned().chain(variables.keys().cloned()).collect(); interpolation(text,&allowed)?; },
        Action::RemoveList(name) => if !lists.contains(name) { return Err(format!("liste inconnue : {name}")); },
        Action::StyleColor(name,_,_) => if !styles.contains_key(name) { return Err(format!("contrôle sans style ou inconnu : {name}")); },
        Action::ClearList(name) => if !lists.contains(name) { return Err(format!("liste inconnue : {name}")); },
        Action::Beep(freq,duration) => { if expressions::parse_controls(freq,variables,controls)?.kind != Type::Nombre || expressions::parse_controls(duration,variables,controls)?.kind != Type::Nombre { return Err("beep attend une fréquence et une durée numériques".into()); } },
        Action::EditFile(_,name,_) => if !inputs.contains(name) { return Err(format!("champ inconnu : {name}")); },
        Action::WriteFile(_,_,content) => { if expressions::parse_controls(content,variables,controls)?.kind != Type::Texte { return Err("le contenu du fichier doit être un texte".into()); } },
        Action::If(branches,otherwise) => {
            for (condition,body) in branches {
                if expressions::parse_controls(condition,variables,controls)?.kind != Type::Booleen { return Err("condition if non booléenne".into()); }
                validate_actions(body,variables,controls,inputs,checkboxes,dropdowns,lists,checklists,ui_names,text_targets,styles,in_close)?;
            }
            validate_actions(otherwise,variables,controls,inputs,checkboxes,dropdowns,lists,checklists,ui_names,text_targets,styles,in_close)?;
        }
        Action::While(condition,body) => {
            if expressions::parse_controls(condition,variables,controls)?.kind != Type::Booleen { return Err("condition while non booléenne".into()); }
            validate_actions(body,variables,controls,inputs,checkboxes,dropdowns,lists,checklists,ui_names,text_targets,styles,in_close)?;
        }
        Action::Repeat(count,body) => {
            if expressions::parse_controls(count,variables,controls)?.kind != Type::Nombre { return Err("nombre de répétitions non numérique".into()); }
            validate_actions(body,variables,controls,inputs,checkboxes,dropdowns,lists,checklists,ui_names,text_targets,styles,in_close)?;
        }
            Action::Assign(name,words) => {
                let expected = variables.get(name).ok_or_else(|| format!("variable inconnue : {name}"))?;
                if expressions::parse_controls(words,variables,controls)?.kind != *expected { return Err(format!("type incompatible pour {name}")); }
            }
            Action::Popup(title,msg) => { let allowed = ui_names.iter().cloned().chain(variables.keys().cloned()).collect(); interpolation(title,&allowed)?; interpolation(msg,&allowed)?; },
            Action::SetText(name,msg) => { if !text_targets.contains(name) { return Err(format!("contrôle texte inconnu ou incompatible : {name}")); } let allowed = ui_names.iter().cloned().chain(variables.keys().cloned()).collect(); interpolation(msg,&allowed)?; },
            Action::Focus(name) | Action::Move(name,_,_) | Action::Resize(name,_,_) | Action::Visible(name,_) | Action::Enabled(name,_) => if !ui_names.contains(name) { return Err(format!("contrôle inconnu : {name}")); },
            Action::Clear(name) => if !inputs.contains(name) { return Err(format!("champ inconnu : {name}")); },
            Action::Close => if in_close { return Err("close ne peut pas être utilisé dans on close".into()); },
            Action::AddTask(input,dropdown,list) => { if !inputs.contains(input) || !dropdowns.contains(dropdown) || !lists.contains(list) { return Err("add : contrôle inconnu ou de type incorrect".into()); } },
            Action::RemoveSelected(list) | Action::LoadList(list,_) => if !lists.contains(list) { return Err(format!("liste inconnue : {list}")); },
            Action::SaveList(list,_,checkbox) => { if !lists.contains(list) { return Err(format!("liste inconnue : {list}")); } if let Some(name) = checkbox { if !checkboxes.contains(name) { return Err(format!("case inconnue : {name}")); } } },
    } }
    Ok(())
}
fn interpolation(s: &str, inputs: &HashSet<String>) -> Result<Vec<(bool,String)>, String> {
    let mut result = Vec::new(); let mut rest = s;
    while let Some(i) = rest.find('{') {
        if i > 0 { result.push((false,rest[..i].into())); }
        let end = rest[i+1..].find('}').ok_or("interpolation non terminée")? + i + 1;
        let name = &rest[i+1..end];
        if !inputs.contains(name) { return Err(format!("champ inconnu dans l'interpolation : {name}")); }
        result.push((true,name.into())); rest = &rest[end+1..];
    }
    if rest.contains('}') { return Err("accolade inattendue dans une chaîne".into()); }
    if !rest.is_empty() { result.push((false,rest.into())); }
    Ok(result)
}
fn wide(s: &str) -> String {
    let values = s.encode_utf16().map(|u| u.to_string()).collect::<Vec<_>>().join(",");
    if values.is_empty() { "0".into() } else { format!("{values},0") }
}
fn emit_assignment(c: &mut String, name: &str, words: &[String], variables: &HashMap<String, Type>, controls: &HashMap<String,ControlType>) -> Result<(), String> {
    let expr = expressions::parse_controls(words, variables, controls)?;
    if expr.kind == Type::Texte {
        c.push_str(&format!("{{ char tmp[4096]; snprintf(tmp, sizeof(tmp), \"%s\", {}); memcpy(var_{name}, tmp, strlen(tmp) + 1); }}\n", expr.c));
    } else { c.push_str(&format!("var_{name} = {};\n",expr.c)); }
    Ok(())
}
fn interpolation_append(c: &mut String, target: &str, source: &str, ui: &HashMap<String,InterpControl>, variables: &HashMap<String,Type>) -> Result<(),String> {
    let allowed = ui.keys().cloned().chain(variables.keys().cloned()).collect();
    for (field, part) in interpolation(source,&allowed)? {
        if field {
            match variables.get(&part) {
                Some(Type::Nombre) => c.push_str(&format!("snprintf(value, sizeof(value), \"%.15g\", var_{part});\n")),
                Some(Type::Booleen) => c.push_str(&format!("snprintf(value, sizeof(value), \"%s\", var_{part} ? \"true\" : \"false\");\n")),
                Some(Type::Texte) => c.push_str(&format!("snprintf(value, sizeof(value), \"%s\", var_{part});\n")),
                None => match ui.get(&part) {
                    Some(InterpControl::Checkbox) => c.push_str(&format!("snprintf(value, sizeof(value), \"%s\", SendMessageA(field_{part}, BM_GETCHECK, 0, 0) == BST_CHECKED ? \"true\" : \"false\");\n")),
                    Some(InterpControl::Dropdown) => c.push_str(&format!("vex_combo_text(field_{part}, value, sizeof(value));\n")),
                    Some(InterpControl::List) => c.push_str(&format!("vex_selected_text(field_{part}, value, sizeof(value));\n")),
                    Some(InterpControl::Status) => c.push_str("GetWindowTextA(status_window, value, sizeof(value));\n"),
                    Some(InterpControl::Text) => c.push_str(&format!("GetWindowTextA(field_{part}, value, sizeof(value));\n")),
                    None => return Err(format!("contrôle inconnu : {part}")),
                },
            }
            c.push_str(&format!("strncat({target}, value, sizeof({target}) - strlen({target}) - 1);\n"));
        } else { c.push_str(&format!("strncat({target}, {}, sizeof({target}) - strlen({target}) - 1);\n",cstr(&part))); }
    }
    Ok(())
}
fn emit_actions(c: &mut String, list: &[Action], inputs: &HashSet<String>, variables: &HashMap<String,Type>, controls: &HashMap<String,ControlType>, ui: &HashMap<String,InterpControl>) -> Result<(), String> {
    for action in list { match action {
        Action::EditFile(save,name,path) => c.push_str(&format!("vex_edit_file(field_{name}, {}, {});\n",path.as_ref().map(|s| cstr(s)).unwrap_or_else(|| "NULL".into()),if *save {1} else {0})),
        Action::WriteFile(append,path,content) => c.push_str(&format!("vex_write_file({}, {}, {});\n",cstr(path),expressions::parse_controls(content,variables,controls)?.c,if *append {1} else {0})),
        Action::If(branches,otherwise) => {
            for (index,(condition,body)) in branches.iter().enumerate() {
                let expr = expressions::parse_controls(condition,variables,controls)?;
                c.push_str(&format!("{} ({}) {{\n",if index == 0 {"if"} else {"else if"},expr.c));
                emit_actions(c,body,inputs,variables,controls,ui)?;
                c.push_str("}\n");
            }
            if !otherwise.is_empty() { c.push_str("else {\n"); emit_actions(c,otherwise,inputs,variables,controls,ui)?; c.push_str("}\n"); }
        }
        Action::While(condition,body) => {
            c.push_str(&format!("while ({}) {{\n",expressions::parse_controls(condition,variables,controls)?.c));
            emit_actions(c,body,inputs,variables,controls,ui)?;
            c.push_str("}\n");
        }
        Action::Repeat(count,body) => {
            c.push_str(&format!("{{ double vex_count = {}; int vex_i; if (vex_count > 2147483647.0) vex_count = 2147483647.0; for (vex_i = 0; (double)vex_i + 1.0 <= vex_count; ++vex_i) {{\n",expressions::parse_controls(count,variables,controls)?.c));
            emit_actions(c,body,inputs,variables,controls,ui)?;
            c.push_str("} }\n");
        }
        Action::Assign(name,words) => emit_assignment(c,name,words,variables,controls)?,
        Action::Beep(freq,duration) => {
            let freq=expressions::parse_controls(freq,variables,controls)?.c; let duration=expressions::parse_controls(duration,variables,controls)?.c;
            c.push_str(&format!("{{ double f = {freq}, d = {duration}; if (f >= 37 && f <= 32767 && d > 0 && d <= 60000) Beep((DWORD)f, (DWORD)d); }}\n"));
        }
        Action::Popup(title,msg) => {
            c.push_str("{ char title[4096] = {0}, message[4096] = {0}, value[2048];\n");
            for (target, source) in [("title", title),("message",msg)] {
                interpolation_append(c,target,source,ui,variables)?;
            }
            c.push_str("MessageBoxA(main_window, message, title, MB_OK); }\n");
        }
        Action::Clear(name) => c.push_str(&format!("SetWindowTextA(field_{name}, \"\");\n")),
        Action::SetText(name,msg) => {
            c.push_str("{ char text[4096] = {0}, value[2048];\n");
            interpolation_append(c,"text",msg,ui,variables)?;
            let target=if name == "status" { "status_window".to_string() } else { format!("field_{name}") };
            c.push_str(&format!("SetWindowTextA({target}, text); InvalidateRect({target}, NULL, TRUE); }}\n"));
        }
        Action::SetItem(name,index,text) => {
            c.push_str("{ char text[4096] = {0}, value[2048];\n");
            interpolation_append(c,"text",text,ui,variables)?;
            c.push_str(&format!("vex_set_item(field_{name}, {}, text); }}\n",expressions::parse_controls(index,variables,controls)?.c));
        },
        Action::SetChecked(name,index,checked) => c.push_str(&format!("vex_set_checked(field_{name}, {}, {});\n",expressions::parse_controls(index,variables,controls)?.c,expressions::parse_controls(checked,variables,controls)?.c)),
        Action::InsertItem(name,index,text,_,checked) => {
            c.push_str("{ char text[4096] = {0}, value[2048];\n");
            interpolation_append(c,"text",text,ui,variables)?;
            c.push_str(&format!("vex_insert_item(field_{name}, {}, text, {}); }}\n",expressions::parse_controls(index,variables,controls)?.c,if *checked {1}else{0}));
        },
        Action::SaveChecklist(name,path,checkbox) => {
            if let Some(checkbox) = checkbox { c.push_str(&format!("if (SendMessageA(field_{checkbox}, BM_GETCHECK, 0, 0) == BST_CHECKED) ")); }
            c.push_str(&format!("vex_save_checklist(field_{name}, {});\n",cstr(path)));
        }
        Action::LoadChecklist(name,path) => c.push_str(&format!("vex_load_checklist(field_{name}, {});\n",cstr(path))),
        Action::AddChecklist(name,text,checked) => {
            c.push_str("{ char text[4096] = {0}, value[2048]; LRESULT index;\n");
            interpolation_append(c,"text",text,ui,variables)?;
            c.push_str(&format!("index = SendMessageA(field_{name}, LB_ADDSTRING, 0, (LPARAM)text); if (index != LB_ERR && index != LB_ERRSPACE) {{ SendMessageA(field_{name}, LB_SETITEMDATA, (WPARAM)index, {}); InvalidateRect(field_{name}, NULL, TRUE); }} else MessageBoxA(main_window, \"Ajout impossible.\", \"Vex\", MB_OK | MB_ICONERROR); }}\n",if *checked {1} else {0}));
        }
        Action::ClearChecklist(name) => c.push_str(&format!("SendMessageA(field_{name}, LB_RESETCONTENT, 0, 0);\n")),
        Action::RemoveChecklist(name) => c.push_str(&format!("{{ LRESULT selected = SendMessageA(field_{name}, LB_GETCURSEL, 0, 0); if (selected != LB_ERR) SendMessageA(field_{name}, LB_DELETESTRING, (WPARAM)selected, 0); }}\n")),
        Action::AddList(name,text) => {
            c.push_str("{ char text[4096] = {0}, value[2048];\n");
            interpolation_append(c,"text",text,ui,variables)?;
            c.push_str(&format!("SendMessageA(field_{name}, LB_ADDSTRING, 0, (LPARAM)text); }}\n"));
        }
        Action::RemoveList(name) => c.push_str(&format!("{{ LRESULT selected = SendMessageA(field_{name}, LB_GETCURSEL, 0, 0); if (selected != LB_ERR) SendMessageA(field_{name}, LB_DELETESTRING, (WPARAM)selected, 0); }}\n")),
        Action::StyleColor(name,foreground,value) => {
            if *foreground { c.push_str(&format!("style_{name}.color = {value}; InvalidateRect(field_{name}, NULL, TRUE);\n")); }
            else { c.push_str(&format!("{{ HBRUSH next = CreateSolidBrush({value}); if (next) {{ HBRUSH old = style_{name}.brush; style_{name}.brush = next; style_{name}.bg = {value}; if (old) DeleteObject(old); InvalidateRect(field_{name}, NULL, TRUE); }} }}\n")); }
        }
        Action::ClearList(name) => c.push_str(&format!("SendMessageA(field_{name}, LB_RESETCONTENT, 0, 0);\n")),
        Action::Focus(name) => {
            let target=if name == "status" { "status_window".to_string() } else { format!("field_{name}") };
            c.push_str(&format!("SetFocus({target});\n"));
        }
        Action::Move(name,x,y) => {
            let target=if name == "status" { "status_window".to_string() } else { format!("field_{name}") };
            c.push_str(&format!("SetWindowPos({target}, NULL, {x}, {y}, 0, 0, SWP_NOSIZE|SWP_NOZORDER|SWP_NOACTIVATE);\n"));
        }
        Action::Resize(name,width,height) => {
            let target=if name == "status" { "status_window".to_string() } else { format!("field_{name}") };
            c.push_str(&format!("SetWindowPos({target}, NULL, 0, 0, {width}, {height}, SWP_NOMOVE|SWP_NOZORDER|SWP_NOACTIVATE);\n"));
        }
        Action::Visible(name,visible) => {
            let target=if name == "status" { "status_window".to_string() } else { format!("field_{name}") };
            c.push_str(&format!("ShowWindow({target}, {});\n",if *visible {"SW_SHOW"} else {"SW_HIDE"}));
        }
        Action::Enabled(name,enabled) => {
            let target=if name == "status" { "status_window".to_string() } else { format!("field_{name}") };
            c.push_str(&format!("EnableWindow({target}, {});\n",if *enabled {"TRUE"} else {"FALSE"}));
        }
        Action::Close => c.push_str("PostMessageA(main_window, WM_CLOSE, 0, 0);\n"),
        Action::AddTask(input,dropdown,list) => c.push_str(&format!("vex_add_task(field_{input}, field_{dropdown}, field_{list});\n")),
        Action::RemoveSelected(list) => c.push_str(&format!("vex_remove_selected(field_{list});\n")),
        Action::SaveList(list,path,checkbox) => {
            if let Some(name) = checkbox { c.push_str(&format!("if (SendMessageA(field_{name}, BM_GETCHECK, 0, 0) == BST_CHECKED) ")); }
            c.push_str(&format!("vex_save_list(field_{list}, {});\n",cstr(path)));
        }
        Action::LoadList(list,path) => c.push_str(&format!("vex_load_list(field_{list}, {});\n",cstr(path))),
    } }
    Ok(())
}
fn generate(p: &Program) -> Result<String, String> {
    let inputs: HashSet<String> = p.controls.iter().filter_map(|c| match c { Control::Input(n,_,_,_,_) | Control::Textarea(n,_,_,_,_) => Some(n.clone()), _ => None }).collect();
    let controls: HashMap<String,ControlType> = p.controls.iter().filter_map(|c| match c { Control::List(n,..) => Some((n.clone(),ControlType::List)), Control::Checklist(n,..) => Some((n.clone(),ControlType::Checklist)), _=>None }).collect();
    let ui: HashMap<String,InterpControl> = p.controls.iter().filter_map(|c| match c {
        Control::Text(Some(n),..)|Control::Button(Some(n),..)|Control::Panel(n,..)|Control::Input(n,..)|Control::Textarea(n,..) => Some((n.clone(),InterpControl::Text)),
        Control::Checkbox(n,..) => Some((n.clone(),InterpControl::Checkbox)),
        Control::Dropdown(n,..) => Some((n.clone(),InterpControl::Dropdown)),
        Control::List(n,..)|Control::Checklist(n,..) => Some((n.clone(),InterpControl::List)),
        Control::Status(_) => Some(("status".to_owned(),InterpControl::Status)), _=>None,
    }).collect();
    let has_status = p.controls.iter().any(|c| matches!(c, Control::Status(_)));
    let mut c = String::from("#include <windows.h>\n#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\nstatic HWND main_window;\n");
    c.push_str("#include <commdlg.h>\nstatic int vex_file_exists(const char *path) { DWORD a = GetFileAttributesA(path); return a != INVALID_FILE_ATTRIBUTES && !(a & FILE_ATTRIBUTE_DIRECTORY); }\n");
    if has_status { c.push_str("static HWND status_window;\n"); }
    let mut vars: Vec<_> = p.variables.iter().collect(); vars.sort_by_key(|(name,_)| *name);
    for (name,kind) in vars {
        match kind {
            Type::Nombre => c.push_str(&format!("static double var_{name};\n")),
            Type::Booleen => c.push_str(&format!("static int var_{name};\n")),
            Type::Texte => c.push_str(&format!("static char var_{name}[4096];\n")),
        }
    }
    if p.dark { c.push_str("static HBRUSH dark_brush;\n"); }
    let mut handles: Vec<&str> = p.controls.iter().filter_map(|control| match control {
        Control::Panel(n,_,_,_,_) | Control::Text(Some(n),_,_,_) | Control::Button(Some(n),_,_,_,_) | Control::Input(n,_,_,_,_) | Control::Textarea(n,_,_,_,_) | Control::Checkbox(n,_,_,_,_) | Control::Dropdown(n,_,_,_,_) | Control::List(n,_,_,_,_) | Control::Checklist(n,_,_,_,_) => Some(n.as_str()), _ => None
    }).collect(); handles.sort();
    for n in handles { c.push_str(&format!("static HWND field_{};\n",n)); }
    let has_checklists = p.controls.iter().any(|control| matches!(control, Control::Checklist(..)));
    if has_checklists { c.push_str(r#"
#define VEX_CHECK_CHANGE (WM_APP + 42)
static void vex_check_draw(DRAWITEMSTRUCT *item) {
    RECT r = item->rcItem, box, text; LRESULT length; char *label;
    int selected = (item->itemState & ODS_SELECTED) != 0;
    if (item->itemID == (UINT)-1) return;
    FillRect(item->hDC, &r, GetSysColorBrush(selected ? COLOR_HIGHLIGHT : COLOR_WINDOW));
    box = r; box.left += 3; box.right = box.left + 16; box.top += (r.bottom-r.top-16)/2; box.bottom = box.top + 16;
    DrawFrameControl(item->hDC, &box, DFC_BUTTON, DFCS_BUTTONCHECK | (item->itemData ? DFCS_CHECKED : 0) | (IsWindowEnabled(item->hwndItem) ? 0 : DFCS_INACTIVE));
    length = SendMessageA(item->hwndItem, LB_GETTEXTLEN, item->itemID, 0);
    if (length != LB_ERR && (label = (char*)malloc((size_t)length + 1)) != NULL) {
        SendMessageA(item->hwndItem, LB_GETTEXT, item->itemID, (LPARAM)label);
        text = r; text.left += 24; SetBkMode(item->hDC, TRANSPARENT);
        SetTextColor(item->hDC, GetSysColor(!IsWindowEnabled(item->hwndItem) ? COLOR_GRAYTEXT : selected ? COLOR_HIGHLIGHTTEXT : COLOR_WINDOWTEXT));
        DrawTextA(item->hDC, label, -1, &text, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX);
        free(label);
    }
    if (item->itemState & ODS_FOCUS) DrawFocusRect(item->hDC, &r);
}
static void vex_check_toggle(HWND hwnd, LRESULT index) {
    LRESULT state;
    if (index == LB_ERR) return;
    state = SendMessageA(hwnd, LB_GETITEMDATA, (WPARAM)index, 0);
    if (state == LB_ERR) return;
    state = !state;
    if (SendMessageA(hwnd, LB_SETITEMDATA, (WPARAM)index, state) == LB_ERR) return;
    InvalidateRect(hwnd, NULL, TRUE);
    SendMessageA(GetParent(hwnd), VEX_CHECK_CHANGE, (WPARAM)GetDlgCtrlID(hwnd), (LPARAM)state);
}
static LRESULT CALLBACK vex_check_proc(HWND hwnd, UINT msg, WPARAM w, LPARAM l) {
    WNDPROC old = (WNDPROC)GetPropA(hwnd, "VexChecklistProc");
    if (!old) return DefWindowProcA(hwnd, msg, w, l);
    if (msg == WM_LBUTTONDOWN && (short)LOWORD(l) >= 0 && (short)LOWORD(l) < 23) {
        LRESULT hit = SendMessageA(hwnd, LB_ITEMFROMPOINT, 0, l);
        LRESULT result = CallWindowProcA(old, hwnd, msg, w, l);
        if (!HIWORD(hit) && IsWindow(hwnd)) vex_check_toggle(hwnd, LOWORD(hit));
        return result;
    }
    if (msg == WM_KEYDOWN && w == VK_SPACE) { vex_check_toggle(hwnd, SendMessageA(hwnd, LB_GETCURSEL, 0, 0)); return 0; }
    if (msg == WM_NCDESTROY) RemovePropA(hwnd, "VexChecklistProc");
    return CallWindowProcA(old, hwnd, msg, w, l);
}
"#); }
    if !controls.is_empty() {
        let mut names:Vec<_>=controls.keys().collect(); names.sort();
        for name in names { c.push_str(&format!("static char selected_{name}[4096];\n")); }
        c.push_str(r#"
/* -1 signifie aucune sélection. Les indices sont entiers et commencent à zéro. */
static int vex_index(double value, LRESULT count) {
    if (!(value >= 0 && value < (double)count && value <= 2147483647.0)) return -1;
    { int index=(int)value; return ((double)index == value) ? index : -1; }
}
static const char *vex_selected_text(HWND list, char *buffer, size_t size) {
    LRESULT i=SendMessageA(list,LB_GETCURSEL,0,0), length; char *tmp;
    if (!size) return buffer; buffer[0]=0; if (i==LB_ERR) return buffer;
    length=SendMessageA(list,LB_GETTEXTLEN,(WPARAM)i,0);
    if (length==LB_ERR || length<0 || length>1048576) return buffer;
    tmp=(char*)malloc((size_t)length+1); if (!tmp) return buffer;
    if (SendMessageA(list,LB_GETTEXT,(WPARAM)i,(LPARAM)tmp)!=LB_ERR) snprintf(buffer,size,"%s",tmp);
    free(tmp); return buffer;
}
static int vex_is_checked(HWND list, double index) {
    LRESULT count=SendMessageA(list,LB_GETCOUNT,0,0), state; int i=vex_index(index,count);
    if (i<0) return 0; state=SendMessageA(list,LB_GETITEMDATA,(WPARAM)i,0); return state!=LB_ERR && state!=0;
}
static void vex_insert_item(HWND list, double value, const char *text, int checked) {
    LRESULT count=SendMessageA(list,LB_GETCOUNT,0,0), result; int i;
    if (count==LB_ERR || count>=2147483647) return;
    i=vex_index(value,count+1); if (i<0) return;
    result=SendMessageA(list,LB_INSERTSTRING,(WPARAM)i,(LPARAM)text);
    if (result==LB_ERR || result==LB_ERRSPACE) { MessageBoxA(main_window,"Insertion impossible.","Vex",MB_OK|MB_ICONERROR); return; }
    SendMessageA(list,LB_SETITEMDATA,(WPARAM)result,checked ? 1 : 0); InvalidateRect(list,NULL,TRUE);
}
static void vex_set_checked(HWND list, double value, int checked) {
    LRESULT count=SendMessageA(list,LB_GETCOUNT,0,0); int i=vex_index(value,count);
    if (i>=0) { SendMessageA(list,LB_SETITEMDATA,(WPARAM)i,checked ? 1 : 0); InvalidateRect(list,NULL,TRUE); }
}
static void vex_set_item(HWND list, double value, const char *text) {
    LRESULT count=SendMessageA(list,LB_GETCOUNT,0,0), selected, state, inserted; int i=vex_index(value,count);
    if (i<0) return;
    selected=SendMessageA(list,LB_GETCURSEL,0,0); state=SendMessageA(list,LB_GETITEMDATA,(WPARAM)i,0);
    if (state==LB_ERR) return;
    inserted=SendMessageA(list,LB_INSERTSTRING,(WPARAM)i,(LPARAM)text);
    if (inserted==LB_ERR || inserted==LB_ERRSPACE) { MessageBoxA(main_window,"Modification impossible.","Vex",MB_OK|MB_ICONERROR); return; }
    SendMessageA(list,LB_SETITEMDATA,(WPARAM)inserted,state);
    SendMessageA(list,LB_DELETESTRING,(WPARAM)(i+1),0);
    if (selected!=LB_ERR) SendMessageA(list,LB_SETCURSEL,(WPARAM)selected,0);
    InvalidateRect(list,NULL,TRUE);
}

"#);
    }
    if ui.values().any(|v|matches!(v,InterpControl::Dropdown)) { c.push_str(r#"
static void vex_combo_text(HWND combo, char *buffer, size_t size) {
    LRESULT i=SendMessageA(combo,CB_GETCURSEL,0,0), length; char *tmp;
    if (!size) return; buffer[0]=0; if (i==CB_ERR) return;
    length=SendMessageA(combo,CB_GETLBTEXTLEN,(WPARAM)i,0);
    if (length==CB_ERR || length<0 || length>1048576) return;
    tmp=(char*)malloc((size_t)length+1); if (!tmp) return;
    if (SendMessageA(combo,CB_GETLBTEXT,(WPARAM)i,(LPARAM)tmp)!=CB_ERR) snprintf(buffer,size,"%s",tmp);
    free(tmp);
}
"#); }
    let mut styles: Vec<_> = p.styles.iter().collect(); styles.sort_by_key(|(name,_)| *name);
    if !styles.is_empty() {
        c.push_str(r#"
typedef struct { COLORREF color, bg, border; int border_width, padding; HFONT font; HBRUSH brush; } VEXSTYLE;
static void vex_draw_style(DRAWITEMSTRUCT *item, VEXSTYLE *style, int button) {
    RECT rect = item->rcItem, frame, text;
    HBRUSH edge = CreateSolidBrush(style->border);
    int i, max_border = (rect.right-rect.left < rect.bottom-rect.top ? rect.right-rect.left : rect.bottom-rect.top)/2;
    char label[4096]; HGDIOBJ old_font = NULL;
    if (style->brush) FillRect(item->hDC, &rect, style->brush);
    frame = rect;
    for (i=0; edge && i<style->border_width && i<max_border; ++i) { FrameRect(item->hDC, &frame, edge); InflateRect(&frame, -1, -1); }
    if (edge) DeleteObject(edge);
    text=frame; InflateRect(&text, -style->padding, -style->padding);
    if (text.right > text.left && text.bottom > text.top) {
        GetWindowTextA(item->hwndItem, label, sizeof(label));
        SetBkMode(item->hDC, TRANSPARENT);
        SetTextColor(item->hDC, IsWindowEnabled(item->hwndItem) ? style->color : GetSysColor(COLOR_GRAYTEXT));
        if (style->font) old_font = SelectObject(item->hDC, style->font);
        DrawTextA(item->hDC, label, -1, &text, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | (button ? DT_CENTER : DT_LEFT));
        if (old_font) SelectObject(item->hDC, old_font);
    }
    if (button && (item->itemState & ODS_FOCUS)) { frame=rect; InflateRect(&frame, -3, -3); DrawFocusRect(item->hDC, &frame); }
}
"#);
        for (name,style) in &styles { c.push_str(&format!("static VEXSTYLE style_{name} = {{{}, {}, {}, {}, {}, NULL, NULL}};\n",style.color,style.bg,style.border,style.border_width,style.padding)); }
    }
    let mut used_add = false; let mut used_remove = false; let mut used_save = false; let mut used_load = false; let mut used_write = false; let mut used_edit = false;
    fn find_used(list: &[Action], add: &mut bool, remove: &mut bool, save: &mut bool, load: &mut bool, write: &mut bool, edit: &mut bool) {
        for action in list { match action {
            Action::AddTask(..) => *add = true, Action::RemoveSelected(..) => *remove = true,
            Action::SaveList(..) => *save = true, Action::LoadList(..) => *load = true, Action::WriteFile(..) => *write = true, Action::EditFile(..) => *edit = true,
            Action::If(branches,otherwise) => { for (_,body) in branches { find_used(body,add,remove,save,load,write,edit); } find_used(otherwise,add,remove,save,load,write,edit); }
            Action::While(_,body) | Action::Repeat(_,body) => find_used(body,add,remove,save,load,write,edit),
            _ => ()
        } }
    }
    for control in &p.controls { if let Some(list) = actions(control) { find_used(list,&mut used_add,&mut used_remove,&mut used_save,&mut used_load,&mut used_write,&mut used_edit); } }
    fn checklist_files(actions: &[Action], save: &mut bool, load: &mut bool) {
        for action in actions { match action {
            Action::SaveChecklist(..) => *save=true, Action::LoadChecklist(..) => *load=true,
            Action::If(branches,other) => { for (_,body) in branches { checklist_files(body,save,load); } checklist_files(other,save,load); },
            Action::While(_,body) | Action::Repeat(_,body) => checklist_files(body,save,load), _ => ()
        } }
    }
    let (mut used_check_save,mut used_check_load)=(false,false);
    for control in &p.controls { if let Some(list)=actions(control) { checklist_files(list,&mut used_check_save,&mut used_check_load); } }
    if used_check_save { c.push_str(r#"
/* Fichier versionné : état, tabulation, texte échappé ; sauvegarde temporaire avant remplacement. */
static void vex_save_checklist(HWND list, const char *path) {
    char full[MAX_PATH], dir[MAX_PATH], temp[MAX_PATH] = {0}, *part, *text = NULL;
    DWORD len; LRESULT count, i; FILE *file = NULL; size_t total=0; int ok = 1;
    len = GetFullPathNameA(path, MAX_PATH, full, &part);
    if (!len || len >= MAX_PATH || !part || part == full) goto error;
    memcpy(dir, full, (size_t)(part-full)); dir[part-full] = 0;
    if (!GetTempFileNameA(dir, "vex", 0, temp)) goto error;
    file = fopen(temp, "wb"); if (!file) goto error;
    count = SendMessageA(list, LB_GETCOUNT, 0, 0);
    if (count == LB_ERR || count > 65535 || fputs("VEXCHECKLIST1\n", file) == EOF) ok = 0;
    for (i=0; ok && i<count; ++i) {
        LRESULT length=SendMessageA(list, LB_GETTEXTLEN, (WPARAM)i, 0);
        LRESULT state=SendMessageA(list, LB_GETITEMDATA, (WPARAM)i, 0); size_t j;
        if (length == LB_ERR || length > 4095 || state == LB_ERR || (total+=(size_t)length)>16777216 || !(text=(char*)malloc((size_t)length+1))) { ok=0; break; }
        if (SendMessageA(list, LB_GETTEXT, (WPARAM)i, (LPARAM)text) == LB_ERR || fputc(state ? '1' : '0', file) == EOF || fputc('\t', file) == EOF) ok=0;
        for (j=0; ok && j<(size_t)length; ++j) {
            unsigned char ch=(unsigned char)text[j];
            if (ch == '\\' || ch == '\n' || ch == '\r') {
                if (fputc('\\',file)==EOF || fputc(ch=='\\' ? '\\' : ch=='\n' ? 'n' : 'r',file)==EOF) ok=0;
            } else if (fputc(ch,file)==EOF) ok=0;
        }
        if (ok && fputc('\n',file)==EOF) ok=0;
        free(text); text=NULL;
    }
    if (fclose(file) != 0) ok=0; file=NULL;
    if (!ok || !MoveFileExA(temp, full, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)) goto error;
    return;
error:
    if (file) fclose(file); if (text) free(text); if (temp[0]) DeleteFileA(temp);
    MessageBoxA(main_window, "Impossible de sauvegarder la checklist.", "Vex", MB_OK | MB_ICONERROR);
}
"#); }
    if used_check_load { c.push_str(r#"
typedef struct VexCheckLine { struct VexCheckLine *next; int checked; char text[1]; } VexCheckLine;
static void vex_load_checklist(HWND list, const char *path) {
    FILE *file = fopen(path, "rb"); char line[8196], decoded[4096];
    VexCheckLine *first=NULL, *last=NULL, *node, *next; size_t length, total=0, count=0, j; int ch, ok=1, header=1;
    if (!file) { DWORD a=GetFileAttributesA(path); DWORD e=GetLastError(); if (a == INVALID_FILE_ATTRIBUTES && (e == ERROR_FILE_NOT_FOUND || e == ERROR_PATH_NOT_FOUND)) return; MessageBoxA(main_window, "Impossible d'ouvrir la checklist.", "Vex", MB_OK | MB_ICONERROR); return; }
    while (ok) {
        length=0;
        while ((ch=fgetc(file)) != EOF && ch != '\n') {
            if (ch == 0 || length >= sizeof(line)-1) { ok=0; break; }
            line[length++]=(char)ch;
        }
        if (!ok) break;
        if (ch == EOF && length == 0) break;
        if (ch == EOF) { ok=0; break; }
        if (length && line[length-1]=='\r') --length;
        line[length]=0;
        if (header) { if (strcmp(line,"VEXCHECKLIST1") != 0) ok=0; header=0; continue; }
        if (length < 2 || (line[0] != '0' && line[0] != '1') || line[1] != '\t') { ok=0; break; }
        j=0;
        for (size_t i=2; i<length; ++i) {
            char c=line[i];
            if (c=='\\') { if (++i>=length) { ok=0; break; } c=line[i]; if (c=='n') c='\n'; else if (c=='r') c='\r'; else if (c!='\\') { ok=0; break; } }
            if (j>=sizeof(decoded)-1) { ok=0; break; }
            decoded[j++]=c;
        }
        if (!ok || ++count>65535 || (total+=j)>16777216) { ok=0; break; }
        decoded[j]=0;
        node=(VexCheckLine*)malloc(sizeof(VexCheckLine)+j);
        if (!node) { ok=0; break; }
        node->next=NULL; node->checked=(line[0]=='1'); memcpy(node->text,decoded,j+1);
        if (last) last->next=node; else first=node; last=node;
    }
    if (ferror(file) || header) ok=0;
    if (fclose(file)!=0) ok=0;
    if (ok) {
        SendMessageA(list, LB_RESETCONTENT, 0, 0);
        for (node=first; node; node=node->next) {
            LRESULT i=SendMessageA(list, LB_ADDSTRING, 0, (LPARAM)node->text);
            if (i == LB_ERR || i == LB_ERRSPACE || SendMessageA(list, LB_SETITEMDATA, (WPARAM)i, node->checked) == LB_ERR) { ok=0; break; }
        }
        InvalidateRect(list,NULL,TRUE);
    }
    for (node=first; node; node=next) { next=node->next; free(node); }
    if (!ok) MessageBoxA(main_window, "Chargement de checklist impossible ou fichier invalide.", "Vex", MB_OK | MB_ICONERROR);
}
"#); }
    if used_edit { c.push_str(r#"
static void vex_edit_file(HWND edit, const char *path, int save) {
    char chosen[MAX_PATH] = {0}, full[MAX_PATH], dir[MAX_PATH], temp[MAX_PATH] = {0};
    DWORD length, done = 0, wrote = 0;
    HANDLE file;
    char *text, *part;
    LARGE_INTEGER size;
    OPENFILENAMEA dialog;
    if (!path) {
        ZeroMemory(&dialog, sizeof(dialog));
        dialog.lStructSize = sizeof(dialog);
        dialog.hwndOwner = main_window;
        dialog.lpstrFilter = "Fichiers texte\0*.txt\0Tous les fichiers\0*.*\0\0";
        dialog.lpstrFile = chosen;
        dialog.nMaxFile = MAX_PATH;
        dialog.Flags = OFN_NOCHANGEDIR | OFN_EXPLORER | (save ? OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST : OFN_FILEMUSTEXIST);
        if (!(save ? GetSaveFileNameA(&dialog) : GetOpenFileNameA(&dialog))) {
            if (CommDlgExtendedError()) MessageBoxA(main_window, "Impossible d'ouvrir le dialogue.", "Vex", MB_OK | MB_ICONERROR);
            return;
        }
        path = chosen;
    }
    if (!save) {
        file = CreateFileA(path, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
        if (file == INVALID_HANDLE_VALUE) { MessageBoxA(main_window, "Impossible d'ouvrir le fichier.", "Vex", MB_OK | MB_ICONERROR); return; }
        if (!GetFileSizeEx(file, &size) || size.QuadPart < 0 || size.QuadPart > 1048576) {
            CloseHandle(file); MessageBoxA(main_window, "Fichier trop volumineux ou inaccessible.", "Vex", MB_OK | MB_ICONERROR); return;
        }
        length = (DWORD)size.QuadPart;
        text = (char *)malloc((size_t)length + 1);
        if (!text) { CloseHandle(file); MessageBoxA(main_window, "Memoire insuffisante.", "Vex", MB_OK | MB_ICONERROR); return; }
        if (!ReadFile(file, text, length, &done, NULL) || done != length || memchr(text, 0, done)) {
            free(text); CloseHandle(file); MessageBoxA(main_window, "Lecture incomplete ou fichier binaire.", "Vex", MB_OK | MB_ICONERROR); return;
        }
        CloseHandle(file);
        text[length] = 0;
        SetWindowTextA(edit, text);
        free(text);
        return;
    }
    length = (DWORD)GetWindowTextLengthA(edit);
    if (length > 1048576) { MessageBoxA(main_window, "Texte trop volumineux.", "Vex", MB_OK | MB_ICONERROR); return; }
    text = (char *)malloc((size_t)length + 1);
    if (!text) { MessageBoxA(main_window, "Memoire insuffisante.", "Vex", MB_OK | MB_ICONERROR); return; }
    GetWindowTextA(edit, text, (int)length + 1);
    length = (DWORD)strlen(text);
    done = GetFullPathNameA(path, MAX_PATH, full, &part);
    if (!done || done >= MAX_PATH || !part || part == full) goto error;
    memcpy(dir, full, (size_t)(part - full));
    dir[part - full] = 0;
    if (!GetTempFileNameA(dir, "vex", 0, temp)) goto error;
    file = CreateFileA(temp, GENERIC_WRITE, 0, NULL, TRUNCATE_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    if (file == INVALID_HANDLE_VALUE) goto error;
    if (!WriteFile(file, text, length, &wrote, NULL) || wrote != length || !FlushFileBuffers(file)) {
        CloseHandle(file); goto error;
    }
    if (!CloseHandle(file)) goto error;
    if (!MoveFileExA(temp, full, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)) goto error;
    free(text);
    return;
error:
    if (temp[0]) DeleteFileA(temp);
    free(text);
    MessageBoxA(main_window, "Impossible de sauvegarder le fichier.", "Vex", MB_OK | MB_ICONERROR);
}
"#); }
    if used_write { c.push_str(r#"
static void vex_write_file(const char *path, const char *text, int append) {
    FILE *file = fopen(path, append ? "ab" : "wb");
    int failed;
    if (!file) { MessageBoxA(main_window, "Impossible d'ouvrir le fichier.", "Vex", MB_OK | MB_ICONERROR); return; }
    failed = fputs(text, file) == EOF;
    if (fclose(file) != 0) failed = 1;
    if (failed) MessageBoxA(main_window, "Impossible d'ecrire le fichier.", "Vex", MB_OK | MB_ICONERROR);
}
"#); }
    if used_add { c.push_str(r#"
static void vex_add_task(HWND input, HWND combo, HWND list) {
    char title[2048], priority[1024], item[3072];
    int index;
    GetWindowTextA(input, title, sizeof(title));
    if (!title[0]) { MessageBoxA(main_window, "Saisissez une tache.", "Vex", MB_OK | MB_ICONWARNING); return; }
    index = (int)SendMessageA(combo, CB_GETCURSEL, 0, 0);
    if (index == CB_ERR || SendMessageA(combo, CB_GETLBTEXTLEN, index, 0) >= (LRESULT)sizeof(priority)) { MessageBoxA(main_window, "Priorite invalide.", "Vex", MB_OK | MB_ICONERROR); return; }
    SendMessageA(combo, CB_GETLBTEXT, index, (LPARAM)priority);
    if (strlen(title) + strlen(priority) + 4 >= sizeof(item)) { MessageBoxA(main_window, "Texte trop long.", "Vex", MB_OK | MB_ICONERROR); return; }
    strcpy(item, "["); strcat(item, priority); strcat(item, "] "); strcat(item, title);
    if (SendMessageA(list, LB_ADDSTRING, 0, (LPARAM)item) < 0) MessageBoxA(main_window, "Ajout impossible.", "Vex", MB_OK | MB_ICONERROR);
    else SetWindowTextA(input, "");
}
"#); }
    if used_remove { c.push_str(r#"
static void vex_remove_selected(HWND list) {
    LRESULT index = SendMessageA(list, LB_GETCURSEL, 0, 0);
    if (index == LB_ERR) { MessageBoxA(main_window, "Selectionnez une tache.", "Vex", MB_OK | MB_ICONWARNING); return; }
    if (MessageBoxA(main_window, "Supprimer la tache selectionnee ?", "Confirmation", MB_YESNO | MB_ICONQUESTION) == IDYES)
        SendMessageA(list, LB_DELETESTRING, (WPARAM)index, 0);
}
"#); }
    if used_save { c.push_str(r#"
static void vex_save_list(HWND list, const char *path) {
    LRESULT count = SendMessageA(list, LB_GETCOUNT, 0, 0), i;
    FILE *file = fopen(path, "wb");
    if (!file || count == LB_ERR) { if (file) fclose(file); MessageBoxA(main_window, "Impossible de sauvegarder.", "Vex", MB_OK | MB_ICONERROR); return; }
    for (i = 0; i < count; ++i) {
        LRESULT length = SendMessageA(list, LB_GETTEXTLEN, (WPARAM)i, 0);
        char *text;
        if (length == LB_ERR || !(text = (char*)malloc((size_t)length + 1))) { fclose(file); MessageBoxA(main_window, "Echec de sauvegarde.", "Vex", MB_OK | MB_ICONERROR); return; }
        SendMessageA(list, LB_GETTEXT, (WPARAM)i, (LPARAM)text);
        if (fputs(text, file) == EOF || fputc('\n', file) == EOF) { free(text); fclose(file); MessageBoxA(main_window, "Echec de sauvegarde.", "Vex", MB_OK | MB_ICONERROR); return; }
        free(text);
    }
    if (fclose(file) != 0) MessageBoxA(main_window, "Echec de sauvegarde.", "Vex", MB_OK | MB_ICONERROR);
}
"#); }
    if used_load { c.push_str(r#"
static void vex_load_list(HWND list, const char *path) {
    char line[4096];
    FILE *file = fopen(path, "rb");
    if (!file) return;
    SendMessageA(list, LB_RESETCONTENT, 0, 0);
    while (fgets(line, sizeof(line), file)) {
        size_t len = strlen(line);
        if (len && line[len-1] != '\n' && !feof(file)) { MessageBoxA(main_window, "Ligne de fichier trop longue.", "Vex", MB_OK | MB_ICONERROR); break; }
        while (len && (line[len-1] == '\n' || line[len-1] == '\r')) line[--len] = 0;
        if (SendMessageA(list, LB_ADDSTRING, 0, (LPARAM)line) < 0) { MessageBoxA(main_window, "Chargement incomplet.", "Vex", MB_OK | MB_ICONERROR); break; }
    }
    if (ferror(file)) MessageBoxA(main_window, "Lecture impossible.", "Vex", MB_OK | MB_ICONERROR);
    fclose(file);
}
"#); }
    c.push_str("static int vex_ready;\nstatic LRESULT CALLBACK proc(HWND h, UINT m, WPARAM w, LPARAM l) {\n switch(m) {\n case WM_COMMAND:\n if (!vex_ready) break;\n switch(LOWORD(w)) {\n");
    for (index, control) in p.controls.iter().enumerate() { if let Control::Button(_,_,_,_,list) = control {
        let id = 100 + index;
        c.push_str(&format!("case {id}: if (HIWORD(w) == BN_CLICKED) {{\n"));
        emit_actions(&mut c,list,&inputs,&p.variables,&controls,&ui)?;
        c.push_str("} return 0;\n");
    }}
    for (index, control) in p.controls.iter().enumerate() {
        let (name,is_dropdown) = match control {
            Control::Input(n,_,_,_,_) | Control::Textarea(n,_,_,_,_) | Control::List(n,_,_,_,_) | Control::Checklist(n,_,_,_,_) => (n,false),
            Control::Dropdown(n,_,_,_,_) => (n,true),
            _ => continue,
        };
        let events: Vec<_> = p.controls.iter().filter_map(|c| if let Control::Event(kind,target,body) = c { if target == name { Some((kind,body)) } else { None } } else { None }).collect();
        let events: Vec<_> = events.into_iter().filter(|(kind,_)| *kind != "check" && *kind != "uncheck").collect();
        if events.is_empty() { continue; }
        c.push_str(&format!("case {}:\n",100+index));
        for (kind,body) in events {
            let notification = match kind.as_str() { "change" => "EN_CHANGE", "select" if is_dropdown => "CBN_SELCHANGE", "select" => "LBN_SELCHANGE", _ => "LBN_DBLCLK" };
            c.push_str(&format!("if (HIWORD(w) == {notification}) {{\n"));
            emit_actions(&mut c,body,&inputs,&p.variables,&controls,&ui)?;
            c.push_str("}\n");
        }
        c.push_str("return 0;\n");
    }
    c.push_str("} break;\n");
    if has_checklists {
        c.push_str("case VEX_CHECK_CHANGE: if (!vex_ready) break; switch(w) {\n");
        for (index,control) in p.controls.iter().enumerate() { if let Control::Checklist(name,_,_,_,_) = control {
            c.push_str(&format!("case {}: ",index+100));
            for event in &p.controls { if let Control::Event(kind,target,body) = event { if target == name && (kind == "check" || kind == "uncheck") {
                c.push_str(if kind == "check" { "if (l) {\n" } else { "if (!l) {\n" });
                emit_actions(&mut c,body,&inputs,&p.variables,&controls,&ui)?; c.push_str("}\n");
            } } }
            c.push_str("return 0;\n");
        } }
        c.push_str("} break;\ncase WM_MEASUREITEM: if (l) { MEASUREITEMSTRUCT *item = (MEASUREITEMSTRUCT*)l; switch (item->CtlID) {\n");
        for (index,control) in p.controls.iter().enumerate() { if matches!(control, Control::Checklist(..)) { c.push_str(&format!("case {}: item->itemHeight = 22; return TRUE;\n",index+100)); } }
        c.push_str("} } break;\n");
    }
    if !styles.is_empty() || has_checklists {
        c.push_str("case WM_DRAWITEM: if (l) { DRAWITEMSTRUCT *item = (DRAWITEMSTRUCT*)l; switch (item->CtlID) {\n");
        for (index,control) in p.controls.iter().enumerate() { if matches!(control, Control::Checklist(..)) { c.push_str(&format!("case {}: vex_check_draw(item); return TRUE;\n",index+100)); } }
        for (index,control) in p.controls.iter().enumerate() {
            let (name,button) = match control {
                Control::Text(Some(name),_,_,_) | Control::Panel(name,_,_,_,_) => (name,false),
                Control::Button(Some(name),_,_,_,_) => (name,true), _ => continue,
            };
            if p.styles.contains_key(name) { c.push_str(&format!("case {}: vex_draw_style(item, &style_{name}, {}); return TRUE;\n",index+100,if button {1} else {0})); }
        }
        c.push_str("} } break;\n");
    }
    if has_status { c.push_str("case WM_SIZE: if (status_window) MoveWindow(status_window, 0, HIWORD(l) > 24 ? HIWORD(l)-24 : 0, LOWORD(l), 24, TRUE); return 0;\n"); }
    let styled_fields: Vec<_> = p.controls.iter().filter_map(|control| match control {
        Control::Input(name,_,_,_,_) | Control::Textarea(name,_,_,_,_) | Control::List(name,_,_,_,_) if p.styles.contains_key(name) => Some(name), _ => None,
    }).collect();
    if !styled_fields.is_empty() || p.dark {
        c.push_str("case WM_CTLCOLORSTATIC: case WM_CTLCOLOREDIT: case WM_CTLCOLORLISTBOX:\n");
        for name in &styled_fields {
            c.push_str(&format!("if ((HWND)l == field_{name} && style_{name}.brush) {{ SetTextColor((HDC)w, style_{name}.color); SetBkColor((HDC)w, style_{name}.bg); return (LRESULT)style_{name}.brush; }}\n"));
        }
        if p.dark { c.push_str("if (m == WM_CTLCOLORSTATIC) { SetTextColor((HDC)w, RGB(240,240,240)); SetBkColor((HDC)w, RGB(40,40,40)); return (LRESULT)dark_brush; }\n"); }
        c.push_str("break;\n");
    }
    c.push_str("case WM_TIMER: switch (w) {\n");
    let mut timer = 1u32;
    for control in &p.controls { if let Control::Timer(_,once,list) = control {
        c.push_str(&format!("case {timer}:\n")); if *once { c.push_str(&format!("KillTimer(h, {timer});\n")); } emit_actions(&mut c,list,&inputs,&p.variables,&controls,&ui)?; c.push_str("return 0;\n"); timer += 1;
    }}
    c.push_str("} break;\ncase WM_CLOSE:\n");
    for control in &p.controls { if let Control::Close(list) = control { emit_actions(&mut c,list,&inputs,&p.variables,&controls,&ui)?; } }
    c.push_str("DestroyWindow(h); return 0;\n case WM_DESTROY: PostQuitMessage(0); return 0;\n } return DefWindowProcA(h,m,w,l); }\nint WINAPI WinMain(HINSTANCE instance, HINSTANCE prev, LPSTR cmd, int show) {\n WNDCLASSA wc = {0}; MSG msg; (void)prev; (void)cmd;\n wc.lpfnWndProc = proc; wc.hInstance = instance; wc.lpszClassName = \"VexWindow\"; wc.hCursor = LoadCursor(NULL, IDC_ARROW);\n");
    c.push_str(if p.dark { " dark_brush = CreateSolidBrush(RGB(40,40,40)); wc.hbrBackground = dark_brush;\n" } else { " wc.hbrBackground = (HBRUSH)(COLOR_WINDOW + 1);\n" });
    c.push_str(&format!(" if (!RegisterClassA(&wc)) return 1;\n main_window = CreateWindowExA(0, wc.lpszClassName, {}, WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, CW_USEDEFAULT, {}, {}, NULL, NULL, instance, NULL);\n if (!main_window) return 1;\n",cstr(&p.title),p.width,p.height));
    for (name,style) in &styles {
        c.push_str(&format!(" {{ static const WCHAR font_name[] = {{{}}}; style_{name}.font = CreateFontW(-{}, 0, 0, 0, {}, {}, 0, 0, DEFAULT_CHARSET, 0, 0, DEFAULT_QUALITY, 0, font_name); style_{name}.brush = CreateSolidBrush(style_{name}.bg); }}\n",wide(&style.font),style.size,if style.bold {700} else {400},if style.italic {1} else {0}));
    }
    timer = 1;
    for (index,control) in p.controls.iter().enumerate() { let id = 100 + index; match control {
        Control::Variable(name, words) => emit_assignment(&mut c,name,words,&p.variables,&HashMap::new())?,
        Control::Panel(name,x,y,width,height) => c.push_str(&format!(" field_{name} = CreateWindowExA(0, \"STATIC\", \"\", WS_CHILD|WS_VISIBLE|WS_CLIPSIBLINGS|SS_OWNERDRAW, {x}, {y}, {width}, {height}, main_window, (HMENU)(INT_PTR){id}, instance, NULL);\n")),
        Control::Text(name,t,x,y) => {
            let assign=name.as_ref().map(|n|format!("field_{n} = ")).unwrap_or_default();
            let styled=name.as_ref().map(|n|p.styles.contains_key(n)).unwrap_or(false);
            let extra=if styled {"|SS_OWNERDRAW"} else {""};
            let menu=if styled {format!("(HMENU)(INT_PTR){id}")} else {"NULL".to_string()};
            c.push_str(&format!(" {assign}CreateWindowExA(0, \"STATIC\", {}, WS_CHILD|WS_VISIBLE{extra}, {x}, {y}, 300, 24, main_window, {menu}, instance, NULL);\n",cstr(t)));
        }
        Control::Input(n,placeholder,x,y,width) => c.push_str(&format!(" field_{n} = CreateWindowExA(WS_EX_CLIENTEDGE, \"EDIT\", \"\", WS_CHILD|WS_VISIBLE|ES_AUTOHSCROLL, {x}, {y}, {width}, 25, main_window, (HMENU)(INT_PTR){id}, instance, NULL);\n {{ static const WCHAR hint[] = {{{}}}; SendMessageW(field_{n}, 0x1501, 0, (LPARAM)hint); }}\n",wide(placeholder))),
        Control::Textarea(n,x,y,width,height) => c.push_str(&format!(" field_{n} = CreateWindowExA(WS_EX_CLIENTEDGE, \"EDIT\", \"\", WS_CHILD|WS_VISIBLE|WS_VSCROLL|ES_MULTILINE|ES_AUTOVSCROLL|ES_WANTRETURN, {x}, {y}, {width}, {height}, main_window, (HMENU)(INT_PTR){id}, instance, NULL);\n SendMessageA(field_{n}, EM_SETLIMITTEXT, 1048576, 0);\n")),
        Control::Button(name,t,x,y,_) => {
            let assign=name.as_ref().map(|n|format!("field_{n} = ")).unwrap_or_default();
            let kind=if name.as_ref().map(|n|p.styles.contains_key(n)).unwrap_or(false) {"BS_OWNERDRAW"} else {"BS_PUSHBUTTON"};
            c.push_str(&format!(" {assign}CreateWindowExA(0, \"BUTTON\", {}, WS_CHILD|WS_VISIBLE|{kind}, {x}, {y}, 110, 28, main_window, (HMENU)(INT_PTR){id}, instance, NULL);\n",cstr(t)));
        }
        Control::Checkbox(n,t,x,y,checked) => { c.push_str(&format!(" {{ HWND box = field_{n} = CreateWindowExA(0, \"BUTTON\", {}, WS_CHILD|WS_VISIBLE|BS_AUTOCHECKBOX, {x}, {y}, 190, 24, main_window, NULL, instance, NULL);",cstr(t))); if *checked { c.push_str(" SendMessageA(box, BM_SETCHECK, BST_CHECKED, 0);"); } c.push_str(" }\n"); }
        Control::Dropdown(n,items,x,y,width) => { c.push_str(&format!(" {{ HWND combo = field_{n} = CreateWindowExA(0, \"COMBOBOX\", \"\", WS_CHILD|WS_VISIBLE|CBS_DROPDOWNLIST|WS_VSCROLL, {x}, {y}, {width}, 200, main_window, (HMENU)(INT_PTR){id}, instance, NULL);\n")); for item in items { c.push_str(&format!(" SendMessageA(combo, CB_ADDSTRING, 0, (LPARAM){});\n",cstr(item))); } c.push_str(" SendMessageA(combo, CB_SETCURSEL, 0, 0); }\n"); }
        Control::List(n,x,y,width,height) => c.push_str(&format!(" field_{n} = CreateWindowExA(WS_EX_CLIENTEDGE, \"LISTBOX\", \"\", WS_CHILD|WS_VISIBLE|WS_VSCROLL|LBS_NOTIFY, {x}, {y}, {width}, {height}, main_window, (HMENU)(INT_PTR){id}, instance, NULL);\n")),
        Control::Checklist(n,x,y,width,height) => c.push_str(&format!(" field_{n} = CreateWindowExA(WS_EX_CLIENTEDGE, \"LISTBOX\", \"\", WS_CHILD|WS_VISIBLE|WS_TABSTOP|WS_VSCROLL|LBS_NOTIFY|LBS_OWNERDRAWFIXED|LBS_HASSTRINGS, {x}, {y}, {width}, {height}, main_window, (HMENU)(INT_PTR){id}, instance, NULL);\n if (field_{n}) {{ WNDPROC old = (WNDPROC)GetWindowLongPtrA(field_{n}, GWLP_WNDPROC); if (old && SetPropA(field_{n}, \"VexChecklistProc\", (HANDLE)old)) SetWindowLongPtrA(field_{n}, GWLP_WNDPROC, (LONG_PTR)vex_check_proc); }}\n")),
        Control::Status(t) => c.push_str(&format!(" status_window = CreateWindowExA(0, \"STATIC\", {}, WS_CHILD|WS_VISIBLE|SS_SUNKEN, 0, 0, 0, 24, main_window, NULL, instance, NULL);\n {{ RECT r; GetClientRect(main_window, &r); MoveWindow(status_window, 0, r.bottom > 24 ? r.bottom-24 : 0, r.right, 24, TRUE); }}\n",cstr(t))),
        Control::Timer(milliseconds,_,_) => { c.push_str(&format!(" SetTimer(main_window, {timer}, {milliseconds}, NULL);\n")); timer+=1; }
        Control::Shortcut(_,_,_) | Control::Start(_) | Control::Close(_) | Control::Event(_,_,_) => ()
    }}
    for control in &p.controls { if let Control::Panel(name,_,_,_,_) = control {
        c.push_str(&format!(" SetWindowPos(field_{name}, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE);\n"));
    }}
    for control in &p.controls {
        let (name,is_edit) = match control {
            Control::Input(name,_,_,_,_) | Control::Textarea(name,_,_,_,_) => (name,true),
            Control::List(name,_,_,_,_) => (name,false), _ => continue,
        };
        if let Some(style)=p.styles.get(name) {
            c.push_str(&format!(" if (style_{name}.font) SendMessageA(field_{name}, WM_SETFONT, (WPARAM)style_{name}.font, TRUE);\n"));
            if is_edit && style.padding>0 { c.push_str(&format!(" SendMessageA(field_{name}, EM_SETMARGINS, EC_LEFTMARGIN|EC_RIGHTMARGIN, MAKELPARAM({}, {}));\n",style.padding,style.padding)); }
        }
    }
    c.push_str(" vex_ready = 1; ShowWindow(main_window, show); UpdateWindow(main_window);\n");
    for control in &p.controls { if let Control::Start(list) = control { emit_actions(&mut c,list,&inputs,&p.variables,&controls,&ui)?; } }
    c.push_str(" while (GetMessageA(&msg, NULL, 0, 0) > 0) {\n");
    if p.controls.iter().any(|control| matches!(control, Control::Shortcut(..))) {
        c.push_str(" if ((msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN) && (msg.hwnd == main_window || IsChild(main_window, msg.hwnd))) {\n int mods = ((GetKeyState(VK_CONTROL) & 0x8000) ? 1 : 0) | ((GetKeyState(VK_SHIFT) & 0x8000) ? 2 : 0) | ((GetKeyState(VK_MENU) & 0x8000) ? 4 : 0);\n");
        for control in &p.controls { if let Control::Shortcut(key,mods,body) = control {
            c.push_str(&format!(" if (msg.wParam == {key} && mods == {mods}) {{\n"));
            emit_actions(&mut c,body,&inputs,&p.variables,&controls,&ui)?; c.push_str(" continue; }\n");
        }}
        c.push_str(" }\n");
    }
    c.push_str(" TranslateMessage(&msg); DispatchMessageA(&msg); }\n");
    for (name,_) in &styles { c.push_str(&format!(" if (style_{name}.font) DeleteObject(style_{name}.font); if (style_{name}.brush) DeleteObject(style_{name}.brush);\n")); }
    if p.dark { c.push_str(" DeleteObject(dark_brush);\n"); }
    c.push_str(" return 0;\n}\n");
    Ok(c)
}
fn find_compiler() -> Option<(String,Vec<String>)> {
    let mut choices: Vec<(String,Vec<String>)> = Vec::new();
    if let Ok(local) = env::var("LOCALAPPDATA") { choices.push((Path::new(&local).join("Vex/tcc/tcc.exe").to_string_lossy().into_owned(),vec![])); }
    choices.extend([(String::from("tcc"),vec![]),(String::from("zig"),vec!["cc".into()]),(String::from("gcc"),vec![]),(String::from("cl"),vec![])]);
    for (program,args) in choices {
        let test = if program.ends_with("cl") { "/?" } else { "--version" };
        if Command::new(&program).arg(test).output().is_ok() { return Some((program,args)); }
    }
    None
}
#[cfg(windows)]
fn install_compiler() -> Result<(),String> {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
    let script = env::temp_dir().join(format!("vex-installer-{}-{stamp}.ps1",std::process::id()));
    fs::write(&script, include_str!("../install.ps1")).map_err(|e| format!("création de l'installateur : {e}"))?;
    let output = Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-ExecutionPolicy","Bypass","-File"]).arg(&script).arg("-CompilerOnly").output();
    let _ = fs::remove_file(&script);
    let output = output.map_err(|e| format!("démarrage de PowerShell impossible : {e}"))?;
    if !output.status.success() { return Err(format!("installation de TCC impossible :\n{}{}",String::from_utf8_lossy(&output.stdout),String::from_utf8_lossy(&output.stderr))); }
    Ok(())
}
fn compiler() -> Result<(String,Vec<String>),String> {
    if let Some(compiler) = find_compiler() { return Ok(compiler); }
    #[cfg(windows)]
    {
        eprintln!("Aucun compilateur C trouvé : installation de TinyCC dans LOCALAPPDATA.");
        install_compiler()?;
        return find_compiler().ok_or_else(|| "TCC introuvable après installation".into());
    }
    #[cfg(not(windows))]
    Err("aucun compilateur C trouvé : installez tcc, zig, gcc ou les outils MSVC".into())
}
fn compile(c: &str, output: &Path) -> Result<(),String> {
    let (tool, mut args) = compiler()?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
    let tmp = env::temp_dir().join(format!("vex-{}-{stamp}.c",std::process::id()));
    fs::write(&tmp,c).map_err(|e| e.to_string())?;
    let name = Path::new(&tool).file_stem().and_then(|s|s.to_str()).unwrap_or("");
    if name.eq_ignore_ascii_case("cl") { args.extend(["/nologo".into(),"/O1".into(),tmp.to_string_lossy().into_owned(),format!("/Fe:{}",output.display()),"/link".into(),"/SUBSYSTEM:WINDOWS".into(),"user32.lib".into(),"gdi32.lib".into(),"comdlg32.lib".into()]); }
    else if name.eq_ignore_ascii_case("tcc") { args.extend(["-mwindows".into(),tmp.to_string_lossy().into_owned(),"-o".into(),output.to_string_lossy().into_owned(),"-luser32".into(),"-lgdi32".into(),"-lcomdlg32".into()]); }
    else { args.extend(["-Os".into(),"-s".into(),"-Wl,--subsystem,windows".into(),tmp.to_string_lossy().into_owned(),"-o".into(),output.to_string_lossy().into_owned(),"-luser32".into(),"-lgdi32".into(),"-lcomdlg32".into()]); }
    let result = Command::new(&tool).args(&args).output();
    let _ = fs::remove_file(&tmp);
    let result = result.map_err(|e| format!("échec du lancement de {tool} : {e}"))?;
    if !result.status.success() { return Err(format!("échec de {tool} pour {}. Si l'exécutable existe déjà, fermez-le et vérifiez les permissions du dossier.\n{}{}",output.display(),String::from_utf8_lossy(&result.stdout),String::from_utf8_lossy(&result.stderr))); }
    Ok(())
}
#[cfg(windows)]
fn sign_executable(path: &Path) -> Result<(),String> {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
    let script = env::temp_dir().join(format!("vex-sign-{}-{stamp}.ps1",std::process::id()));
    fs::write(&script, include_str!("../sign.ps1")).map_err(|e| e.to_string())?;
    let output = Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-ExecutionPolicy","Bypass","-File"]).arg(&script).arg("-Executable").arg(path).output();
    let _ = fs::remove_file(&script);
    let output = output.map_err(|e| e.to_string())?;
    if !output.status.success() { return Err(format!("signature impossible :\n{}{}",String::from_utf8_lossy(&output.stdout),String::from_utf8_lossy(&output.stderr))); }
    print!("{}",String::from_utf8_lossy(&output.stdout));
    Ok(())
}
#[cfg(not(windows))]
fn sign_executable(_path: &Path) -> Result<(),String> { Err("la signature Authenticode nécessite Windows".into()) }
fn arguments_fichier(args: &[String]) -> Result<(&str,&Path,Option<&Path>),String> {
    let usage="usage : vex <check|build|run> fichier.vx ; vex build fichier.vx --out dossier ; vex sign fichier.exe ; vex version";
    if args.len()<3 || !["check","build","run"].contains(&args[1].as_str()) { return Err(usage.into()); }
    let mode=args[1].as_str();
    match args.len() {
        3 if !args[2].starts_with("--") => Ok((mode,Path::new(&args[2]),None)),
        5 if mode=="build" && args[2]=="--out" && !args[3].starts_with("--") && !args[4].starts_with("--") => Ok((mode,Path::new(&args[4]),Some(Path::new(&args[3])))),
        5 if mode=="build" && args[3]=="--out" && !args[2].starts_with("--") && !args[4].starts_with("--") => Ok((mode,Path::new(&args[2]),Some(Path::new(&args[4])))),
        _ => Err(usage.into()),
    }
}
fn main_impl() -> Result<(),String> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && args[1] == "version" { println!("Vex 0.1.0 - prototype Win32"); return Ok(()); }
    if args.len() == 3 && args[1] == "sign" { return sign_executable(Path::new(&args[2])); }
    let (mode,path,out_dir) = arguments_fichier(&args)?;
    if let Some(dir)=out_dir { if !dir.is_dir() { return Err(format!("dossier de sortie inexistant ou inaccessible : {}",dir.display())); } }
    let mut lines = Vec::new(); read_lines(path,&mut Vec::new(),&mut HashSet::new(),&mut lines)?;
    let p = parse(&lines)?; let c = generate(&p)?;
    if mode == "check" { println!("Syntaxe valide."); return Ok(()); }
    let output = if mode == "run" { let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos(); env::temp_dir().join(format!("vex-{}-{stamp}.exe",std::process::id())) } else if let Some(dir)=out_dir {
        let name=path.file_stem().ok_or("nom de source invalide")?; dir.join(name).with_extension("exe")
    } else { path.with_extension("exe") };
    if let (Ok(source),Ok(destination))=(fs::canonicalize(path),fs::canonicalize(&output)) { if source==destination { return Err("la sortie ne peut pas écraser la source".into()); } }
    compile(&c,&output)?;
    println!("{} : {:.1} Ko",output.display(),fs::metadata(&output).map_err(|e|e.to_string())?.len() as f64 / 1024.0);
    if mode == "run" { let status = Command::new(&output).status(); let _ = fs::remove_file(&output); let status = status.map_err(|e|e.to_string())?; if !status.success() { return Err(format!("application terminée avec {status}")); } }
    Ok(())
}
fn main() -> ExitCode { match main_impl() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("Erreur : {e}"); ExitCode::FAILURE } } }

#[cfg(test)]
mod tests {
    use super::*;
    fn line(indent:usize,s:&str)->Line { Line { file: "test.vx".into(), number: 1, indent, words: tokens(s).unwrap() } }
    #[test] fn options_de_sortie() {
        let args=|v:&[&str]|v.iter().map(|s|s.to_string()).collect::<Vec<_>>();
        let a=args(&["vex","build","a.vx","--out","dossier"]); let (mode,path,out)=arguments_fichier(&a).unwrap();
        assert_eq!(mode,"build"); assert_eq!(path,Path::new("a.vx")); assert_eq!(out,Some(Path::new("dossier")));
        let a=args(&["vex","build","--out","dossier","a.vx"]); assert_eq!(arguments_fichier(&a).unwrap().1,Path::new("a.vx"));
        assert!(arguments_fichier(&args(&["vex","check","a.vx","--out","dossier"])).is_err());
        assert!(arguments_fichier(&args(&["vex","build","--out","a.vx"])).is_err());
    }
    #[test] fn exemples_documentation_et_skills_valides() {
        let skill = include_str!("../.agents/skills/vex/SKILL.md");
        assert_eq!(skill, include_str!("../.claude/skills/vex/SKILL.md"));
        assert_eq!(skill, include_str!("../.gemini/skills/vex/SKILL.md"));
        for (nom, doc) in [
            ("README.md", include_str!("../README.md")),
            ("GUIDE_APPRENTISSAGE.md", include_str!("../GUIDE_APPRENTISSAGE.md")),
            ("SKILL.md", skill),
        ] {
            let mut sections = doc.split("```vex\n").skip(1);
            while let Some(section) = sections.next() {
                let code = section.split("```").next().expect("fin de bloc");
                let lignes: Vec<Line> = code.lines().enumerate().filter_map(|(i, raw)| {
                    let indent = raw.chars().take_while(|c| *c == ' ').count();
                    let words = tokens(&raw[indent..]).expect("jetons Vex valides");
                    if words.is_empty() { None } else { Some(Line { file: nom.into(), number: i + 1, indent, words }) }
                }).collect();
                let programme = parse(&lignes).unwrap_or_else(|e| panic!("{nom} : {e}"));
                generate(&programme).unwrap_or_else(|e| panic!("{nom} : {e}"));
            }
        }
    }
    #[test] fn exemple_valide() {
        let p = parse(&[line(0,"window \"App\" size 400x200 dark"), line(4,"input username \"Nom\" at 20, 55 width 220"),line(4,"button \"Bonjour\" at 250, 55"),line(8,"popup \"Salut\" \"Bonjour {username}\"")]).unwrap();
        assert!(generate(&p).unwrap().contains("GetWindowTextA(field_username"));
    }
    #[test] fn champ_inconnu() { assert!(parse(&[line(0,"window \"App\" size 400x200 light"),line(4,"button \"A\" at 1, 2"),line(8,"popup \"T\" \"{missing}\"")]).is_err()); }
    #[test] fn controles_et_evenements() {
        let p = parse(&[
            line(0, "window \"Test\" size 720x480 dark"),
            line(4, "input entree \"Nom\" at 20, 20 width 200"),
            line(4, "checkbox auto \"Auto\" at 20, 50 checked"),
            line(4, "dropdown priorite [\"Low\", \"High\"] at 220, 50 width 140"),
            line(4, "list taches at 20, 100 size 680x260"),
            line(4, "status \"Pret\" at bottom"),
            line(4, "on start"), line(8, "set text of status to \"Bonjour {entree}\""),
            line(4, "every 5 seconds"), line(8, "clear input entree"),
            line(4, "on close"), line(8, "popup \"Fin\" \"Au revoir\""),
        ]).unwrap();
        let c = generate(&p).unwrap();
        for pattern in ["BS_AUTOCHECKBOX", "CB_ADDSTRING", "LISTBOX", "WM_SIZE", "WM_TIMER", "WM_CLOSE", "SetTimer(main_window, 1, 5000", "SetWindowTextA(status_window"] { assert!(c.contains(pattern), "{pattern}"); }
    }
    #[test] fn controles_invalides() {
        assert!(parse(&[line(0,"window \"A\" size 400x200 light"),line(4,"every 0 seconds")]).is_err());
        assert!(parse(&[line(0,"window \"A\" size 400x200 light"),line(4,"on close"),line(8,"close")]).is_err());
        assert!(parse(&[line(0,"window \"A\" size 400x200 light"),line(4,"button \"X\" at 1, 2"),line(8,"clear input absent")]).is_err());
    }
    #[test] fn application_taches() {
        let mut lines = Vec::new();
        read_lines(Path::new("examples/task_manager.vx"), &mut Vec::new(), &mut HashSet::new(), &mut lines).unwrap();
        let code = generate(&parse(&lines).unwrap()).unwrap();
        for pattern in ["vex_add_task(field_task_input, field_priority_box, field_task_list)", "vex_remove_selected(field_task_list)", "vex_save_list(field_task_list", "vex_load_list(field_task_list", "BM_GETCHECK"] { assert!(code.contains(pattern), "{pattern}"); }
    }
    #[test] fn references_de_controles_verifiees() {
        let source = [line(0, "window \"Test\" size 400x200 light"), line(4, "button \"Ajouter\" at 20, 20"), line(8, "add input absent with dropdown absent to list absent")];
        assert!(parse(&source).is_err());
    }
    #[test] fn variables_et_expressions() {
        let mut lines = Vec::new();
        read_lines(Path::new("examples/compteur.vx"), &mut Vec::new(), &mut HashSet::new(), &mut lines).unwrap();
        let p = parse(&lines).unwrap();
        assert_eq!(p.variables.get("count"), Some(&Type::Nombre));
        assert_eq!(p.variables.get("enabled"), Some(&Type::Booleen));
        assert_eq!(p.variables.get("label"), Some(&Type::Texte));
        let code = generate(&p).unwrap();
        for pattern in ["static double var_count", "static int var_enabled", "static char var_label[4096]", "var_count = (var_count +", "snprintf(value"] { assert!(code.contains(pattern), "{pattern}"); }
    }
    #[test] fn affectation_type_invalide() {
        let source = [line(0,"window \"X\" size 400x200 light"), line(4,"set count = 0"), line(4,"button \"X\" at 1, 2"), line(8,"set count = true")];
        assert!(parse(&source).is_err());
        assert!(parse(&[line(0,"window \"X\" size 400x200 light"),line(4,"set true = 1")]).is_err());
    }
    #[test] fn conditions_et_boucles_imbriquees() {
        let mut lines = Vec::new();
        read_lines(Path::new("examples/conditions.vx"), &mut Vec::new(), &mut HashSet::new(), &mut lines).unwrap();
        let code = generate(&parse(&lines).unwrap()).unwrap();
        for pattern in ["for (vex_i = 0;", "if ((var_count <", "else if ((var_count ==", "while ((var_count <", "else {"] { assert!(code.contains(pattern), "{pattern}"); }
    }
    #[test] fn erreurs_de_bloc_et_de_type() {
        let base = [line(0,"window \"X\" size 400x200 light"),line(4,"set count = 0"),line(4,"button \"X\" at 1, 2")];
        let mut bad = base.to_vec(); bad.extend([line(8,"if count"),line(12,"set count = 1")]); assert!(parse(&bad).is_err());
        let mut bad = base.to_vec(); bad.extend([line(8,"repeat true times"),line(12,"set count = 1")]); assert!(parse(&bad).is_err());
        let mut bad = base.to_vec(); bad.push(line(8,"if true")); assert!(parse(&bad).is_err());
        let mut bad = base.to_vec(); bad.push(line(8,"else")); assert!(parse(&bad).is_err());
        let mut bad = base.to_vec(); bad.extend([line(8,"if true"),line(12,"set count = 1"),line(10,"set count = 2")]); assert!(parse(&bad).is_err());
    }
    #[test] fn actions_imbriquees_controles() {
        let source = [line(0,"window \"X\" size 400x200 light"),line(4,"list taches at 1, 1 size 100x100"),line(4,"on start"),line(8,"if true"),line(12,"load list taches from \"x.txt\"")];
        let code = generate(&parse(&source).unwrap()).unwrap();
        assert!(code.contains("static void vex_load_list"));
        let source = [line(0,"window \"X\" size 400x200 light"),line(4,"on close"),line(8,"if true"),line(12,"close")];
        assert!(parse(&source).is_err());
    }
    #[test] fn ecriture_fichiers() {
        let source = [line(0,"window \"X\" size 400x200 light"),line(4,"set data = \"Bonjour\""),line(4,"on start"),line(8,"if true"),line(12,"save \"a.txt\" with data"),line(12,"append \"a.txt\" with \" !\"")];
        let code = generate(&parse(&source).unwrap()).unwrap();
        assert!(code.contains("static void vex_write_file"));
        assert!(code.contains("vex_write_file(\"a.txt\", var_data, 0)"));
        assert!(code.contains("vex_write_file(\"a.txt\", \" !\", 1)"));
        let invalid = [line(0,"window \"X\" size 400x200 light"),line(4,"on start"),line(8,"save \"a.txt\" with 1")];
        assert!(parse(&invalid).is_err());
    }
    #[test] fn editeur_et_dialogues() {
        let mut lines = Vec::new();
        read_lines(Path::new("examples/notes.vx"), &mut Vec::new(), &mut HashSet::new(), &mut lines).unwrap();
        let code = generate(&parse(&lines).unwrap()).unwrap();
        for pattern in ["ES_MULTILINE", "GetOpenFileNameA", "GetSaveFileNameA", "MoveFileExA", "EN_CHANGE", "vex_edit_file(field_notes, NULL, 0)", "vex_edit_file(field_notes, NULL, 1)"] { assert!(code.contains(pattern), "{pattern}"); }
    }
    #[test] fn evenements_validation() {
        let valid = [line(0,"window \"X\" size 400x200 light"),line(4,"list tasks at 1, 1 size 100x100"),line(4,"on select tasks"),line(8,"popup \"X\" \"Y\""),line(4,"on double_click tasks"),line(8,"popup \"X\" \"Y\"")];
        let code = generate(&parse(&valid).unwrap()).unwrap();
        assert!(code.contains("LBN_SELCHANGE")); assert!(code.contains("LBN_DBLCLK"));
        let duplicate = [line(0,"window \"X\" size 400x200 light"),line(4,"list tasks at 1, 1 size 100x100"),line(4,"on select tasks"),line(8,"close"),line(4,"on select tasks"),line(8,"close")];
        assert!(parse(&duplicate).is_err());
        let invalid = [line(0,"window \"X\" size 400x200 light"),line(4,"list tasks at 1, 1 size 100x100"),line(4,"on change tasks"),line(8,"close")];
        assert!(parse(&invalid).is_err());
        let missing = [line(0,"window \"X\" size 400x200 light"),line(4,"on start"),line(8,"load input missing from dialog")];
        assert!(parse(&missing).is_err());
    }
    #[test] fn controles_dynamiques() {
        let mut lines = Vec::new();
        read_lines(Path::new("examples/texte_dynamique.vx"), &mut Vec::new(), &mut HashSet::new(), &mut lines).unwrap();
        let code=generate(&parse(&lines).unwrap()).unwrap();
        for pattern in ["static HWND field_message;", "static HWND field_modifier;", "field_message = CreateWindowExA", "field_modifier = CreateWindowExA", "SetWindowTextA(field_message, text)", "SetWindowTextA(field_modifier, text)", "SetWindowTextA(field_nom, text)", "SetWindowTextA(status_window, text)", "ShowWindow(field_nom, SW_HIDE)", "ShowWindow(status_window, SW_SHOW)", "EnableWindow(field_modifier, FALSE)"] { assert!(code.contains(pattern), "{pattern}"); }
    }
    #[test] fn controles_dynamiques_invalides() {
        let root = line(0,"window \"X\" size 400x200 light");
        let button = line(4,"button \"X\" at 10, 10");
        for action in ["set text of absent to \"X\"", "hide absent", "enable absent", "set text of status to \"X\""] {
            assert!(parse(&[root.clone(),button.clone(),line(8,action)]).is_err(), "{action}");
        }
        assert!(parse(&[root.clone(),line(4,"text status \"X\" at 1, 2")]).is_err());
        assert!(parse(&[root.clone(),line(4,"text duplicate \"X\" at 1, 2"),line(4,"button duplicate \"Y\" at 1, 2")]).is_err());
        assert!(parse(&[root.clone(),line(4,"checkbox actif \"X\" at 1, 2"),button.clone(),line(8,"set text of actif to \"Y\"")]).is_err());
        assert!(parse(&[root,button,line(8,"set text of invisible to \"{missing}\"")]).is_err());
    }
    #[test] fn minuteur_ponctuel() {
        let lines=[line(0,"window \"X\" size 400x200 light"), line(4,"after 250 ms"), line(8,"popup \"Fin\" \"Bonjour\"")];
        let c = generate(&parse(&lines).unwrap()).unwrap();
        assert!(c.contains("SetTimer(main_window, 1, 250, NULL)"));
        assert!(c.contains("KillTimer(h, 1)"));
        assert!(parse(&[line(0,"window \"X\" size 400x200 light"),line(4,"after 0 ms")]).is_err());
    }
    #[test] fn raccourcis_et_deplacements() {
        let lines=[line(0,"window \"X\" size 400x200 light"),line(4,"text message \"X\" at 1, 2"),line(4,"on shortcut \"Ctrl+S\""),line(8,"move message to 20, 30"),line(8,"resize message to 200x40"),line(4,"on key \"Escape\""),line(8,"close"),line(4,"every 16 ms"),line(8,"if key_down(\"Space\")"),line(12,"hide message")];
        let code=generate(&parse(&lines).unwrap()).unwrap();
        for pattern in ["msg.wParam == 83 && mods == 1", "msg.wParam == 27 && mods == 0", "IsChild(main_window, msg.hwnd)", "SetWindowPos(field_message, NULL, 20, 30", "SetWindowPos(field_message, NULL, 0, 0, 200, 40", "SetTimer(main_window, 1, 16, NULL)", "GetAsyncKeyState(32)"] { assert!(code.contains(pattern),"{pattern}"); }
        for bad in ["on shortcut \"Ctrl+Bad\"", "on key \"Ctrl+A\"", "on shortcut \"A\""] { assert!(parse(&[lines[0].clone(),line(4,bad)]).is_err()); }
        assert!(parse(&[lines[0].clone(),line(4,"on key \"Escape\""),line(4,"on key \"Esc\"")]).is_err());
        assert!(parse(&[lines[0].clone(),line(4,"on start"),line(8,"move absent to 1, 2")]).is_err());
        assert!(parse(&[lines[0].clone(),line(4,"text t \"x\" at 0, 0"),line(4,"on start"),line(8,"resize t to 0x5")]).is_err());
    }
    #[test] fn collisions_et_bip() {
        let lines=[line(0,"window \"X\" size 400x200 light"),line(4,"on start"),line(8,"if collides(0, 0, 20, 20, 10, 10, 5, 5)"),line(12,"beep 440, 100")];
        let code=generate(&parse(&lines).unwrap()).unwrap(); assert!(code.contains("Beep((DWORD)f, (DWORD)d)"));
        assert!(code.contains(" > 0 &&"));
        assert!(parse(&[lines[0].clone(),line(4,"on start"),line(8,"if collides(1, 2)"),line(12,"close")]).is_err());
        assert!(parse(&[lines[0].clone(),line(4,"on start"),line(8,"beep true, 100")]).is_err());
    }
    #[test] fn styles_et_panneaux() {
        let mut lines=Vec::new();
        read_lines(Path::new("examples/carte_stylisee.vx"),&mut Vec::new(),&mut HashSet::new(),&mut lines).unwrap();
        let p=parse(&lines).unwrap();
        assert_eq!(p.styles["titre"].color, 0x00d7ff); assert_eq!(p.styles["titre"].bg, 0x302010);
        assert_eq!(p.styles["titre"].size, 20); assert!(p.styles["titre"].bold); assert!(p.styles["titre"].italic);
        assert_eq!(p.styles["notes"].padding, 6);
        let code=generate(&p).unwrap();
        for pattern in ["case WM_DRAWITEM", "vex_draw_style(item", "SS_OWNERDRAW", "BS_OWNERDRAW", "style_titre.color = 255", "style_carte.bg = 2105376", "LB_RESETCONTENT", "CreateFontW", "WM_CTLCOLOREDIT", "EM_SETMARGINS"] { assert!(code.contains(pattern),"{pattern}"); }
        let root=line(0,"window \"X\" size 400x200 light");
        assert!(parse(&[root.clone(),line(4,"text t \"x\" at 0, 0 color #ffZZ00")]).is_err());
        assert!(parse(&[root.clone(),line(4,"panel p at 0, 0 size 0x30")]).is_err());
        assert!(parse(&[root.clone(),line(4,"input n \"x\" at 0, 0 width 20 border red")]).is_err());
        assert!(parse(&[root.clone(),line(4,"text t \"x\" at 0, 0"),line(4,"on start"),line(8,"set color of t to red")]).is_err());
        assert_eq!(tokens("close #abcdef").unwrap(),vec!["close"]);
        assert_eq!(tokens("#abcdef").unwrap(),Vec::<String>::new());
        assert!(parse(&[root,line(4,"on start"),line(8,"clear list absent")]).is_err());
    }
    #[test] fn constructeur_visuel_genere_du_vex_valide() {
        let source="window \"Test\" size 720x480 light\n";
        for kind in 0..studio_design::TYPES.len() { for style in 0..studio_design::STYLES.len() {
            let code=studio_design::ajouter(source,kind,style,20,30).unwrap();
            let lignes: Vec<Line>=code.lines().map(|raw| line(raw.len()-raw.trim_start().len(),raw.trim_start())).collect();
            generate(&parse(&lignes).unwrap_or_else(|e|panic!("outil {kind}, style {style} : {e}"))).unwrap();
            let changed=if kind == 9 { studio_design::modifier_fenetre(&code,Some("Nouvelle"),Some("640x480")).unwrap() } else { studio_design::deplacer(&code,0,60,80).unwrap() };
            let lignes: Vec<Line>=changed.lines().map(|raw| line(raw.len()-raw.trim_start().len(),raw.trim_start())).collect();
            parse(&lignes).unwrap();
            if [0,1,2,3,6,8].contains(&kind) {
                let changed=studio_design::modifier(&changed,0,None,None,Some(style)).unwrap();
                let lignes: Vec<Line>=changed.lines().map(|raw| line(raw.len()-raw.trim_start().len(),raw.trim_start())).collect();
                parse(&lignes).unwrap();
            }
        } }
    }
    #[test] fn operations_avancees_listes() {
        let mut lignes=Vec::new(); read_lines(Path::new("examples/listes_avancees.vx"),&mut Vec::new(),&mut HashSet::new(),&mut lignes).unwrap();
        let code=generate(&parse(&lignes).unwrap()).unwrap();
        for motif in ["vex_selected_text(field_taches", "vex_is_checked(field_taches", "vex_insert_item(field_taches", "vex_set_item(field_taches", "vex_set_checked(field_taches", "vex_combo_text(field_priorite", "BM_GETCHECK"] { assert!(code.contains(motif), "{motif}"); }
        let root=line(0,"window \"X\" size 400x200 light");
        let liste=line(4,"list elements at 1, 1 size 100x100");
        assert!(parse(&[root.clone(),liste.clone(),line(4,"on start"),line(8,"if is_checked(elements, 0)"),line(12,"close")]).is_err());
        assert!(parse(&[root.clone(),liste.clone(),line(4,"on start"),line(8,"set checked of item 0 of elements to true")]).is_err());
        assert!(parse(&[root.clone(),liste.clone(),line(4,"on start"),line(8,"insert \"X\" at 0 into checklist elements")]).is_err());
        assert!(parse(&[root.clone(),liste.clone(),line(4,"on start"),line(8,"set item true of elements to \"X\"")]).is_err());
        assert!(parse(&[root.clone(),liste.clone(),line(4,"on start"),line(8,"set item 0 of absent to \"X\"")]).is_err());
        assert!(parse(&[root,liste,line(4,"on start"),line(8,"if count of absent > 0"),line(12,"close")]).is_err());
    }
    #[test] fn checklist_persistance_syntaxe() {
        let mut lignes=Vec::new();
        read_lines(Path::new("examples/taskflow_checklist.vx"),&mut Vec::new(),&mut HashSet::new(),&mut lignes).unwrap();
        let code=generate(&parse(&lignes).unwrap()).unwrap();
        for motif in ["vex_save_checklist", "vex_load_checklist", "VEXCHECKLIST1", "MOVEFILE_REPLACE_EXISTING", "BM_GETCHECK"] { assert!(code.contains(motif), "{motif}"); }
        let root=line(0,"window \"X\" size 400x200 light");
        let check=line(4,"checklist choix at 1, 1 size 100x100");
        assert!(parse(&[root.clone(),check.clone(),line(4,"on start"),line(8,"save checklist choix to \"a.txt\" if checked absent")]).is_err());
        assert!(parse(&[root.clone(),line(4,"list choix at 1, 1 size 100x100"),line(4,"on start"),line(8,"load checklist choix from \"a.txt\"")]).is_err());
        assert!(parse(&[root,check,line(4,"on start"),line(8,"save list choix to \"a.txt\"")]).is_err());
    }
    #[test] fn checklist_syntaxe_et_validation() {
        let mut lignes=Vec::new();
        read_lines(Path::new("examples/checklist.vx"),&mut Vec::new(),&mut HashSet::new(),&mut lignes).unwrap();
        let code=generate(&parse(&lignes).unwrap()).unwrap();
        for motif in ["LBS_OWNERDRAWFIXED", "LB_SETITEMDATA", "VEX_CHECK_CHANGE", "vex_check_toggle", "DFCS_CHECKED", "case WM_MEASUREITEM", "case WM_DRAWITEM"] { assert!(code.contains(motif), "{motif}"); }
        let root=line(0,"window \"X\" size 400x200 light");
        let check=line(4,"checklist choix at 1, 1 size 100x100");
        let liste=line(4,"list choix at 1, 1 size 100x100");
        assert!(parse(&[root.clone(),check.clone(),line(4,"on check choix"),line(8,"close"),line(4,"on check choix"),line(8,"close")]).is_err());
        assert!(parse(&[root.clone(),liste.clone(),line(4,"on check choix"),line(8,"close")]).is_err());
        assert!(parse(&[root.clone(),liste,line(4,"on start"),line(8,"add \"x\" checked to checklist choix")]).is_err());
        assert!(parse(&[root.clone(),check.clone(),line(4,"on start"),line(8,"add \"{absent}\" to checklist choix")]).is_err());
        assert!(parse(&[root.clone(),check,line(4,"on start"),line(8,"add \"x\" to list choix")]).is_err());
        assert!(parse(&[root,line(4,"checklist choix at 1, 1 size 0x100")]).is_err());
    }
    #[test] fn listes_et_fichiers() {
        let lines=[line(0,"window \"X\" size 400x200 light"),line(4,"list elements at 1, 1 size 100x100"),line(4,"set nom = \"test\""),line(4,"on start"),line(8,"add \"Bonjour {nom}\" to list elements"),line(8,"remove selected from list elements"),line(8,"if file_exists(\"notes.txt\")"),line(12,"clear list elements")];
        let code=generate(&parse(&lines).unwrap()).unwrap();
        for pattern in ["LB_ADDSTRING", "LB_DELETESTRING", "LB_RESETCONTENT", "vex_file_exists(\"notes.txt\")"] { assert!(code.contains(pattern)); }
        assert!(parse(&[lines[0].clone(),line(4,"on start"),line(8,"if file_exists(123)"),line(12,"close")]).is_err());
        assert!(parse(&[lines[0].clone(),line(4,"on start"),line(8,"add \"X\" to list absent")]).is_err());
    }
    #[test] fn tous_les_modeles_studio_sont_valides() {
        use crate::studio_library::{Contexte, MODELES};
        let base = "window \"Test\" size 720x480 light\n    set compteur = 0\n    set selection = \"\"\n    input nom \"Nom\" at 20, 20 width 200\n    textarea notes at 20, 50 size 200x100\n    text message \"Texte\" at 20, 160\n    text titre \"Titre\" at 20, 190 color red\n    list elements at 20, 220 size 200x100\n    checklist taches at 20, 330 size 200x100\n    dropdown choix [\"Un\", \"Deux\"] at 230, 20 width 120\n    checkbox actif \"Actif\" at 230, 50 checked\n    button action \"Action\" at 230, 80\n        popup \"Test\" \"OK\"\n    status \"Pret\" at bottom\n";
        for modele in MODELES {
            if modele.contexte == Contexte::Import { continue; }
            let source = match modele.contexte {
                Contexte::Projet => modele.code.to_string(),
                Contexte::Declaration => format!("window \"Test\" size 720x480 light\n{}",modele.code),
                Contexte::Evenement => format!("{base}{}",modele.code),
                Contexte::Action => format!("{base}    button \"Tester\" at 230, 120\n{}",modele.code),
                Contexte::Import => unreachable!(),
            };
            let lignes: Vec<Line>=source.lines().map(|raw| line(raw.len()-raw.trim_start().len(),raw.trim_start())).collect();
            let program=parse(&lignes).unwrap_or_else(|e|panic!("{} / {} : {e}",modele.categorie,modele.nom));
            generate(&program).unwrap_or_else(|e|panic!("{} / {} : {e}",modele.categorie,modele.nom));
        }
        let results=crate::studio_library::chercher("evenement echap");
        assert!(results.iter().any(|i|MODELES[*i].nom=="Touche Échap"));
        assert!(crate::studio_library::chercher("inexistantxyz").is_empty());
        assert_eq!(crate::studio_library::chercher("").len(),MODELES.len());
        let dir=std::env::temp_dir().join(format!("vex-modele-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("interface.vx"),"window \"Import\" size 400x200 light\n").unwrap();
        let import=MODELES.iter().find(|m|m.contexte==Contexte::Import).unwrap();
        std::fs::write(dir.join("projet.vx"),import.code).unwrap();
        let mut lignes=Vec::new();
        let result=read_lines(&dir.join("projet.vx"),&mut Vec::new(),&mut HashSet::new(),&mut lignes).and_then(|_|parse(&lignes).map(|_|()));
        std::fs::remove_dir_all(&dir).unwrap();
        result.unwrap();
    }
    #[test] fn echappement_c() { assert_eq!(cstr("é\""), "\"\\303\\251\\\"\""); }
}
