//! URI-aware reference processing. Conservative: unrecognized references never justify deletion.
use anyhow::{bail, Result};
use regex::{Captures, Regex};
use std::collections::{HashMap, HashSet};

pub type Entry = (String, Vec<u8>, bool);

fn decode_percent(s: &str) -> Option<String> {
    let b=s.as_bytes(); let mut out=Vec::new(); let mut i=0;
    while i<b.len() {
        if b[i]==b'%' { if i+2>=b.len(){return None;} let hex=std::str::from_utf8(&b[i+1..i+3]).ok()?; out.push(u8::from_str_radix(hex,16).ok()?); i+=3; }
        else {out.push(b[i]);i+=1;}
    }
    String::from_utf8(out).ok()
}
fn encode_uri(s:&str)->String {
    let mut out=String::new();
    for &b in s.as_bytes() { if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {out.push(b as char);} else {out.push_str(&format!("%{b:02X}"));} }
    out
}
pub fn resolve(base:&str, uri:&str)->Option<String> {
    let raw=uri.split(['#','?']).next()?;
    if raw.is_empty() || raw.starts_with('/') || raw.starts_with('#') || raw.starts_with("//") || raw.contains(':') || raw.contains('\\') {return None;}
    let decoded=decode_percent(raw)?;
    let mut segments:Vec<&str>=base.rsplit_once('/').map(|(p,_)|p.split('/').collect()).unwrap_or_default();
    for seg in decoded.split('/') { match seg {""|"."=>{},".."=>{segments.pop()?;},_=>segments.push(seg)} }
    Some(segments.join("/"))
}
fn relative(base:&str,target:&str)->String {
    let a:Vec<_>=base.rsplit_once('/').map(|(p,_)|p.split('/').collect()).unwrap_or_default();
    let b:Vec<_>=target.split('/').collect();
    let common=a.iter().zip(&b).take_while(|(x,y)|x==y).count();
    let mut p=vec!["..";a.len()-common]; p.extend_from_slice(&b[common..]); encode_uri(&p.join("/"))
}
fn is_text(name:&str)->bool {matches!(name.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str(),"opf"|"xhtml"|"html"|"htm"|"css"|"ncx"|"svg"|"xml"|"smil")}
fn uri_regex()->Regex {Regex::new(r#"(?i)(?:\b(?:href|src|poster|xlink:href|data|srcset)\s*=\s*|url\(\s*)["']([^"']+)["']"#).unwrap()}
fn attr_regex()->Regex {Regex::new(r#"(?i)(\b(?:href|src|poster|xlink:href|data)\s*=\s*|url\(\s*)(["'])([^"']+)(["'])"#).unwrap()}
fn srcset_regex()->Regex {Regex::new(r#"(?i)(\bsrcset\s*=\s*)(["'])([^"']+)(["'])"#).unwrap()}
fn rewrite_uri(base:&str,uri:&str,map:&HashMap<String,String>)->String {
    let Some(key)=resolve(base,uri) else {return uri.into()};
    let Some(target)=map.get(&key) else {return uri.into()};
    let tail=uri.find(['?','#']).map(|i|&uri[i..]).unwrap_or("");
    format!("{}{}",relative(base,target),tail)
}
pub fn rewrite(base:&str,text:&str,map:&HashMap<String,String>)->String {
    let attr=attr_regex(); let updated=attr.replace_all(text,|c:&Captures|format!("{}{}{}{}",&c[1],&c[2],rewrite_uri(base,&c[3],map),&c[4])).into_owned();
    srcset_regex().replace_all(&updated,|c:&Captures| {
        let values=c[3].split(',').map(|part| {let trimmed=part.trim(); let mut it=trimmed.splitn(2,char::is_whitespace); let url=it.next().unwrap_or(""); let desc=it.next().unwrap_or(""); format!("{}{}{}",rewrite_uri(base,url,map),if desc.is_empty(){""}else{" "},desc)}).collect::<Vec<_>>().join(", ");
        format!("{}{}{}{}",&c[1],&c[2],values,&c[4])
    }).into_owned()
}
fn collect_refs(base:&str,text:&str)->HashSet<String> {
    let mut found=HashSet::new();
    for c in uri_regex().captures_iter(text) { if let Some(path)=resolve(base,&c[1]) {found.insert(path);} }
    for c in srcset_regex().captures_iter(text) {for item in c[3].split(',') {if let Some(url)=item.split_whitespace().next(){if let Some(path)=resolve(base,url){found.insert(path);}}}}
    found
}
fn manifest_items(opf:&str,text:&str)->Vec<(String,String,String)> {
    let tag=Regex::new(r#"(?is)<(?:[\w.-]+:)?item\b[^>]*>"#).unwrap();
    let href=Regex::new(r#"(?i)\bhref\s*=\s*["']([^"']+)["']"#).unwrap();
    let properties=Regex::new(r#"(?i)\bproperties\s*=\s*["']([^"']+)["']"#).unwrap();
    tag.find_iter(text).filter_map(|m| {let h=href.captures(m.as_str())?;let path=resolve(opf,&h[1])?;let prop=properties.captures(m.as_str()).map(|c|c[1].to_owned()).unwrap_or_default();Some((path,m.as_str().to_owned(),prop))}).collect()
}
/// Returns number of duplicate and unused image resources removed.
/// Fail closed: skip deletion if a manifest is malformed or resources may be referenced by unknown text.
pub fn optimize(entries:&mut Vec<Entry>, duplicates:bool, unused:bool)->Result<(usize,usize)> {
    let mut image_paths:Vec<String>=entries.iter().filter(|(n,_,d)|!*d && n.to_ascii_lowercase().ends_with(".webp")).map(|e|e.0.clone()).collect();
    image_paths.sort();
    let mut redirects=HashMap::<String,String>::new();
    if duplicates {
        let mut first=HashMap::<Vec<u8>,String>::new();
        for path in &image_paths {let bytes=&entries.iter().find(|e|&e.0==path).unwrap().1; if let Some(canonical)=first.get(bytes){redirects.insert(path.clone(),canonical.clone());}else{first.insert(bytes.clone(),path.clone());}}
    }
    let opfs:Vec<_>=entries.iter().filter(|(n,_,_)|n.ends_with(".opf")).map(|(n,b,_)|(n.clone(),String::from_utf8_lossy(b).into_owned())).collect();
    if opfs.is_empty(){bail!("Missing OPF manifest");}
    let mut declared=HashSet::new();let mut protected=HashSet::new();
    for (name,xml) in &opfs {
        for (path,_,props) in manifest_items(name,xml){if props.split_whitespace().any(|x|x=="cover-image" || x=="nav") {protected.insert(path.clone());}declared.insert(path);}
    }
    // Rewrite only references with correctly resolved full paths; never basename-substitute.
    for (name,bytes,dir) in entries.iter_mut() {
        if *dir || !is_text(name) {continue;}
        if let Ok(text)=std::str::from_utf8(bytes){*bytes=rewrite(name,text,&redirects).into_bytes();}
    }
    let mut referenced=HashSet::new();
    let mut all_content=String::new();
    let mut uncertain=false;
    for (name,bytes,dir) in entries.iter() {
        if *dir || !is_text(name) || name.ends_with(".opf") {continue;}
        if let Ok(text)=std::str::from_utf8(bytes){referenced.extend(collect_refs(name,text)); all_content.push_str(text); all_content.push('\n');}
        else {uncertain=true;}
    }
    // Unknown resource formats can contain image references. Never remove based on incomplete graph.
    for (name,_,dir) in entries.iter() {if !*dir && matches!(name.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str(),"js"|"json"|"dtbook") {uncertain=true;} }
    // Legacy EPUB2 cover metadata may reference manifest item IDs, not hrefs.
    // Keep all images if a legacy cover declaration is present and not resolved.
    if opfs.iter().any(|(_,xml)|xml.contains("name=\"cover\"") || xml.contains("name=\'cover\'")) {uncertain=true;}
    let mut removed=HashSet::new();
    let mut dup_count=0;
    for (old,target) in &redirects {if !uncertain && !protected.contains(old) && declared.contains(old) && declared.contains(target) {removed.insert(old.clone());dup_count+=1;}}
    let mut unused_count=0;
    if unused && !uncertain {
        for name in &image_paths {
            if !removed.contains(name) && declared.contains(name) && !referenced.contains(name) && !protected.contains(name) && !name.to_ascii_lowercase().contains("cover") && !all_content.contains(name.rsplit('/').next().unwrap_or(name)) {
                removed.insert(name.clone());unused_count+=1;
            }
        }
    }
    // Remove manifest entries by resolving each item's href against its OPF directory.
    let tag=Regex::new(r#"(?is)<(?:[\w.-]+:)?item\b[^>]*>"#).unwrap();
    let href=Regex::new(r#"(?i)\bhref\s*=\s*["']([^"']+)["']"#).unwrap();
    for (name,bytes,_) in entries.iter_mut().filter(|(n,_,_)|n.ends_with(".opf")) {
        let text=String::from_utf8(bytes.clone())?;
        *bytes=tag.replace_all(&text,|c:&Captures| {let item=&c[0];let drop=href.captures(item).and_then(|h|resolve(name,&h[1])).is_some_and(|p|removed.contains(&p));if drop{String::new()}else{item.to_owned()}}).into_owned().into_bytes();
    }
    entries.retain(|(n,_,_)|!removed.contains(n));
    Ok((dup_count,unused_count))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn unicode_and_percent_encoded_paths(){assert_eq!(resolve("OPS/text/a.xhtml","../images/Za%C5%BC%C3%B3%C5%82%C4%87.jpg"),Some("OPS/images/Zażółć.jpg".into()));}
    #[test] fn relative_and_fragments(){let m=HashMap::from([("OPS/images/a.jpg".into(),"OPS/pictures/b.webp".into())]);assert_eq!(rewrite("OPS/text/ch.xhtml",r#"<img src="../images/a.jpg#frag"/>"#,&m),r#"<img src="../pictures/b.webp#frag"/>"#);}
    #[test] fn identical_basename_different_directories(){let m=HashMap::from([("OPS/images/a.jpg".into(),"OPS/images/a.webp".into())]);assert_eq!(rewrite("OPS/ch.xhtml",r#"<img src="images/a.jpg"/><img src="other/a.jpg"/>"#,&m),r#"<img src="images/a.webp"/><img src="other/a.jpg"/>"#);}
    #[test] fn css_url(){let m=HashMap::from([("OPS/images/a.jpg".into(),"OPS/images/a.webp".into())]);assert_eq!(rewrite("OPS/styles/main.css","x{background:url('../images/a.jpg')}",&m),"x{background:url('../images/a.webp')}");}
    #[test] fn duplicate_rewrites_and_removes_exact_manifest_item(){
        let mut e=vec![("OPS/package.opf".into(),br#"<package><manifest><item href="images/a.webp" media-type="image/webp"/><item href="other/b.webp" media-type="image/webp"/></manifest></package>"#.to_vec(),false),("OPS/ch.xhtml".into(),br#"<img src="other/b.webp"/>"#.to_vec(),false),("OPS/images/a.webp".into(),vec![1,2],false),("OPS/other/b.webp".into(),vec![1,2],false)];
        let (d,u)=optimize(&mut e,true,false).unwrap();assert_eq!((d,u),(1,0));assert!(e.iter().any(|x|x.0=="OPS/images/a.webp"));assert!(!e.iter().any(|x|x.0=="OPS/other/b.webp"));assert!(String::from_utf8_lossy(&e[1].1).contains("images/a.webp"));
    }
    #[test] fn unused_preserves_referenced_and_cover(){
        let mut e=vec![("OPS/package.opf".into(),br#"<package><manifest><item href="images/used.webp"/><item href="images/unused.webp"/><item href="images/cover.webp" properties="cover-image"/></manifest></package>"#.to_vec(),false),("OPS/ch.xhtml".into(),br#"<img src="images/used.webp"/>"#.to_vec(),false),("OPS/images/used.webp".into(),vec![1],false),("OPS/images/unused.webp".into(),vec![2],false),("OPS/images/cover.webp".into(),vec![3],false)];
        let (_,u)=optimize(&mut e,false,true).unwrap();assert_eq!(u,1);assert!(!e.iter().any(|x|x.0=="OPS/images/unused.webp"));assert!(e.iter().any(|x|x.0=="OPS/images/cover.webp"));
    }
}

/// Reconcile WebP archive members with OPF manifest after image renames/removals.
/// Preserve existing item IDs and properties, drop repeated href entries, and add missing resources.
pub fn reconcile_manifest(entries: &mut Vec<Entry>) -> Result<()> {
    let images: HashSet<String> = entries.iter().filter(|(n,_,d)| !*d && n.to_ascii_lowercase().ends_with(".webp")).map(|e|e.0.clone()).collect();
    let opfs: Vec<usize> = entries.iter().enumerate().filter(|(_,e)|e.0.ends_with(".opf")).map(|(i,_)|i).collect();
    if opfs.is_empty() { bail!("No OPF to reconcile"); }
    let tag = Regex::new(r#"(?is)<(?:[\w.-]+:)?item\b[^>]*>"#).unwrap();
    let href = Regex::new(r#"(?i)\bhref\s*=\s*["']([^"']+)["']"#).unwrap();
    let media = Regex::new(r#"(?i)\bmedia-type\s*=\s*["'][^"']*["']"#).unwrap();
    let id = Regex::new(r#"(?i)\bid\s*=\s*["']([^"']+)["']"#).unwrap();
    let mut claimed = HashSet::new();
    for index in opfs {
        let name=entries[index].0.clone();
        let xml=String::from_utf8(entries[index].1.clone())?;
        let mut seen=HashSet::new();
        let mut ids=HashSet::new();
        let cleaned=tag.replace_all(&xml,|c:&Captures| {
            let item=&c[0];
            let path=href.captures(item).and_then(|h|resolve(&name,&h[1]));
            let Some(path)=path else {return item.to_string()};
            let item_id=id.captures(item).map(|m|m[1].to_string());
            if path.ends_with(".webp") {
                if !images.contains(&path) || !seen.insert(path.clone()) {return String::new();}
                if let Some(ref key)=item_id {if !ids.insert(key.clone()) {return String::new();}}
                claimed.insert(path);
                if media.is_match(item) {media.replace(item,"media-type=\"image/webp\"").into_owned()}
                else {item.replacen("/>"," media-type=\"image/webp\"/>",1)}
            } else {if let Some(key)=item_id {ids.insert(key);} item.to_string()}
        }).into_owned();
        let mut missing:Vec<_>=images.difference(&claimed).cloned().collect(); missing.sort();
        // In multiple-rendition books only add missing images to the first package;
        // subsequent package files retain their own resource inventories.
        let mut additions=String::new();
        if !missing.is_empty() && index==entries.iter().position(|e|e.0.ends_with(".opf")).unwrap() {
            for (i,path) in missing.iter().enumerate() {
                let mut n=i; let key=loop {let key=format!("webp_added_{n}");if !ids.contains(&key){break key;}n+=1;};
                ids.insert(key.clone());
                additions.push_str(&format!("<item id=\"{key}\" href=\"{}\" media-type=\"image/webp\"/>",relative(&name,path)));
                claimed.insert(path.clone());
            }
        }
        let updated=if let Some(pos)=cleaned.find("</manifest>") {let mut out=cleaned;out.insert_str(pos,&additions);out} else {bail!("Missing </manifest> in {name}");};
        entries[index].1=updated.into_bytes();
    }
    Ok(())
}
#[cfg(test)]
mod manifest_regression_tests {
    use super::*;
    #[test]
    fn missing_and_duplicate_webp_manifest_items() {
        let mut e=vec![("OPS/package.opf".into(),br#"<package><manifest><item id="a" href="images/a.webp" media-type="image/jpeg"/><item id="b" href="images/a.webp" media-type="image/webp"/></manifest></package>"#.to_vec(),false),
        ("OPS/images/a.webp".into(),vec![1],false),("OPS/images/b.webp".into(),vec![2],false)];
        reconcile_manifest(&mut e).unwrap();
        let text=String::from_utf8(e[0].1.clone()).unwrap();
        assert_eq!(text.matches("href=\"images/a.webp\"").count(),1);
        assert!(text.contains("href=\"images/b.webp\""));
        assert!(!text.contains("image/jpeg"));
    }
}
