#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
#[path = "../studio_library.rs"]
mod studio_library;

#[cfg(any(windows, test))]
#[path = "../studio_design.rs"]
mod studio_design;

#[cfg(any(windows, test))]
fn texte_editeur(source: &str) -> String {
    source.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\n', "\r\n")
}
#[cfg(any(windows, test))]
fn texte_fichier(source: &str) -> String { source.replace("\r\n", "\n") }
// Les positions de l'éditeur Win32 sont exprimées en unités UTF-16.
#[cfg(any(windows, test))]
fn indentation(text: &[u16], start: usize, end: usize, outdent: bool) -> (usize, usize, Vec<u16>, usize, usize) {
    let start=start.min(text.len()); let end=end.min(text.len()).max(start);
    if start == end && !outdent { return (start,end,vec![32;4],start+4,start+4); }
    let first=text[..start].iter().rposition(|&c| c == 10).map_or(0,|i|i+1);
    let last_pos=if end>start && text.get(end-1)==Some(&10) { end-1 } else { end };
    let last=text[last_pos..].iter().position(|&c|c==10).map_or(text.len(),|i|last_pos+i+1);
    let mut result=Vec::new(); let mut new_start=start; let mut new_end=end;
    let mut at=first;
    while at < last || (at == first && first == last) {
        let line_end=text[at..last].iter().position(|&c|c==10).map_or(last,|i|at+i+1);
        let remove=if outdent { if text.get(at)==Some(&9) { 1 } else { text[at..line_end].iter().take(4).take_while(|&&c|c==32).count() } } else { 0 };
        let add=if outdent { 0 } else { 4 };
        if at <= start { new_start=new_start + add - remove.min(start-at); }
        if at < end || start == end { new_end=new_end + add - remove.min(end-at); }
        result.extend(std::iter::repeat(32).take(add)); result.extend_from_slice(&text[at+remove..line_end]);
        if line_end == at { break; } at=line_end;
    }
    (first,last,result,new_start,new_end)
}
#[cfg(test)]
mod tests {
    #[test] fn normalise_retours_et_bom() {
        let text = super::texte_editeur("\u{feff}bonjour\nligne\r\nfin");
        assert_eq!(text, "bonjour\r\nligne\r\nfin");
        assert_eq!(super::texte_fichier(&text), "bonjour\nligne\nfin");
    }
    #[test] fn indentation_selection_et_unicode() {
        let t:Vec<u16>="é😀\r\n  b\r\nc".encode_utf16().collect();
        let (a,b,r,s,e)=super::indentation(&t,0,9,false);
        assert_eq!(String::from_utf16(&r).unwrap(),"    é😀\r\n      b\r\n");
        assert_eq!((a,b,s,e),(0,10,4,17));
        let t:Vec<u16>="    a\r\n  b".encode_utf16().collect();
        let (_,_,r,s,e)=super::indentation(&t,0,t.len(),true);
        assert_eq!(String::from_utf16(&r).unwrap(),"a\r\nb"); assert_eq!((s,e),(0,4));
    }
    #[test] fn unicode_preserve() {
        assert_eq!(super::texte_fichier(&super::texte_editeur("écrire ☀\n")), "écrire ☀\n");
    }
}

#[cfg(not(windows))]
fn main() { eprintln!("Vex Studio nécessite Windows."); }

#[cfg(windows)]
mod windows {
    use std::cell::RefCell;
    use std::env;
    use std::fs;
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::ptr;
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::thread;

    type Handle = isize;
    type Wparam = usize;
    type Lparam = isize;
    type Resultat = isize;
    const WS_CHILD: u32 = 0x40000000;
    const WS_VISIBLE: u32 = 0x10000000;
    const WS_BORDER: u32 = 0x00800000;
    const WS_VSCROLL: u32 = 0x00200000;
    const ES_MULTILINE: u32 = 0x0004;
    const ES_AUTOVSCROLL: u32 = 0x0040;
    const ES_WANTRETURN: u32 = 0x1000;
    const ES_READONLY: u32 = 0x0800;
    const WM_COMMAND: u32 = 0x0111;
    const WM_SIZE: u32 = 0x0005;
    const WM_TIMER: u32 = 0x0113;
    const WM_CLOSE: u32 = 0x0010;
    const WM_DESTROY: u32 = 0x0002;
    const WM_SETFONT: u32 = 0x0030;
    const WM_GETDLGCODE: u32 = 0x0087;
    const WM_CHAR: u32 = 0x0102;
    const WM_KEYUP: u32 = 0x0101;
    const WM_KEYDOWN: u32 = 0x0100;
    const EM_SETSEL: u32 = 0x00b1;
    const WM_DRAWITEM: u32 = 0x002b;
    const WM_CTLCOLORSTATIC: u32 = 0x0138;
    const WM_CTLCOLOREDIT: u32 = 0x0133;
    const WM_CTLCOLORLISTBOX: u32 = 0x0134;
    const WM_GETMINMAXINFO: u32 = 0x0024;
    const BS_OWNERDRAW: u32 = 0x000b;
    const EM_REPLACESEL: u32 = 0x00c2;
    const EM_SETMODIFY: u32 = 0x00b9;
    const EM_SETLIMITTEXT: u32 = 0x00c5;
    const EM_GETMODIFY: u32 = 0x00b8;
    const EM_GETSEL: u32 = 0x00b0;
    const EM_LINEFROMCHAR: u32 = 0x00c9;
    const EM_LINEINDEX: u32 = 0x00bb;
    const LB_ADDSTRING: u32 = 0x0180;
    const LB_GETCURSEL: u32 = 0x0188;
    const LB_ERR: isize = -1;
    const MB_YESNOCANCEL: u32 = 3;
    const MB_ICONQUESTION: u32 = 0x20;
    const IDYES: i32 = 6;
    const IDNO: i32 = 7;
    const ID_EDIT: usize = 100;
    const ID_GUTTER: usize = 314;
    const EM_GETFIRSTVISIBLELINE: u32 = 0x00ce;
    const EM_GETLINECOUNT: u32 = 0x00ba;
    const EM_POSFROMCHAR: u32 = 0x00d6;
    const ID_SNIPPETS: usize = 101;
    const ID_NEW: usize = 201;
    const ID_OPEN: usize = 202;
    const ID_SAVE: usize = 203;
    const ID_CHECK: usize = 204;
    const ID_BUILD: usize = 205;
    const ID_RUN: usize = 206;
    const ID_FOLDER: usize = 207;
    const ID_ENV: usize = 208;
    const ID_INSTALL: usize = 209;
    const ID_ASSOCIER: usize = 210;
    const ID_INSERT: usize = 211;
    const ID_SEARCH: usize = 110;
    const ID_VIEW_CODE: usize = 300;
    const ID_VIEW_DESIGN: usize = 301;
    const ID_CANVAS: usize = 302;
    const ID_DESIGN_TYPE: usize = 303;
    const ID_DESIGN_STYLE: usize = 304;
    const ID_DESIGN_ADD: usize = 305;
    const ID_DESIGN_TEXT: usize = 307;
    const ID_DESIGN_SIZE: usize = 308;
    const ID_DESIGN_APPLY: usize = 309;
    const ID_DESIGN_APPLY_STYLE: usize = 310;
    const ID_DESIGN_FORE: usize = 311;
    const ID_DESIGN_BG: usize = 312;
    const ID_DESIGN_COLORS: usize = 313;
    const CB_ADDSTRING: u32 = 0x0143;
    const CB_GETCURSEL: u32 = 0x0147;
    const CB_SETCURSEL: u32 = 0x014e;
    const WM_LBUTTONDOWN: u32 = 0x0201;
    const WM_LBUTTONUP: u32 = 0x0202;
    const WM_MOUSEMOVE: u32 = 0x0200;
    const LB_RESETCONTENT: u32 = 0x0184;
    const LB_SETCURSEL: u32 = 0x0186;
    const EM_SETCUEBANNER: u32 = 0x1501;
    #[repr(C)]
    struct Point { x: i32, y: i32 }
    #[repr(C)]
    struct Message { hwnd: Handle, message: u32, wparam: usize, lparam: isize, time: u32, point: Point, private: u32 }
    #[repr(C)]
    struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
    #[repr(C)]
    struct MinMaxInfo { reserved: Point, max_size: Point, max_position: Point, min_track: Point, max_track: Point }
    #[repr(C)]
    struct DrawItem { control_type: u32, control_id: u32, item_id: u32, action: u32, state: u32, hwnd: Handle, dc: Handle, rect: Rect, data: usize }
    #[repr(C)]
    struct WindowClass { style: u32, proc: Option<unsafe extern "system" fn(Handle,u32,Wparam,Lparam)->Resultat>, extra_class: i32, extra_window: i32, instance: Handle, icon: Handle, cursor: Handle, brush: Handle, menu: *const u16, name: *const u16 }
    #[repr(C)]
    struct OpenFile { size: u32, owner: Handle, instance: Handle, filter: *const u16, custom_filter: *mut u16, max_custom_filter: u32, filter_index: u32, file: *mut u16, max_file: u32, file_title: *mut u16, max_file_title: u32, initial_dir: *const u16, title: *const u16, flags: u32, file_offset: u16, file_extension: u16, default_ext: *const u16, custom_data: isize, hook: usize, template: *const u16, reserved: *mut std::ffi::c_void, reserved2: u32, flags_ex: u32 }
    #[link(name="user32")]
    extern "system" {
        fn RegisterClassW(class: *const WindowClass) -> u16;
        fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, width: i32, height: i32, parent: Handle, menu: Handle, instance: Handle, param: *mut std::ffi::c_void) -> Handle;
        fn DefWindowProcW(hwnd: Handle, msg: u32, w: Wparam, l: Lparam) -> Resultat;
        fn CallWindowProcW(proc: isize, hwnd: Handle, msg: u32, w: Wparam, l: Lparam) -> Resultat;
        fn SetWindowLongPtrW(hwnd: Handle, index: i32, value: isize) -> isize;
        fn SendMessageW(hwnd: Handle, msg: u32, w: Wparam, l: Lparam) -> Resultat;
        fn SetWindowTextW(hwnd: Handle, text: *const u16) -> i32;
        fn GetWindowTextW(hwnd: Handle, text: *mut u16, count: i32) -> i32;
        fn GetWindowTextLengthW(hwnd: Handle) -> i32;
        fn GetClientRect(hwnd: Handle, rect: *mut Rect) -> i32;
        fn MoveWindow(hwnd: Handle, x: i32, y: i32, width: i32, height: i32, repaint: i32) -> i32;
        fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
        fn LoadIconW(instance: Handle, name: *const u16) -> Handle;
        fn ShowWindow(hwnd: Handle, show: i32) -> i32;
        fn UpdateWindow(hwnd: Handle) -> i32;
        fn GetMessageW(msg: *mut Message, hwnd: Handle, min: u32, max: u32) -> i32;
        fn TranslateMessage(msg: *const Message) -> i32;
        fn DispatchMessageW(msg: *const Message) -> Resultat;
        fn PostQuitMessage(code: i32);
        fn DestroyWindow(hwnd: Handle) -> i32;
        fn MessageBoxW(hwnd: Handle, text: *const u16, title: *const u16, kind: u32) -> i32;
        fn SetTimer(hwnd: Handle, id: usize, ms: u32, callback: usize) -> usize;
        fn SetFocus(hwnd: Handle) -> Handle;
        fn IsChild(parent: Handle, child: Handle) -> i32;
        fn GetKeyState(key: i32) -> i16;
        fn DrawTextW(dc: Handle, text: *const u16, length: i32, rect: *mut Rect, format: u32) -> i32;
        fn DrawFocusRect(dc: Handle, rect: *const Rect) -> i32;
        fn InvalidateRect(hwnd: Handle, rect: *const Rect, erase: i32) -> i32;
        fn SetCapture(hwnd: Handle) -> Handle;
        fn ReleaseCapture() -> i32;
    }
    #[link(name="kernel32")]
    extern "system" { fn GetModuleHandleW(name: *const u16) -> Handle; }
    #[link(name="gdi32")]
    extern "system" {
        fn GetStockObject(id: i32) -> Handle;
        fn CreateSolidBrush(color: u32) -> Handle;
        fn CreatePen(style: i32, width: i32, color: u32) -> Handle;
        fn CreateFontW(height: i32, width: i32, escapement: i32, orientation: i32, weight: i32, italic: u32, underline: u32, strikeout: u32, charset: u32, out_precision: u32, clip_precision: u32, quality: u32, pitch: u32, family: *const u16) -> Handle;
        fn DeleteObject(object: Handle) -> i32;
        fn SelectObject(dc: Handle, object: Handle) -> Handle;
        fn SetTextColor(dc: Handle, color: u32) -> u32;
        fn SetBkColor(dc: Handle, color: u32) -> u32;
        fn SetBkMode(dc: Handle, mode: i32) -> i32;
        fn RoundRect(dc: Handle, left: i32, top: i32, right: i32, bottom: i32, width: i32, height: i32) -> i32;
    }
    #[link(name="comdlg32")]
    extern "system" { fn GetOpenFileNameW(data: *mut OpenFile) -> i32; fn GetSaveFileNameW(data: *mut OpenFile) -> i32; fn CommDlgExtendedError() -> u32; }

    #[link(name="advapi32")]
    extern "system" {
        fn RegCreateKeyExW(key: Handle, subkey: *const u16, reserved: u32, class: *const u16, options: u32, access: u32, security: *const std::ffi::c_void, result: *mut Handle, disposition: *mut u32) -> i32;
        fn RegSetValueExW(key: Handle, name: *const u16, reserved: u32, kind: u32, data: *const u8, length: u32) -> i32;
        fn RegCloseKey(key: Handle) -> i32;
    }
    #[link(name="shell32")]
    extern "system" { fn SHChangeNotify(event: i32, flags: u32, item1: *const std::ffi::c_void, item2: *const std::ffi::c_void); }

    fn inscrire_association() -> Result<(), String> {
        let local = env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA est indisponible.")?;
        let studio = PathBuf::from(local).join("Vex").join("bin").join("vex_studio.exe");
        if !studio.is_file() { return Err("Installez d'abord Vex Studio dans votre profil avec install.ps1.".into()); }
        let studio = studio.to_str().ok_or("Le chemin d'installation est invalide.")?;
        let command = format!("\"{studio}\" \"%1\"");
        let icon = format!("\"{studio}\",0");
        for (key, value) in [(r"Software\Classes\.vx", "Vex.SourceFile"), (r"Software\Classes\Vex.SourceFile", "Source Vex"), (r"Software\Classes\Vex.SourceFile\DefaultIcon", icon.as_str()), (r"Software\Classes\Vex.SourceFile\shell\open\command", command.as_str())] {
            let mut handle = 0;
            let status = unsafe { RegCreateKeyExW(0x80000001u32 as i32 as isize, wide(key).as_ptr(), 0, ptr::null(), 0, 0x0002, ptr::null(), &mut handle, ptr::null_mut()) };
            if status != 0 { return Err(format!("Création de la clé {key} impossible : {}", std::io::Error::from_raw_os_error(status))); }
            let data = wide(value);
            let status = unsafe { RegSetValueExW(handle, ptr::null(), 0, 1, data.as_ptr() as *const u8, (data.len()*2) as u32) };
            unsafe { RegCloseKey(handle); }
            if status != 0 { return Err(format!("Écriture de la clé {key} impossible : {}", std::io::Error::from_raw_os_error(status))); }
        }
        unsafe { SHChangeNotify(0x08000000, 0, ptr::null(), ptr::null()); }
        Ok(())
    }

    const fn rgb(r: u8, g: u8, b: u8) -> u32 { r as u32 | ((g as u32) << 8) | ((b as u32) << 16) }
    const BACKGROUND: u32 = rgb(12, 18, 32);
    const PANEL: u32 = rgb(22, 31, 48);
    const EDIT_BACKGROUND: u32 = rgb(16, 24, 39);
    const TEXT: u32 = rgb(225, 234, 247);
    const MUTED: u32 = rgb(153, 171, 194);
    const ACCENT: u32 = rgb(72, 195, 215);
    struct Theme { background: Handle, panel: Handle, editor: Handle, font_ui: Handle }
    struct Design { code_tab: Handle, visual_tab: Handle, canvas: Handle, kinds: Handle, styles: Handle, add: Handle, help: Handle, text: Handle, size: Handle, apply: Handle, apply_style: Handle, fore: Handle, bg: Handle, colors: Handle, active: bool, selected: Option<usize>, drag: Option<(usize,i32,i32)>, old_proc: isize }
    struct State { design: Design, hwnd: Handle, edit: Handle, gutter: Handle, font_code: Handle, list: Handle, search: Handle, detail: Handle, insert: Handle, visible: Vec<usize>, log: Handle, status: Handle, guide: Handle, title: Handle, subtitle: Handle, library_label: Handle, editor_label: Handle, log_label: Handle, buttons: Vec<Handle>, theme: Theme, old_edit_proc: isize, path: Option<PathBuf>, busy: bool, sender: Sender<String>, receiver: Receiver<String> }
    thread_local! { static STATE: RefCell<Option<State>> = const { RefCell::new(None) }; }
    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
    unsafe fn set_text(hwnd: Handle, text: &str) { SetWindowTextW(hwnd, wide(text).as_ptr()); }
    unsafe fn get_text(hwnd: Handle) -> String {
        let length = GetWindowTextLengthW(hwnd).max(0) as usize;
        let mut buffer = vec![0u16; length + 1];
        let read = GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32).max(0) as usize;
        String::from_utf16_lossy(&buffer[..read])
    }
    unsafe fn alert(hwnd: Handle, text: &str) { MessageBoxW(hwnd, wide(text).as_ptr(), wide("Vex Studio").as_ptr(), 0x30); }
    fn state<R>(f: impl FnOnce(&State) -> R) -> Option<R> { STATE.with(|s| s.borrow().as_ref().map(f)) }
    fn change(f: impl FnOnce(&mut State)) { STATE.with(|s| { if let Some(st) = s.borrow_mut().as_mut() { f(st); } }); }
    fn compiler_path() -> Option<PathBuf> {
        let exe = env::current_exe().ok()?;
        let near = exe.parent()?.join("vex.exe");
        if near.is_file() { return Some(near); }
        env::var_os("PATH").and_then(|p| env::split_paths(&p).map(|dir| dir.join("vex.exe")).find(|p| p.is_file()))
    }
    fn c_compiler() -> bool {
        if let Some(local) = env::var_os("LOCALAPPDATA") { if PathBuf::from(local).join("Vex/tcc/tcc.exe").is_file() { return true; } }
        env::var_os("PATH").map(|p| env::split_paths(&p).any(|dir| ["tcc.exe","zig.exe","gcc.exe","cl.exe"].iter().any(|name| dir.join(name).is_file()))).unwrap_or(false)
    }
    unsafe fn refresh() {
        if let Some(canvas)=state(|s|s.design.canvas) { InvalidateRect(canvas,ptr::null(),1); }
        if let Some((status,edit,busy,editor_label,path)) = state(|s| (s.status,s.edit,s.busy,s.editor_label,s.path.clone())) {
            let mut start = 0u32; let mut end = 0u32;
            SendMessageW(edit, EM_GETSEL, &mut start as *mut u32 as usize, &mut end as *mut u32 as isize);
            let line = SendMessageW(edit, EM_LINEFROMCHAR, start as usize, 0).max(0);
            let offset = SendMessageW(edit, EM_LINEINDEX, line as usize, 0).max(0);
            let vex = compiler_path().is_some(); let cc = c_compiler();
            let filename = path.as_ref().and_then(|p| p.file_name()).map(|n|n.to_string_lossy().into_owned()).unwrap_or_else(|| "Sans titre".into());
            let modified = SendMessageW(edit, EM_GETMODIFY, 0, 0) != 0;
            set_text(editor_label, &format!("ÉDITEUR   ·   {filename}{}", if modified { "  •  Modifié" } else { "" }));
            if let Some(hwnd)=state(|s|s.hwnd) { set_text(hwnd,&format!("{}{} — Vex Studio",filename,if modified { " *" } else { "" })); }
            set_text(status, &format!("{}  |  {}  |  Ligne {}, colonne {}{}", if vex {"Vex : présent"} else {"Vex : absent"}, if cc {"C : présent"} else {"C : absent"}, line + 1, start as isize - offset + 1, if busy {"  |  Opération en cours"} else {""}));
        }
    }
    unsafe fn file_dialog(hwnd: Handle, save: bool) -> Option<PathBuf> {
        let mut buffer = vec![0u16; 32768];
        let filter: Vec<u16> = "Sources Vex\0*.vx\0Tous les fichiers\0*.*\0\0".encode_utf16().collect();
        let ext = wide("vx");
        let mut ofn: OpenFile = std::mem::zeroed();
        ofn.size = std::mem::size_of::<OpenFile>() as u32; ofn.owner = hwnd; ofn.filter = filter.as_ptr(); ofn.file = buffer.as_mut_ptr(); ofn.max_file = buffer.len() as u32; ofn.default_ext = ext.as_ptr();
        ofn.flags = 0x00080000 | 0x00000008 | if save { 0x00000002 | 0x00000800 } else { 0x00001000 };
        let ok = if save { GetSaveFileNameW(&mut ofn) } else { GetOpenFileNameW(&mut ofn) };
        if ok == 0 { if CommDlgExtendedError() != 0 { alert(hwnd,"Le dialogue de fichier a échoué."); } return None; }
        let end = buffer.iter().position(|x| *x == 0).unwrap_or(buffer.len());
        Some(PathBuf::from(String::from_utf16_lossy(&buffer[..end])))
    }
    unsafe fn save() -> bool {
        let Some((hwnd,edit,path)) = state(|s| (s.hwnd,s.edit,s.path.clone())) else { return false; };
        let path = match path { Some(p) => p, None => match file_dialog(hwnd,true) { Some(p) => p, None => return false } };
        let content = super::texte_fichier(&get_text(edit));
        match fs::write(&path,content.as_bytes()) {
            Ok(()) => { change(|s| s.path = Some(path)); SendMessageW(edit, EM_SETMODIFY, 0, 0); refresh(); true }
            Err(e) => { alert(hwnd,&format!("Enregistrement impossible : {e}")); false }
        }
    }
    unsafe fn confirm_discard() -> bool {
        let Some((hwnd,edit)) = state(|s| (s.hwnd,s.edit)) else { return false; };
        if SendMessageW(edit, EM_GETMODIFY, 0, 0) == 0 { return true; }
        match MessageBoxW(hwnd,wide("Enregistrer les modifications ?").as_ptr(),wide("Vex Studio").as_ptr(),MB_YESNOCANCEL|MB_ICONQUESTION) {
            IDYES => save(), IDNO => true, _ => false
        }
    }
    unsafe fn charger_fichier(path: PathBuf) -> Result<(), String> {
        let source = fs::read_to_string(&path).map_err(|e| format!("Ouverture impossible (UTF-8 requis) : {e}"))?;
        if source.contains('\0') || source.len() > 2_000_000 { return Err("Le fichier est trop volumineux ou contient un octet nul.".into()); }
        if let Some(edit) = state(|s| s.edit) {
            set_text(edit, &super::texte_editeur(&source)); SendMessageW(edit, EM_SETMODIFY, 0, 0);
            change(|s| s.path=Some(path)); refresh();
        }
        Ok(())
    }
    unsafe fn open() {
        if !confirm_discard() { return; }
        let Some(hwnd) = state(|s| s.hwnd) else { return; };
        let Some(path) = file_dialog(hwnd,false) else { return; };
        if let Err(e) = charger_fichier(path) { alert(hwnd,&e); }
    }
    unsafe fn new_file() {
        if !confirm_discard() { return; }
        if let Some(edit) = state(|s| s.edit) { set_text(edit,""); SendMessageW(edit,EM_SETMODIFY,0,0); change(|s| s.path=None); refresh(); }
    }
    unsafe fn start_task(mode: &str) {
        let Some((hwnd,log,busy)) = state(|s| (s.hwnd,s.log,s.busy)) else { return; };
        if busy { alert(hwnd,"Une opération est déjà en cours."); return; }
        let Some(vex) = compiler_path() else { alert(hwnd,"vex.exe est introuvable. Installez Vex avec install.ps1 ou placez vex.exe à côté de Vex Studio."); return; };
        if !save() { return; }
        let Some(path) = state(|s| s.path.clone()).flatten() else { return; };
        let path = if path.is_absolute() { path } else { match env::current_dir() { Ok(dir) => dir.join(path), Err(e) => { alert(hwnd,&e.to_string()); return; } } };
        let Some(tx) = state(|s| s.sender.clone()) else { return; };
        let mode = mode.to_string();
        change(|s| s.busy = true); refresh(); set_text(log,&format!("Commande Vex : {mode}\r\n"));
        thread::spawn(move || {
            let result = Command::new(vex).arg(&mode).arg(&path).current_dir(path.parent().unwrap_or(Path::new("."))).creation_flags(0x08000000).output();
            let text = match result {
                Ok(output) => format!("{}{}\r\nCode de sortie : {}",String::from_utf8_lossy(&output.stdout),String::from_utf8_lossy(&output.stderr),output.status),
                Err(e) => format!("Impossible de démarrer Vex : {e}"),
            };
            let _ = tx.send(text.replace("\r\n","\n").replace('\n',"\r\n"));
        });
    }
    unsafe fn install_compiler() {
        let Some((hwnd,log,busy)) = state(|s| (s.hwnd,s.log,s.busy)) else { return; };
        if busy { alert(hwnd,"Une opération est déjà en cours."); return; }
        if c_compiler() { refresh(); alert(hwnd,"Un compilateur C a déjà été trouvé."); return; }
        if MessageBoxW(hwnd,wide("Télécharger et installer TCC dans votre profil utilisateur ? Une connexion Internet est nécessaire.").as_ptr(),wide("Vex Studio").as_ptr(),4|MB_ICONQUESTION) != IDYES { return; }
        let Some(tx) = state(|s| s.sender.clone()) else { return; };
        change(|s| s.busy=true); refresh(); set_text(log,"Installation de TCC en cours...");
        thread::spawn(move || {
            let script = env::temp_dir().join(format!("vex-studio-install-{}-{}.ps1",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
            let result = fs::write(&script,include_str!("../../install.ps1")).and_then(|_| Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-ExecutionPolicy","Bypass","-File"]).arg(&script).arg("-CompilerOnly").creation_flags(0x08000000).output());
            let _ = fs::remove_file(&script);
            let message = match result { Ok(o) => format!("{}{}\r\nCode de sortie : {}",String::from_utf8_lossy(&o.stdout),String::from_utf8_lossy(&o.stderr),o.status), Err(e) => format!("Installation impossible : {e}") };
            let _ = tx.send(message.replace("\r\n","\n").replace('\n',"\r\n"));
        });
    }
    unsafe fn selection_modele() -> Option<&'static super::studio_library::Modele> {
        let (list,visible)=state(|s|(s.list,s.visible.clone()))?;
        let selected=SendMessageW(list,LB_GETCURSEL,0,0);
        if selected == LB_ERR { return None; }
        visible.get(selected as usize).and_then(|i|super::studio_library::MODELES.get(*i))
    }
    unsafe fn afficher_modele() {
        let Some(detail)=state(|s|s.detail) else { return; };
        let message=match selection_modele() {
            Some(m) => {
                let lieu=match m.contexte {
                    super::studio_library::Contexte::Projet => "Document vide",
                    super::studio_library::Contexte::Import => "Racine du fichier",
                    super::studio_library::Contexte::Declaration | super::studio_library::Contexte::Evenement => "Dans la fenêtre",
                    super::studio_library::Contexte::Action => "Dans un bouton ou événement",
                };
                format!("{}  ·  {}\r\n{}\r\n\r\n{}",m.categorie,lieu,m.aide,super::texte_editeur(m.code))
            }
            None => "Aucun modèle sélectionné. Modifiez votre recherche.".into(),
        };
        set_text(detail,&message);
    }
    unsafe fn filtrer_modeles() {
        let Some((search,list))=state(|s|(s.search,s.list)) else { return; };
        let visible=super::studio_library::chercher(&get_text(search));
        SendMessageW(list,LB_RESETCONTENT,0,0);
        for index in &visible {
            let m=&super::studio_library::MODELES[*index];
            SendMessageW(list,LB_ADDSTRING,0,wide(&format!("{}  ·  {}",m.categorie,m.nom)).as_ptr() as isize);
        }
        let has_results=!visible.is_empty();
        change(|s|s.visible=visible);
        if has_results { SendMessageW(list,LB_SETCURSEL,0,0); }
        afficher_modele();
    }
    unsafe fn inserer_modele() {
        let Some(modele)=selection_modele() else { return; };
        let Some((hwnd,edit))=state(|s|(s.hwnd,s.edit)) else { return; };
        let contenu=get_text(edit);
        if modele.contexte == super::studio_library::Contexte::Projet && !contenu.trim().is_empty() {
            alert(hwnd,"Le modèle de fenêtre est un projet complet. Créez d'abord un document vide."); return;
        }
        let mut debut=0u32; let mut fin=0u32;
        SendMessageW(edit,EM_GETSEL,&mut debut as *mut u32 as usize,&mut fin as *mut u32 as isize);
        if debut == fin {
            let unites: Vec<u16> = contenu.encode_utf16().collect();
            let pos=(debut as usize).min(unites.len());
            let ligne_debut=unites[..pos].iter().rposition(|c|*c == 10).map(|i|i+1).unwrap_or(0);
            let mut ligne_fin=unites[pos..].iter().position(|c|*c == 10).map(|i|i+pos).unwrap_or(unites.len());
            if ligne_fin > ligne_debut && unites[ligne_fin-1] == 13 { ligne_fin-=1; }
            if !unites[ligne_debut..ligne_fin].iter().all(|c| [9,13,32].contains(c)) {
                alert(hwnd,"Placez le curseur sur une ligne vide ou sélectionnez le texte à remplacer."); return;
            }
            SendMessageW(edit,EM_SETSEL,ligne_debut,ligne_fin as isize);
        }
        SendMessageW(edit,EM_REPLACESEL,1,wide(&super::texte_editeur(modele.code)).as_ptr() as isize);
        SetFocus(edit); refresh();
    }
    unsafe fn layout(hwnd: Handle) {
        let Some((edit,gutter,list,search,detail,insert,log,status,guide,title,subtitle,library_label,editor_label,log_label,buttons,code_tab,visual_tab,canvas,kinds,styles,add,help,text,size,apply,apply_style,fore,bg_color,colors,active)) = state(|s| (s.edit,s.gutter,s.list,s.search,s.detail,s.insert,s.log,s.status,s.guide,s.title,s.subtitle,s.library_label,s.editor_label,s.log_label,s.buttons.clone(),s.design.code_tab,s.design.visual_tab,s.design.canvas,s.design.kinds,s.design.styles,s.design.add,s.design.help,s.design.text,s.design.size,s.design.apply,s.design.apply_style,s.design.fore,s.design.bg,s.design.colors,s.design.active)) else { return; };
        let mut rect = Rect {left:0,top:0,right:0,bottom:0}; GetClientRect(hwnd,&mut rect);
        let w=rect.right.max(760); let h=rect.bottom.max(600); let side=250;
        MoveWindow(title,20,13,400,35,1);
        MoveWindow(subtitle,22,49,w-44,22,1);
        let width=((w-40-4*8)/5).min(172).max(100);
        for (i,button) in buttons.iter().enumerate() { let row=i/5; let col=i%5; MoveWindow(*button,20+(col as i32)*(width+8),82+(row as i32)*36,width,30,1); }
        let main_y=169; let main_x=20+side+16; let main_width=(w-main_x-20).max(100);
        MoveWindow(library_label,20,main_y,side,20,1);
        MoveWindow(guide,20,main_y+22,side,20,1);
        MoveWindow(search,20,main_y+45,side,27,1);
        let list_y=main_y+78; let list_height=(h-main_y-265).max(80);
        MoveWindow(list,20,list_y,side,list_height,1);
        MoveWindow(detail,20,list_y+list_height+8,side,95,1);
        MoveWindow(insert,20,list_y+list_height+110,side,30,1);
        MoveWindow(editor_label,main_x,main_y,(main_width-210).max(100),20,1);
        MoveWindow(code_tab,main_x+main_width-205,main_y-4,80,26,1);
        MoveWindow(visual_tab,main_x+main_width-120,main_y-4,120,26,1);
        let log_height=142; let status_y=h-30; let log_y=status_y-log_height-10;
        MoveWindow(gutter,main_x,main_y+26,55,(log_y-main_y-53).max(80),1);
        MoveWindow(edit,main_x+55,main_y+26,(main_width-55).max(45),(log_y-main_y-53).max(80),1);
        MoveWindow(kinds,main_x,main_y+28,160,220,1);
        MoveWindow(styles,main_x+168,main_y+28,140,220,1);
        MoveWindow(add,main_x+316,main_y+28,140,28,1);
        MoveWindow(text,main_x,main_y+62,150,27,1);
        MoveWindow(size,main_x+158,main_y+62,92,27,1);
        MoveWindow(apply,main_x+258,main_y+62,96,27,1);
        MoveWindow(apply_style,main_x+362,main_y+62,94,27,1);
        MoveWindow(fore,main_x,main_y+96,130,27,1);
        MoveWindow(bg_color,main_x+138,main_y+96,130,27,1);
        MoveWindow(colors,main_x+276,main_y+96,180,27,1);
        MoveWindow(help,main_x,main_y+129,main_width,36,1);
        MoveWindow(canvas,main_x,main_y+169,main_width,(log_y-main_y-196).max(80),1);
        ShowWindow(edit,if active {0} else {5}); ShowWindow(gutter,if active {0} else {5});
        for control in [kinds,styles,add,help,text,size,apply,apply_style,fore,bg_color,colors,canvas] { ShowWindow(control,if active {5} else {0}); }
        MoveWindow(log_label,main_x,log_y-22,main_width,18,1);
        MoveWindow(log,main_x,log_y,main_width,log_height,1);
        MoveWindow(status,20,status_y,w-40,22,1);
    }
    unsafe fn draw_button(item: &mut DrawItem) {
        let accent = item.control_id as usize == ID_BUILD || item.control_id as usize == ID_RUN;
        let pressed = item.state & 1 != 0;
        let fill = if accent { if pressed { rgb(36,115,146) } else { rgb(43,146,177) } } else if pressed { rgb(44,58,78) } else { rgb(33,45,65) };
        let border = if accent { rgb(80,194,211) } else { rgb(58,74,97) };
        let brush=CreateSolidBrush(fill); let pen=CreatePen(0,1,border);
        let old_brush=SelectObject(item.dc,brush); let old_pen=SelectObject(item.dc,pen);
        RoundRect(item.dc,item.rect.left,item.rect.top,item.rect.right,item.rect.bottom,8,8);
        SelectObject(item.dc,old_brush); SelectObject(item.dc,old_pen);
        DeleteObject(brush); DeleteObject(pen);
        let font=state(|s|s.theme.font_ui).unwrap_or(0);
        let small=if item.control_id as usize == ID_ASSOCIER { CreateFontW(-12,0,0,0,500,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr()) } else { 0 };
        let selected=if small != 0 { small } else { font };
        let old_font=if selected != 0 { SelectObject(item.dc,selected) } else { 0 };
        SetTextColor(item.dc,if accent { rgb(255,255,255) } else { TEXT }); SetBkMode(item.dc,1);
        let text=wide(&get_text(item.hwnd));
        DrawTextW(item.dc,text.as_ptr(),-1,&mut item.rect,0x0001|0x0004|0x0020);
        if item.state & 0x0010 != 0 {
            let focus=Rect { left:item.rect.left+4, top:item.rect.top+4, right:item.rect.right-4, bottom:item.rect.bottom-4 };
            DrawFocusRect(item.dc,&focus);
        }
        if old_font != 0 { SelectObject(item.dc,old_font); }
        if small != 0 { DeleteObject(small); }
    }
    // Les coordonnées de l'aperçu sont mises à l'échelle : le code reste la source de vérité.
    unsafe fn geometry(canvas: Handle, layout: &super::studio_design::Layout) -> (f64,i32,i32) {
        let mut rect=Rect {left:0,top:0,right:0,bottom:0}; GetClientRect(canvas,&mut rect);
        let scale=(((rect.right-24).max(1) as f64 / layout.width as f64).min((rect.bottom-24).max(1) as f64 / layout.height as f64)).min(1.0);
        (scale,12,12)
    }
    unsafe fn draw_canvas(item: &mut DrawItem) {
        let source=state(|s|get_text(s.edit)).unwrap_or_default();
        let rect=&item.rect; let dc=item.dc;
        let bg=CreateSolidBrush(rgb(225,232,239)); let old=SelectObject(dc,bg);
        RoundRect(dc,rect.left,rect.top,rect.right,rect.bottom,4,4); SelectObject(dc,old); DeleteObject(bg);
        let Ok(layout)=super::studio_design::lire(&source) else {
            let msg=wide("Créez ou ouvrez une fenêtre Vex sans import pour utiliser le constructeur.");
            let mut r=Rect {left:12,top:12,right:rect.right-12,bottom:rect.bottom-12};
            SetTextColor(dc,rgb(30,40,50)); SetBkMode(dc,1); DrawTextW(dc,msg.as_ptr(),-1,&mut r,0x10); return;
        };
        let (scale,ox,oy)=geometry(item.hwnd,&layout);
        let paper=CreateSolidBrush(if layout.dark { rgb(40,40,40) } else { rgb(255,255,255) }); let old=SelectObject(dc,paper);
        RoundRect(dc,ox,oy,ox+(layout.width as f64*scale) as i32,oy+(layout.height as f64*scale) as i32,2,2);
        SelectObject(dc,old); DeleteObject(paper);
        let selected=state(|s|s.design.selected).flatten();
        let mut ordered: Vec<_> = layout.elements.iter().enumerate().collect();
        ordered.sort_by_key(|(_,e)| e.kind != "panel");
        for (index,e) in ordered {
            let x=ox+(e.x as f64*scale) as i32; let y=oy+(e.y as f64*scale) as i32;
            let width=(e.width as f64*scale).max(2.0) as i32; let height=(e.height as f64*scale).max(2.0) as i32;
            let fill=e.background.unwrap_or_else(|| if e.kind == "panel" {rgb(220,230,240)} else if e.kind == "button" {rgb(225,230,235)} else if layout.dark && (e.kind == "text" || e.kind == "label") {rgb(40,40,40)} else {rgb(247,249,251)});
            let brush=CreateSolidBrush(fill); let pen=CreatePen(0,if selected==Some(index) {2} else {1},if selected==Some(index) {rgb(0,120,170)} else {rgb(110,125,140)});
            let old_brush=SelectObject(dc,brush); let old_pen=SelectObject(dc,pen);
            RoundRect(dc,x,y,x+width,y+height,3,3); SelectObject(dc,old_pen); SelectObject(dc,old_brush); DeleteObject(pen); DeleteObject(brush);
            let text=wide(&format!("{}  {}",if e.kind=="checkbox" || e.kind=="checklist" {"☐"} else {""},e.label));
            let mut r=Rect {left:x+3,top:y+1,right:x+width-2,bottom:y+height-1};
            SetTextColor(dc,e.color.unwrap_or_else(|| if layout.dark && (e.kind=="text" || e.kind=="label") {rgb(240,240,240)} else {rgb(27,42,56)})); SetBkMode(dc,1); DrawTextW(dc,text.as_ptr(),-1,&mut r,0x20|0x8000|0x800);
        }
    }
    unsafe fn design_view(active: bool) {
        change(|s| { s.design.active=active; s.design.selected=None; s.design.drag=None; });
        if let Some(hwnd)=state(|s|s.hwnd) { layout(hwnd); }
        refresh();
    }
    unsafe fn replace_source(edit: Handle, source: &str) {
        if source.len() > 2_000_000 || source.encode_utf16().count() > 2_000_000 {
            if let Some(hwnd)=state(|s|s.hwnd) { alert(hwnd,"Document trop volumineux : aucune modification n'a été appliquée."); }
            return;
        }
        SendMessageW(edit,EM_SETSEL,0,-1); SendMessageW(edit,EM_REPLACESEL,1,wide(source).as_ptr() as isize); refresh();
    }
    unsafe fn design_add() {
        let Some((edit,kinds,styles,hwnd))=state(|s|(s.edit,s.design.kinds,s.design.styles,s.hwnd)) else { return; };
        let k=SendMessageW(kinds,CB_GETCURSEL,0,0); let st=SendMessageW(styles,CB_GETCURSEL,0,0);
        if k < 0 || st < 0 { return; }
        let source=get_text(edit);
        match super::studio_design::ajouter(&source,k as usize,st as usize,20,20) {
            Ok(out) => { replace_source(edit,&out); if let Ok(layout)=super::studio_design::lire(&out) { change(|s|s.design.selected=layout.elements.len().checked_sub(1)); } if let Some((text,size))=state(|s|(s.design.text,s.design.size)) { set_text(text,""); set_text(size,""); } refresh(); },
            Err(message) => alert(hwnd,&message),
        }
    }
    unsafe fn design_apply(style_only: bool) {
        let Some((edit,hwnd,text,size,styles,selected))=state(|s|(s.edit,s.hwnd,s.design.text,s.design.size,s.design.styles,s.design.selected)) else { return; };
        let source=get_text(edit); let label=get_text(text); let dimension=get_text(size);
        let choice=SendMessageW(styles,CB_GETCURSEL,0,0);
        let result=if let Some(index)=selected {
            if style_only {
                if choice < 0 { return; }
                super::studio_design::modifier(&source,index,None,None,Some(choice as usize))
            } else {
                super::studio_design::modifier(&source,index,if label.is_empty(){None}else{Some(&label)},if dimension.is_empty(){None}else{Some(&dimension)},None)
            }
        } else if style_only { Err("Sélectionnez un contrôle compatible pour appliquer un style.".into()) }
        else { super::studio_design::modifier_fenetre(&source,if label.is_empty(){None}else{Some(&label)},if dimension.is_empty(){None}else{Some(&dimension)}) };
        match result { Ok(out) => if out != source { replace_source(edit,&out); }, Err(message)=>alert(hwnd,&message) }
    }
    unsafe fn design_colors() {
        let Some((edit,hwnd,fore,bg,index))=state(|s|(s.edit,s.hwnd,s.design.fore,s.design.bg,s.design.selected)) else { return; };
        let Some(index)=index else { alert(hwnd,"Sélectionnez un contrôle compatible."); return; };
        let source=get_text(edit); let text=get_text(fore); let background=get_text(bg);
        if text.trim().is_empty() && background.trim().is_empty() { return; }
        match super::studio_design::modifier_couleurs(&source,index,if text.trim().is_empty(){None}else{Some(text.trim())},if background.trim().is_empty(){None}else{Some(background.trim())}) {
            Ok(out)=>if out!=source { replace_source(edit,&out); }, Err(message)=>alert(hwnd,&message),
        }
    }
    unsafe extern "system" fn canvas_proc(hwnd: Handle,msg:u32,w:Wparam,l:Lparam)->Resultat {
        let old=state(|s|s.design.old_proc).unwrap_or(0);
        let mouse_x=(l as u16 as i16) as i32; let mouse_y=((l as usize >> 16) as u16 as i16) as i32;
        if msg == WM_LBUTTONDOWN {
            let Some(edit)=state(|s|s.edit) else { return 0; };
            if let Ok(layout)=super::studio_design::lire(&get_text(edit)) {
                let (scale,ox,oy)=geometry(hwnd,&layout);
                let mut ordered: Vec<_> = layout.elements.iter().enumerate().collect();
                ordered.sort_by_key(|(_,e)| e.kind != "panel");
                let found=ordered.into_iter().rev().find(|(_,e)| {
                    let x=ox+(e.x as f64*scale) as i32; let y=oy+(e.y as f64*scale) as i32;
                    mouse_x>=x && mouse_y>=y && mouse_x<x+(e.width as f64*scale).max(2.0) as i32 && mouse_y<y+(e.height as f64*scale).max(2.0) as i32
                }).map(|(i,e)|(i,mouse_x-ox-(e.x as f64*scale) as i32,mouse_y-oy-(e.y as f64*scale) as i32));
                change(|s| { s.design.selected=found.map(|v|v.0); s.design.drag=found; });
                if let Some((index,_,_))=found {
                    let e=&layout.elements[index];
                    if let Some((text,size))=state(|s|(s.design.text,s.design.size)) {
                        set_text(text,if e.texte_editable() { &e.label } else { "" });
                        let value=if e.taille_editable() { if e.kind=="input" || e.kind=="dropdown" { e.width.to_string() } else { format!("{}x{}",e.width,e.height) } } else { String::new() };
                        set_text(size,&value);
                    }
                }
                else if let Some((text,size))=state(|s|(s.design.text,s.design.size)) {
                    set_text(text,&layout.title); set_text(size,&format!("{}x{}",layout.width,layout.height));
                }
                if found.is_some() { SetCapture(hwnd); } InvalidateRect(hwnd,ptr::null(),1);
            }
            return 0;
        }
        if msg == WM_LBUTTONUP {
            let drag=state(|s|s.design.drag).flatten(); change(|s|s.design.drag=None); ReleaseCapture();
            if let Some((index,dx,dy))=drag {
                if let Some((edit,parent))=state(|s|(s.edit,s.hwnd)) {
                    let source=get_text(edit);
                    if let Ok(layout)=super::studio_design::lire(&source) {
                        let (scale,ox,oy)=geometry(hwnd,&layout);
                        let x=(((mouse_x-ox-dx) as f64/scale).round() as i32).clamp(0,32767) as u32;
                        let y=(((mouse_y-oy-dy) as f64/scale).round() as i32).clamp(0,32767) as u32;
                        if layout.elements.get(index).map(|e|(e.x,e.y)) != Some((x,y)) {
                            match super::studio_design::deplacer(&source,index,x,y) { Ok(out)=>replace_source(edit,&out), Err(e)=>alert(parent,&e) }
                        }
                    }
                }
            }
            return 0;
        }
        if msg == WM_MOUSEMOVE && state(|s|s.design.drag.is_some()).unwrap_or(false) { return 0; }
        if old != 0 { CallWindowProcW(old,hwnd,msg,w,l) } else { DefWindowProcW(hwnd,msg,w,l) }
    }
    unsafe fn draw_gutter(item: &mut DrawItem) {
        let Some((edit,font))=state(|s|(s.edit,s.font_code)) else { return; };
        let brush=CreateSolidBrush(PANEL); let pen=CreatePen(0,1,PANEL);
        let old_brush=SelectObject(item.dc,brush); let old_pen=SelectObject(item.dc,pen);
        RoundRect(item.dc,item.rect.left,item.rect.top,item.rect.right,item.rect.bottom,0,0);
        SelectObject(item.dc,old_brush); SelectObject(item.dc,old_pen); DeleteObject(brush); DeleteObject(pen);
        let old_font=SelectObject(item.dc,font); SetBkMode(item.dc,1); SetTextColor(item.dc,MUTED);
        let text:Vec<u16>=get_text(edit).encode_utf16().collect();
        let first=SendMessageW(edit,EM_GETFIRSTVISIBLELINE,0,0).max(0) as usize;
        let count=SendMessageW(edit,EM_GETLINECOUNT,0,0).max(0) as usize;
        let initial=SendMessageW(edit,EM_LINEINDEX,first,0).max(0) as usize;
        let mut number=1+text[..initial.min(text.len())].iter().filter(|&&c| c==10).count();
        for line in first..count {
            let offset=SendMessageW(edit,EM_LINEINDEX,line,0); if offset<0 { break; } let offset=offset as usize;
            let pos=SendMessageW(edit,EM_POSFROMCHAR,offset,0); if pos == -1 { break; }
            let y=((pos as usize >> 16) as u16 as i16) as i32 + 1;
            if y >= item.rect.bottom { break; }
            if offset==0 || text.get(offset.wrapping_sub(1))==Some(&10) {
                let label=wide(&number.to_string()); let mut r=Rect {left:2,top:y,right:item.rect.right-6,bottom:y+24};
                DrawTextW(item.dc,label.as_ptr(),-1,&mut r,0x0002|0x0020|0x0800);
            }
            let next=SendMessageW(edit,EM_LINEINDEX,line+1,0);
            if next>=0 && text.get((next as usize).wrapping_sub(1))==Some(&10) { number+=1; }
        }
        SelectObject(item.dc,old_font);
    }
    unsafe fn indent_edit(hwnd: Handle, outdent: bool) {
        let mut start=0u32; let mut end=0u32;
        SendMessageW(hwnd,EM_GETSEL,&mut start as *mut u32 as usize,&mut end as *mut u32 as isize);
        let text:Vec<u16>=get_text(hwnd).encode_utf16().collect();
        let (a,b,mut replacement,s,e)=super::indentation(&text,start as usize,end as usize,outdent);
        if text[a..b] != replacement { replacement.push(0); SendMessageW(hwnd,EM_SETSEL,a,b as isize); SendMessageW(hwnd,EM_REPLACESEL,1,replacement.as_ptr() as isize); }
        SendMessageW(hwnd,EM_SETSEL,s,e as isize); refresh();
    }
    unsafe extern "system" fn edit_proc(hwnd: Handle,msg:u32,w:Wparam,l:Lparam)->Resultat {
        let old=state(|s|s.old_edit_proc).unwrap_or(0);
        if msg == WM_GETDLGCODE { return 0x0004 | 0x0002; }
        if msg == WM_CHAR && w == 9 { indent_edit(hwnd,GetKeyState(0x10)<0); return 0; }
        let result = if old != 0 { CallWindowProcW(old,hwnd,msg,w,l) } else { DefWindowProcW(hwnd,msg,w,l) };
        if msg == WM_KEYUP { refresh(); }
        if matches!(msg, WM_KEYUP | WM_CHAR | 0x0115 | 0x020a | 0x0005 | 0x000c | 0x00b6 | 0x00b7 | 0x00c2) {
            if let Some(gutter)=state(|s|s.gutter) { InvalidateRect(gutter,ptr::null(),1); }
        }
        result
    }
    unsafe extern "system" fn proc(hwnd: Handle,msg:u32,w:Wparam,l:Lparam)->Resultat {
        match msg {
            WM_GETMINMAXINFO => { if l != 0 { let info=&mut *(l as *mut MinMaxInfo); info.min_track.x=800; info.min_track.y=640; } return 0; }
            WM_DRAWITEM => { if l != 0 { let item=&mut *(l as *mut DrawItem); if item.control_id as usize == ID_CANVAS { draw_canvas(item); return 1; } if item.control_id as usize == ID_GUTTER { draw_gutter(item); return 1; } if item.control_type == 4 { draw_button(item); return 1; } } }
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                if let Some((edit,list,search,detail,log,status,guide,title,subtitle,library_label,editor_label,log_label,bg,panel,editor)) = state(|s| (s.edit,s.list,s.search,s.detail,s.log,s.status,s.guide,s.title,s.subtitle,s.library_label,s.editor_label,s.log_label,s.theme.background,s.theme.panel,s.theme.editor)) {
                    let target=l as Handle; let dc=w as Handle;
                    let (color,back,brush) = if target == edit || target == log || target == search || target == detail { (TEXT,EDIT_BACKGROUND,editor) }
                        else if target == list { (TEXT,PANEL,panel) }
                        else if target == title { (TEXT,BACKGROUND,bg) }
                        else if target == library_label || target == editor_label || target == log_label { (ACCENT,BACKGROUND,bg) }
                        else if target == status || target == guide || target == subtitle { (MUTED,BACKGROUND,bg) }
                        else { (TEXT,BACKGROUND,bg) };
                    SetTextColor(dc,color); SetBkColor(dc,back); return brush;
                }
            }
            WM_SIZE => { layout(hwnd); return 0; }
            WM_COMMAND => {
                let id=w & 0xffff; let notification=(w >> 16) & 0xffff;
                match id {
                    ID_VIEW_CODE => design_view(false), ID_VIEW_DESIGN => design_view(true), ID_DESIGN_ADD => design_add(), ID_DESIGN_APPLY => design_apply(false), ID_DESIGN_APPLY_STYLE => design_apply(true), ID_DESIGN_COLORS => design_colors(),
                    ID_NEW => new_file(), ID_OPEN => open(), ID_SAVE => { save(); },
                    ID_CHECK => start_task("check"), ID_BUILD => start_task("build"), ID_RUN => start_task("run"),
                    ID_ENV => { refresh(); }, ID_INSTALL => install_compiler(),
                    ID_ASSOCIER => match inscrire_association() { Ok(()) => alert(hwnd,"Association enregistrée. Si Windows utilise déjà une autre application par défaut, choisissez Vex Studio dans les paramètres Windows."), Err(e) => alert(hwnd,&e) },
                    ID_FOLDER => { if let Some(path) = state(|s|s.path.clone()).flatten() { if let Some(dir) = path.parent() { if let Err(e)=Command::new("explorer.exe").arg(dir).spawn() { alert(hwnd,&e.to_string()); } } } else { alert(hwnd,"Enregistrez d'abord votre fichier."); } },
                    ID_SNIPPETS if notification == 2 => inserer_modele(),
                    ID_SNIPPETS if notification == 1 => afficher_modele(),
                    ID_SEARCH if notification == 0x0300 => filtrer_modeles(),
                    ID_INSERT => inserer_modele(),
                    ID_EDIT => { refresh(); }, _ => ()
                }
                return 0;
            }
            WM_TIMER => {
                let message=STATE.with(|s|s.borrow().as_ref().and_then(|st|st.receiver.try_recv().ok()));
                if let Some(message)=message { if let Some(log)=state(|s|s.log) { set_text(log,&message); } change(|s|s.busy=false); refresh(); }
                return 0;
            }
            WM_CLOSE => { if confirm_discard() { DestroyWindow(hwnd); } return 0; }
            WM_DESTROY => { PostQuitMessage(0); return 0; }
            _ => ()
        }
        DefWindowProcW(hwnd,msg,w,l)
    }
    unsafe fn control(instance:Handle,parent:Handle,class:&str,title:&str,style:u32,id:usize) -> Handle {
        let hwnd=CreateWindowExW(0,wide(class).as_ptr(),wide(title).as_ptr(),WS_CHILD|WS_VISIBLE|style,0,0,100,25,parent,id as isize,instance,ptr::null_mut());
        SendMessageW(hwnd,WM_SETFONT,GetStockObject(17) as usize,1); hwnd
    }
    pub fn run() { unsafe {
        let instance=GetModuleHandleW(ptr::null()); let class=wide("VexStudioWindow");
        let background=CreateSolidBrush(BACKGROUND); let panel=CreateSolidBrush(PANEL); let editor=CreateSolidBrush(EDIT_BACKGROUND);
        let font_ui=CreateFontW(-16,0,0,0,500,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
        let font_code=CreateFontW(-17,0,0,0,400,0,0,0,1,0,0,5,0,wide("Consolas").as_ptr());
        let font_title=CreateFontW(-28,0,0,0,700,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
        let font_section=CreateFontW(-13,0,0,0,700,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
        let wc=WindowClass {style:3,proc:Some(proc),extra_class:0,extra_window:0,instance,icon:LoadIconW(instance,1usize as *const u16),cursor:LoadCursorW(0,32512usize as *const u16),brush:background,menu:ptr::null(),name:class.as_ptr()};
        if RegisterClassW(&wc)==0 { return; }
        let hwnd=CreateWindowExW(0,class.as_ptr(),wide("Vex Studio").as_ptr(),0x00cf0000,0x80000000u32 as i32,0x80000000u32 as i32,1100,760,0,0,instance,ptr::null_mut());
        if hwnd==0 { return; }
        let buttons: Vec<Handle> = [(ID_NEW,"Nouveau"),(ID_OPEN,"Ouvrir"),(ID_SAVE,"Enregistrer"),(ID_CHECK,"Vérifier"),(ID_BUILD,"Compiler"),(ID_RUN,"Lancer"),(ID_FOLDER,"Dossier"),(ID_ENV,"Environnement"),(ID_INSTALL,"Installer TCC"),(ID_ASSOCIER,"Associer les fichiers .vx")].iter().map(|(id,title)|control(instance,hwnd,"BUTTON",title,BS_OWNERDRAW,*id)).collect();
        let edit=control(instance,hwnd,"EDIT","",WS_BORDER|WS_VSCROLL|ES_MULTILINE|ES_AUTOVSCROLL|ES_WANTRETURN,ID_EDIT);
        SendMessageW(edit,EM_SETLIMITTEXT,2_000_000,0);
        let gutter=control(instance,hwnd,"BUTTON","",BS_OWNERDRAW,ID_GUTTER);
        let code_tab=control(instance,hwnd,"BUTTON","Code",BS_OWNERDRAW,ID_VIEW_CODE);
        let visual_tab=control(instance,hwnd,"BUTTON","Interface",BS_OWNERDRAW,ID_VIEW_DESIGN);
        let canvas=control(instance,hwnd,"BUTTON","",BS_OWNERDRAW,ID_CANVAS);
        let kinds=control(instance,hwnd,"COMBOBOX","",0x0003|WS_VSCROLL,ID_DESIGN_TYPE);
        let styles=control(instance,hwnd,"COMBOBOX","",0x0003|WS_VSCROLL,ID_DESIGN_STYLE);
        let add=control(instance,hwnd,"BUTTON","Ajouter",BS_OWNERDRAW,ID_DESIGN_ADD);
        let text=control(instance,hwnd,"EDIT","",WS_BORDER,ID_DESIGN_TEXT);
        let size=control(instance,hwnd,"EDIT","",WS_BORDER,ID_DESIGN_SIZE);
        let apply=control(instance,hwnd,"BUTTON","Appliquer",BS_OWNERDRAW,ID_DESIGN_APPLY);
        let apply_style=control(instance,hwnd,"BUTTON","Style",BS_OWNERDRAW,ID_DESIGN_APPLY_STYLE);
        SendMessageW(text,EM_SETCUEBANNER,0,wide("Texte / indication").as_ptr() as isize);
        SendMessageW(size,EM_SETCUEBANNER,0,wide("Taille").as_ptr() as isize);
        let fore=control(instance,hwnd,"EDIT","",WS_BORDER,ID_DESIGN_FORE);
        let bg=control(instance,hwnd,"EDIT","",WS_BORDER,ID_DESIGN_BG);
        let colors=control(instance,hwnd,"BUTTON","Appliquer couleurs",BS_OWNERDRAW,ID_DESIGN_COLORS);
        SendMessageW(fore,EM_SETCUEBANNER,0,wide("Texte : #RRGGBB").as_ptr() as isize);
        SendMessageW(bg,EM_SETCUEBANNER,0,wide("Fond : #RRGGBB").as_ptr() as isize);
        let help=control(instance,hwnd,"STATIC","Cliquez le fond pour la fenêtre ; glissez un contrôle. Style remplace ses styles.",0,306);
        for kind in super::studio_design::TYPES { SendMessageW(kinds,CB_ADDSTRING,0,wide(kind).as_ptr() as isize); }
        for style in super::studio_design::STYLES { SendMessageW(styles,CB_ADDSTRING,0,wide(style).as_ptr() as isize); }
        SendMessageW(kinds,CB_SETCURSEL,0,0); SendMessageW(styles,CB_SETCURSEL,0,0);
        let list=control(instance,hwnd,"LISTBOX","",WS_BORDER|WS_VSCROLL|1,ID_SNIPPETS);
        let search=control(instance,hwnd,"EDIT","",WS_BORDER,ID_SEARCH);
        SendMessageW(search,EM_SETCUEBANNER,0,wide("Rechercher un modèle...").as_ptr() as isize);
        let detail=control(instance,hwnd,"EDIT","",WS_BORDER|WS_VSCROLL|ES_MULTILINE|ES_AUTOVSCROLL|ES_READONLY,111);
        let insert=control(instance,hwnd,"BUTTON","Insérer le modèle",BS_OWNERDRAW,ID_INSERT);
        let log=control(instance,hwnd,"EDIT","",WS_BORDER|WS_VSCROLL|ES_MULTILINE|ES_AUTOVSCROLL|ES_READONLY,102);
        let status=control(instance,hwnd,"STATIC","",0,103);
        let guide=control(instance,hwnd,"STATIC","Choisissez un modèle puis insérez-le",0,104);
        let title=control(instance,hwnd,"STATIC","VEX STUDIO",0,105);
        let subtitle=control(instance,hwnd,"STATIC","Votre espace pour créer des applications Windows natives",0,106);
        let library_label=control(instance,hwnd,"STATIC","BIBLIOTHÈQUE",0,107);
        let editor_label=control(instance,hwnd,"STATIC","ÉDITEUR",0,108);
        let log_label=control(instance,hwnd,"STATIC","SORTIE",0,109);
        for button in &buttons { SendMessageW(*button,WM_SETFONT,font_ui as usize,1); }
        for control in [code_tab,visual_tab,kinds,styles,add,help,text,size,apply,apply_style,fore,bg,colors] { SendMessageW(control,WM_SETFONT,font_ui as usize,1); }
        SendMessageW(insert,WM_SETFONT,font_ui as usize,1);
        for control in [list,search,detail,guide,status,subtitle] { SendMessageW(control,WM_SETFONT,font_ui as usize,1); }
        for control in [edit,log] { SendMessageW(control,WM_SETFONT,font_code as usize,1); }
        SendMessageW(title,WM_SETFONT,font_title as usize,1);
        for control in [library_label,editor_label,log_label] { SendMessageW(control,WM_SETFONT,font_section as usize,1); }
        let (sender,receiver)=mpsc::channel();
        STATE.with(|s| *s.borrow_mut()=Some(State { design: Design { code_tab,visual_tab,canvas,kinds,styles,add,help,text,size,apply,apply_style,fore,bg,colors,active:false,selected:None,drag:None,old_proc:0 }, hwnd,edit,gutter,font_code,list,search,detail,insert,visible:Vec::new(),log,status,guide,title,subtitle,library_label,editor_label,log_label,buttons,theme:Theme { background,panel,editor,font_ui },old_edit_proc:0,path:None,busy:false,sender,receiver }));
        let old=SetWindowLongPtrW(edit,-4,edit_proc as *const () as isize); change(|s|s.old_edit_proc=old);
        let old_canvas=SetWindowLongPtrW(canvas,-4,canvas_proc as *const () as isize); change(|s|s.design.old_proc=old_canvas);
        if let Some(arg) = env::args_os().nth(1) {
            if !arg.is_empty() {
                let path = PathBuf::from(arg);
                if path.extension().map(|ext| ext.eq_ignore_ascii_case("vx")).unwrap_or(false) {
                    let _ = charger_fichier(path);
                }
            }
        }
        filtrer_modeles(); layout(hwnd); refresh(); SetTimer(hwnd,1,150,0); ShowWindow(hwnd,1); UpdateWindow(hwnd); SetFocus(edit);
        let mut msg:Message=std::mem::zeroed();
        while GetMessageW(&mut msg,0,0,0)>0 {
            if msg.message == WM_KEYDOWN && (msg.hwnd == hwnd || IsChild(hwnd,msg.hwnd) != 0) {
                let ctrl = GetKeyState(0x11) < 0; let shift = GetKeyState(0x10) < 0; let alt = GetKeyState(0x12) < 0;
                if !shift && !alt {
                    if ctrl && msg.wparam == 0x41 {
                        let fields=state(|s|(s.design.text,s.design.size,s.design.fore,s.design.bg)).unwrap_or((0,0,0,0));
                        let target=if msg.hwnd == search || msg.hwnd == detail || msg.hwnd == log || msg.hwnd == fields.0 || msg.hwnd == fields.1 || msg.hwnd == fields.2 || msg.hwnd == fields.3 { msg.hwnd } else { edit };
                        SendMessageW(target,EM_SETSEL,0,-1); SetFocus(target); continue;
                    }
                    let command = if ctrl { match msg.wparam { 0x53 => ID_SAVE, 0x4f => ID_OPEN, 0x4e => ID_NEW, 0x42 => ID_BUILD, _ => 0 } } else if msg.wparam == 0x74 { ID_RUN } else { 0 };
                    if command != 0 { if (msg.lparam as usize & (1 << 30)) == 0 { SendMessageW(hwnd,WM_COMMAND,command,0); } continue; }
                }
            }
            TranslateMessage(&msg); DispatchMessageW(&msg);
        }
        for object in [background,panel,editor,font_ui,font_code,font_title,font_section] { if object != 0 { DeleteObject(object); } }
    } }
}
#[cfg(windows)]
fn main() { windows::run(); }
