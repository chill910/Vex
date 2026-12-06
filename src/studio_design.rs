//! Opérations non destructives du constructeur visuel de Vex Studio.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Element {
    pub kind: String,
    pub label: String,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub color: Option<u32>,
    pub background: Option<u32>,
    x_range: (usize, usize),
    y_range: (usize, usize),
    label_range: Option<(usize, usize)>,
    size_range: Option<(usize, usize)>,
    style_range: Option<(usize, usize)>,
}

impl Element {
    pub fn taille_editable(&self) -> bool { self.size_range.is_some() }
    pub fn texte_editable(&self) -> bool { self.label_range.is_some() }
}

#[derive(Debug)]
pub struct Layout { pub width: u32, pub height: u32, pub dark: bool, pub title: String, pub elements: Vec<Element>, pub indent: usize, title_range: (usize,usize), window_size_range: (usize,usize) }

// Les plages sont des offsets UTF-8 dans la source originale et ne touchent jamais aux blocs d'actions.
fn tokens(line: &str, offset: usize) -> Vec<(String, usize, usize)> {
    let bytes = line.as_bytes(); let mut out = Vec::new(); let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() { i += 1; continue; }
        if bytes[i] == b'#' {
            let expected = out.last().map(|t: &(String,usize,usize)| ["color","bg","background","border"].contains(&t.0.as_str())).unwrap_or(false);
            if expected && i+7 <= bytes.len() && bytes[i+1..i+7].iter().all(|b|b.is_ascii_hexdigit()) {
                out.push((line[i..i+7].to_string(),offset+i,offset+i+7)); i+=7; continue;
            }
            break;
        }
        let start = i;
        if bytes[i] == b'"' {
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' { i = (i + 2).min(bytes.len()); }
                else if bytes[i] == b'"' { i += 1; break; }
                else { i += 1; }
            }
        } else if [b',', b'[', b']'].contains(&bytes[i]) { i += 1; }
        else { while i < bytes.len() && !bytes[i].is_ascii_whitespace() && ![b',', b'[', b']', b'#', b'"'].contains(&bytes[i]) { i += 1; } }
        if line.is_char_boundary(start) && line.is_char_boundary(i) { out.push((line[start..i].to_string(), offset + start, offset + i)); }
    }
    out
}

fn decoder_chaine(token: &str) -> String {
    let inner = token.strip_prefix('"').and_then(|s|s.strip_suffix('"')).unwrap_or(token);
    let mut chars=inner.chars(); let mut out=String::new();
    while let Some(ch)=chars.next() {
        if ch == '\\' {
            match chars.next() { Some('n') => out.push('\n'), Some('t') => out.push('\t'), Some('"') => out.push('"'), Some('\\') => out.push('\\'), Some(c) => {out.push('\\'); out.push(c)}, None => out.push('\\') }
        } else { out.push(ch); }
    }
    out
}

fn couleur(s: &str) -> Option<u32> {
    let hex=match s.to_ascii_lowercase().as_str() {
        "red"=>0xff0000, "green"=>0x008000, "blue"=>0x0000ff, "white"=>0xffffff, "black"=>0,
        "gold"=>0xffd700, "gray" | "grey"=>0x808080,
        _ if s.starts_with('#') && s.len()==7 => u32::from_str_radix(&s[1..],16).ok()?,
        _ => return None,
    };
    Some(((hex & 0xff)<<16) | (hex & 0xff00) | ((hex>>16)&0xff))
}

fn dim(s: &str) -> Option<(u32,u32)> {
    let (w,h) = s.split_once('x')?; let (w,h) = (w.parse::<u32>().ok()?, h.parse::<u32>().ok()?);
    if w == 0 || h == 0 || w > 32767 || h > 32767 { None } else { Some((w,h)) }
}

pub fn lire(source: &str) -> Result<Layout, String> {
    let mut layout: Option<Layout> = None; let mut indent = None; let mut offset = 0;
    for raw in source.split_inclusive('\n') {
        let line = raw.trim_end_matches(['\r', '\n']);
        let spaces = line.bytes().take_while(|c| *c == b' ').count();
        let rest = &line[spaces..];
        if rest.starts_with('\t') { return Err("Les tabulations d'indentation ne sont pas prises en charge.".into()); }
        let words = tokens(line, offset); offset += raw.len();
        if words.is_empty() { continue; }
        if words[0].0 == "import" { return Err("Le constructeur ne modifie pas les projets avec import : utilisez l'éditeur de code.".into()); }
        if spaces == 0 {
            if layout.is_some() || words.len() != 5 || words[0].0 != "window" || words[2].0 != "size" || !["light", "dark"].contains(&words[4].0.as_str()) || !words[1].0.starts_with('"') || !words[1].0.ends_with('"') { return Err("Une seule fenêtre Vex complète est requise.".into()); }
            let (width,height) = dim(&words[3].0).ok_or("Taille de fenêtre invalide.")?;
            layout = Some(Layout { width, height, dark: words[4].0 == "dark", title:decoder_chaine(&words[1].0), elements: Vec::new(), indent: 4, title_range:(words[1].1,words[1].2), window_size_range:(words[3].1,words[3].2) }); continue;
        }
        let Some(model) = layout.as_mut() else { return Err("Commencez par une déclaration window.".into()); };
        let base = *indent.get_or_insert(spaces); model.indent = base;
        if spaces != base { continue; }
        let kind = words[0].0.as_str();
        if kind == "status" && words.len()==4 && words[1].0.starts_with('"') && words[2].0 == "at" && words[3].0 == "bottom" {
            model.elements.push(Element {kind:kind.into(),label:decoder_chaine(&words[1].0),x:0,y:model.height.saturating_sub(24),width:model.width,height:24,color:None,background:None,x_range:(0,0),y_range:(0,0),label_range:Some((words[1].1,words[1].2)),size_range:None,style_range:None});
            continue;
        }
        if !["text","label","button","input","textarea","checkbox","dropdown","list","checklist","panel"].contains(&kind) { continue; }
        let at = match kind {
            "text" | "label" | "button" if words.get(1).map(|t|t.0.starts_with('"')).unwrap_or(false) => 2,
            "text" | "label" | "button" | "input" | "checkbox" => 3,
            "dropdown" => match words.iter().position(|t|t.0 == "]") { Some(i) => i+1, None => continue },
            _ => 2,
        };
        if words.get(at).map(|t|t.0.as_str()) != Some("at") { continue; }
        if at+3 >= words.len() || words[at+2].0 != "," { continue; }
        let (Ok(x),Ok(y))=(words[at+1].0.parse::<u32>(),words[at+3].0.parse::<u32>()) else { continue; };
        if x > 32767 || y > 32767 { continue; }
        let (width,height) = match kind {
            "input" if words.get(at+4).map(|t|t.0.as_str()) == Some("width") => (words.get(at+5).and_then(|t|t.0.parse().ok()).unwrap_or(200),25),
            "dropdown" if words.get(at+4).map(|t|t.0.as_str()) == Some("width") => (words.get(at+5).and_then(|t|t.0.parse().ok()).unwrap_or(140),25),
            "textarea" | "list" | "checklist" | "panel" if words.get(at+4).map(|t|t.0.as_str()) == Some("size") => words.get(at+5).and_then(|t|dim(&t.0)).unwrap_or((120,80)),
            "button" => (110,28), "checkbox" => (190,24), _ => (300,24),
        };
        let label = words.iter().skip(1).take(at.saturating_sub(1)).find(|t|t.0.starts_with('"')).map(|t|decoder_chaine(&t.0)).unwrap_or_else(||words.get(1).map(|t|t.0.clone()).unwrap_or_default());
        let label_range = if ["text","label","button","input","checkbox"].contains(&kind) {
            words.iter().skip(1).take(at.saturating_sub(1)).find(|t|t.0.starts_with('"')).map(|t|(t.1,t.2))
        } else { None };
        let size_range = if ["input","dropdown","textarea","list","checklist","panel"].contains(&kind) { words.get(at+5).map(|t|(t.1,t.2)) } else { None };
        let last_required = if size_range.is_some() { at+5 } else { at+3 };
        let style_range = if ["text","label","button","input","textarea","list","panel"].contains(&kind) && !(["text","label","button"].contains(&kind) && words[1].0.starts_with('"')) && words.get(last_required).is_some() {
            let end=words.last().map(|w|w.2).unwrap_or(words[last_required].2);
            Some((words[last_required].2,end))
        } else { None };
        let mut color=None; let mut background=None;
        for pair in words.iter().skip(last_required+1).collect::<Vec<_>>().windows(2) {
            match pair[0].0.as_str() { "color" => color=couleur(&pair[1].0), "bg" | "background" => background=couleur(&pair[1].0), _=>() }
        }
        model.elements.push(Element { kind: kind.into(), label, x, y, width, height, color, background, x_range:(words[at+1].1,words[at+1].2), y_range:(words[at+3].1,words[at+3].2), label_range, size_range, style_range });
    }
    layout.ok_or_else(||"Créez ou ouvrez d'abord une fenêtre Vex.".into())
}

pub fn deplacer(source: &str, index: usize, x: u32, y: u32) -> Result<String,String> {
    if x > 32767 || y > 32767 { return Err("Les coordonnées doivent être comprises entre 0 et 32767.".into()); }
    let layout = lire(source)?; let e = layout.elements.get(index).ok_or("Élément introuvable.")?;
    if e.kind == "status" { return Err("La barre d'état est placée automatiquement en bas de la fenêtre.".into()); }
    let mut out = source.to_string();
    out.replace_range(e.y_range.0..e.y_range.1, &y.to_string());
    out.replace_range(e.x_range.0..e.x_range.1, &x.to_string());
    Ok(out)
}

pub fn modifier_couleurs(source: &str, index: usize, premier_plan: Option<&str>, fond: Option<&str>) -> Result<String,String> {
    let layout=lire(source)?; let e=layout.elements.get(index).ok_or("Élément introuvable.")?;
    let range=e.style_range.ok_or("Ce contrôle n'accepte pas de style personnalisé.")?;
    for couleur in [premier_plan,fond].into_iter().flatten() {
        if self::couleur(couleur).is_none() { return Err("Couleur attendue : #RRGGBB ou nom reconnu.".into()); }
    }
    let mut style=source[range.0..range.1].to_string();
    let words=tokens(&style,0); let mut ranges=Vec::new();
    for (i,word) in words.iter().enumerate() {
        let match_key=(premier_plan.is_some() && word.0=="color") || (fond.is_some() && ["bg","background"].contains(&word.0.as_str()));
        if match_key {
            let next=words.get(i+1).ok_or("Propriété de couleur incomplète dans le code.")?;
            ranges.push((word.1,next.2));
        }
    }
    for (start,end) in ranges.into_iter().rev() { style.replace_range(start..end,""); }
    if let Some(value)=premier_plan { style.push_str(&format!(" color {value}")); }
    if let Some(value)=fond { style.push_str(&format!(" bg {value}")); }
    let mut out=source.to_string(); out.replace_range(range.0..range.1,&style); Ok(out)
}

pub fn modifier_fenetre(source: &str, titre: Option<&str>, taille: Option<&str>) -> Result<String,String> {
    let layout=lire(source)?; let mut edits=Vec::new();
    if let Some(titre)=titre {
        let escaped=titre.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "").replace('\t', "\\t");
        edits.push((layout.title_range,format!("\"{escaped}\"")));
    }
    if let Some(taille)=taille {
        if dim(taille).is_none() { return Err("Taille de fenêtre attendue : largeurxhauteur, valeurs positives jusqu'à 32767.".into()); }
        edits.push((layout.window_size_range,taille.to_string()));
    }
    edits.sort_by_key(|(range,_)|std::cmp::Reverse(range.0));
    let mut out=source.to_string(); for (range,value) in edits { out.replace_range(range.0..range.1,&value); }
    Ok(out)
}

pub fn modifier(source: &str, index: usize, label: Option<&str>, taille: Option<&str>, style: Option<usize>) -> Result<String,String> {
    let layout = lire(source)?; let e = layout.elements.get(index).ok_or("Élément introuvable.")?;
    let mut edits: Vec<((usize,usize),String)> = Vec::new();
    if let Some(label) = label {
        let range=e.label_range.ok_or("Ce contrôle n'a pas de texte modifiable ici.")?;
        let escaped=label.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "").replace('\t', "\\t");
        edits.push((range,format!("\"{escaped}\"")));
    }
    if let Some(taille) = taille {
        let range=e.size_range.ok_or("Ce contrôle n'a pas de taille déclarative modifiable ici.")?;
        if e.kind == "input" || e.kind == "dropdown" {
            let w=taille.parse::<u32>().map_err(|_|"La largeur doit être un entier.")?;
            if w == 0 || w > 32767 { return Err("Largeur hors limites.".into()); }
        } else if dim(taille).is_none() { return Err("Taille attendue : largeurxhauteur, valeurs positives jusqu'à 32767.".into()); }
        edits.push((range,taille.to_string()));
    }
    if let Some(style) = style {
        let range=e.style_range.ok_or("Ce contrôle n'accepte pas de style personnalisé.")?;
        let suffix=style_suffix(&e.kind,style)?;
        edits.push((range,if suffix.is_empty() { String::new() } else { format!(" {suffix}") }));
    }
    edits.sort_by_key(|(range,_)|std::cmp::Reverse(range.0));
    let mut out=source.to_string(); for (range,value) in edits { out.replace_range(range.0..range.1,&value); }
    Ok(out)
}

fn style_suffix(kind: &str, style: usize) -> Result<String,String> {
    let colors = ["", "color white bg #256A8B", "color white bg #202A40", "color black bg #F0F4F8", "color black bg #E5BD58", "color black bg #8ED9B6", "color white bg #67408D", "color white bg #9A3045", "color black bg #F2A65A", "color white bg #354DA1", "color white bg #215540", "color black bg #FFFFFF", "color white bg #14251A"];

    let mut suffix=colors.get(style).ok_or("Style inconnu.")?.to_string();
    if style != 0 && style != 12 && ["text","label","button"].contains(&kind) { suffix.push_str(" padding 3 font \"Segoe UI\" size 16 bold"); }
    if style == 11 && ["text","label","button","panel"].contains(&kind) { suffix.push_str(" border #43566C border_width 2"); }
    if style == 12 && ["text","label","button","input","textarea","list"].contains(&kind) { suffix.push_str(" font \"Consolas\""); }
    Ok(suffix)
}

pub const TYPES: &[&str] = &["Texte", "Bouton", "Champ", "Zone multiligne", "Case à cocher", "Liste déroulante", "Liste", "Checklist", "Panneau", "Barre d’état"];
pub const STYLES: &[&str] = &["Standard", "Océan", "Nuit", "Clair", "Or", "Menthe", "Violet", "Framboise", "Ambre", "Indigo", "Forêt", "Bordure", "Terminal"];

pub fn ajouter(source: &str, kind: usize, style: usize, x: u32, y: u32) -> Result<String,String> {
    if x > 32767 || y > 32767 { return Err("Coordonnées hors limites.".into()); }
    if source.trim().is_empty() { return ajouter("window \"Mon application\" size 720x480 light\r\n",kind,style,x,y); }
    let layout = lire(source)?;
    if kind >= TYPES.len() || style >= STYLES.len() { return Err("Outil inconnu.".into()); }
    let mut n = 1;
    // Réserver les identifiants présents même dans les chaînes évite les collisions sans interpréter les actions.
    let name = loop {
        let name = format!("vue_{n}");
        if !source.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|part|part==name) { break name; }
        n += 1;
    };
    if kind == 9 && layout.elements.iter().any(|e|e.kind=="status") { return Err("Une seule barre d'état est permise.".into()); }
    let line = match kind {
        0 => format!("text {name} \"Texte\" at {x}, {y}"),
        1 => format!("button {name} \"Bouton\" at {x}, {y}"),
        2 => format!("input {name} \"Saisir ici\" at {x}, {y} width 200"),
        3 => format!("textarea {name} at {x}, {y} size 260x100"),
        4 => format!("checkbox {name} \"Case a cocher\" at {x}, {y}"),
        5 => format!("dropdown {name} [\"Premier\", \"Second\"] at {x}, {y} width 160"),
        6 => format!("list {name} at {x}, {y} size 260x120"),
        7 => format!("checklist {name} at {x}, {y} size 260x120"),
        8 => format!("panel {name} at {x}, {y} size 260x140"),
        9 => "status \"Pret\" at bottom".to_string(),
        _ => unreachable!(),
    };
    let suffix = if [0,1,2,3,6,8].contains(&kind) { style_suffix(match kind {0=>"text",1=>"button",2=>"input",3=>"textarea",6=>"list",_=>"panel"},style)? } else { String::new() };
    let mut out = source.to_string();
    if !out.ends_with('\n') { out.push_str("\r\n"); }
    out.push_str(&" ".repeat(layout.indent)); out.push_str(&line);
    if !suffix.is_empty() { out.push(' '); out.push_str(&suffix); }
    out.push_str("\r\n");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn preserve_actions_et_unicode() {
        let source = "window \"Écran\" size 500x300 light\r\n    button action \"Été\" at 20, 40 color red # commentaire\r\n        popup \"X\" \"at 33, 44\"\r\n";
        let layout=lire(source).unwrap(); assert_eq!(layout.elements.len(),1); assert_eq!((layout.width,layout.height),(500,300)); assert!(!layout.dark); assert_eq!(layout.title,"Écran"); assert!(layout.elements[0].texte_editable()); assert!(!layout.elements[0].taille_editable());
        let out=deplacer(source,0,123,9).unwrap();
        assert!(out.contains("button action \"Été\" at 123, 9 color red # commentaire"));
        assert!(out.contains("popup \"X\" \"at 33, 44\""));
        let styled=modifier(source,0,Some("Test \"é\""),None,Some(1)).unwrap();
        assert!(styled.contains("button action \"Test \\\"é\\\"\" at 20, 40 color white bg #256A8B"));
        assert!(styled.contains("# commentaire"));
        let changed=modifier_couleurs(&styled,0,Some("#FF0000"),Some("black")).unwrap();
        assert!(changed.contains("font \"Segoe UI\"")); assert!(changed.contains("color #FF0000 bg black # commentaire"));
        assert!(modifier_couleurs(&styled,0,Some("#oops"),None).is_err());
    }
    #[test] fn ajout_et_validation() {
        let src="window \"X\" size 500x300 light\n    set vue_1 = 0\n";
        for kind in 0..TYPES.len() { for style in 0..STYLES.len() {
            let out=ajouter(src,kind,style,20,30).unwrap(); if kind != 9 { assert!(out.contains("vue_2")); }
            assert_eq!(lire(&out).unwrap().elements.len(),1);
        } }
        assert!(lire("import \"autre.vx\"\n").is_err());
        assert!(ajouter(src,0,0,32768,0).is_err());
        let s=ajouter(src,9,0,20,30).unwrap();
        assert!(ajouter(&s,9,0,20,30).is_err());
        assert!(deplacer(&s,0,10,10).is_err());
        let changed=modifier_fenetre(src,Some("Nouveau"),Some("640x480")).unwrap();
        assert!(changed.contains("window \"Nouveau\" size 640x480 light"));
    }
}
