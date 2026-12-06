use std::{env, fs, path::PathBuf};

fn u16le(b: &[u8], p: usize) -> u16 { u16::from_le_bytes(b[p..p+2].try_into().expect("icône tronquée")) }
fn u32le(b: &[u8], p: usize) -> u32 { u32::from_le_bytes(b[p..p+4].try_into().expect("icône tronquée")) }
fn w16(b: &mut Vec<u8>, v: u16) { b.extend(v.to_le_bytes()); }
fn w32(b: &mut Vec<u8>, v: u32) { b.extend(v.to_le_bytes()); }
fn align(b: &mut Vec<u8>) { while b.len() % 4 != 0 { b.push(0); } }

fn icons(ico: &[u8]) -> Vec<(u16, u16, Vec<u8>)> {
    assert!(ico.len() >= 6 && u16le(ico, 0) == 0 && u16le(ico, 2) == 1, "fichier ICO invalide");
    let count = u16le(ico, 4) as usize;
    assert!(count > 0 && 6 + count * 16 <= ico.len(), "répertoire ICO invalide");
    let mut group = vec![0, 0, 1, 0]; w16(&mut group, count as u16);
    let mut resources = Vec::new();
    for i in 0..count {
        let pos = 6 + i * 16;
        let size = u32le(ico, pos + 8) as usize;
        let start = u32le(ico, pos + 12) as usize;
        let end = start.checked_add(size).filter(|end| *end <= ico.len()).expect("image ICO tronquée");
        group.extend_from_slice(&ico[pos..pos+12]); w16(&mut group, (i + 1) as u16);
        resources.push((3, (i + 1) as u16, ico[start..end].to_vec()));
    }
    resources.push((14, 1, group));
    resources
}

fn res_entry(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    align(out); w32(out, data.len() as u32); w32(out, 32);
    w16(out, 0xffff); w16(out, kind); w16(out, 0xffff); w16(out, id);
    w32(out, 0); w16(out, 0x1030); w16(out, 0); w32(out, 0); w32(out, 0);
    out.extend_from_slice(data); align(out);
}

fn res(resources: &[(u16,u16,Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new(); res_entry(&mut out, 0, 0, &[]);
    for (kind,id,data) in resources { res_entry(&mut out,*kind,*id,data); }
    out
}

// Objet COFF avec un répertoire de ressources et des relocalisations RVA, pour les linkers GNU.
fn coff(resources: &[(u16,u16,Vec<u8>)], arch: &str) -> Vec<u8> {
    let (machine, relocation) = match arch { "x86_64" => (0x8664, 3), "x86" => (0x014c, 7), "aarch64" => (0xaa64, 2), _ => panic!("architecture Windows GNU non prise en charge : {arch}") };
    let count = resources.len(); let icons = count - 1;
    let root = 0usize; let type_icons = 32usize; let type_group = type_icons + 16 + icons * 8;
    let names = type_group + 24; let entries = names + count * 24; let data_start = entries + count * 16;
    let mut section = vec![0u8; data_start];
    fn put16(b: &mut [u8], p: usize, v: u16) { b[p..p+2].copy_from_slice(&v.to_le_bytes()); }
    fn put32(b: &mut [u8], p: usize, v: u32) { b[p..p+4].copy_from_slice(&v.to_le_bytes()); }
    put16(&mut section,root+14,2);
    put32(&mut section,16,3); put32(&mut section,20,0x80000000 | type_icons as u32);
    put32(&mut section,24,14); put32(&mut section,28,0x80000000 | type_group as u32);
    put16(&mut section,type_icons+14,icons as u16); put16(&mut section,type_group+14,1);
    let mut relocations = Vec::new();
    for (i,(_,id,data)) in resources.iter().enumerate() {
        let p = if i < icons { type_icons+16+i*8 } else { type_group+16 };
        let name = names+i*24; let entry = entries+i*16;
        put32(&mut section,p,*id as u32); put32(&mut section,p+4,0x80000000 | name as u32);
        put16(&mut section,name+14,1); put32(&mut section,name+16,0); put32(&mut section,name+20,entry as u32);
        align(&mut section); let offset=section.len() as u32;
        put32(&mut section,entry,offset); put32(&mut section,entry+4,data.len() as u32);
        section.extend_from_slice(data); relocations.push(entry as u32);
    }
    align(&mut section);
    let raw = 60u32; let reloc = raw + section.len() as u32; let symbols = reloc + count as u32 * 10;
    let mut out=Vec::new(); w16(&mut out,machine); w16(&mut out,1); w32(&mut out,0); w32(&mut out,symbols); w32(&mut out,1); w16(&mut out,0); w16(&mut out,0);
    out.extend_from_slice(b".rsrc\0\0\0"); w32(&mut out,0); w32(&mut out,0); w32(&mut out,section.len() as u32); w32(&mut out,raw); w32(&mut out,reloc); w32(&mut out,0); w16(&mut out,count as u16); w16(&mut out,0); w32(&mut out,0x40300040);
    out.extend(section);
    for offset in relocations { w32(&mut out,offset); w32(&mut out,0); w16(&mut out,relocation); }
    out.extend_from_slice(b".rsrc\0\0\0"); w32(&mut out,0); w16(&mut out,1); w16(&mut out,0); out.push(3); out.push(0); w32(&mut out,4);
    out
}

fn main() {
    println!("cargo:rerun-if-changed=assets/vex_studio.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let target_env=env::var("CARGO_CFG_TARGET_ENV").expect("environnement cible absent");
    let root=PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("dossier du projet absent"));
    let resources=icons(&fs::read(root.join("assets/vex_studio.ico")).expect("lecture de l'icône impossible"));
    let out=PathBuf::from(env::var_os("OUT_DIR").expect("dossier de sortie absent"));
    let (filename, bytes) = match target_env.as_str() {
        "msvc" => ("vex_studio.res",res(&resources)),
        "gnu" | "gnullvm" => ("vex_studio.o",coff(&resources,&env::var("CARGO_CFG_TARGET_ARCH").expect("architecture absente"))),
        _ => panic!("environnement Windows non pris en charge : {target_env}"),
    };
    let path=out.join(filename); fs::write(&path,bytes).expect("écriture de la ressource impossible");
    println!("cargo:rustc-link-arg-bin=vex_studio={}",path.display());
}
