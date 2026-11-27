use super::{Session,Settings};
use std::path::{Path,PathBuf};

fn fields(line:&str)->Vec<String>{
    let mut result=vec![String::new()];
    let mut chars=line.chars();
    while let Some(c)=chars.next(){
        match c {
            ','=>result.push(String::new()),
            '\\'=>if let Some(next)=chars.next(){result.last_mut().unwrap().push(next)},
            _=>result.last_mut().unwrap().push(c),
        }
    }
    result
}
fn seconds(s:&str)->Option<f64>{
    let mut it=s.split(':');
    let h:f64=it.next()?.parse().ok()?;
    let m:f64=it.next()?.parse().ok()?;
    let sec:f64=it.next()?.parse().ok()?;
    Some(h*3600.+m*60.+sec)
}
pub(super) fn open(path:&Path)->Result<Session,String>{
    let bytes=std::fs::read(path).map_err(|e|e.to_string())?;
    let text=std::str::from_utf8(&bytes).map_err(|_|"Codifica XSC non supportata")?.trim_start_matches('\u{feff}');
    if !text.starts_with("XSC Transcribe.Document"){return Err("Intestazione XSC sconosciuta".into())}
    let mut section=String::new();
    let mut session=Session::default();
    let mut rate=0.;
    let mut frames=0.;
    let mut speed=1.;
    for line in text.lines(){
        let f=fields(line);
        let get=|i:usize|f.get(i).map(String::as_str).unwrap_or("");
        match (section.as_str(),get(0)){
            (_,"SectionStart")=>section=get(1).to_owned(),
            (_,"SectionEnd")=>section.clear(),
            ("Main","SoundFileName")=>{
                let nearby=path.parent().unwrap_or(Path::new(".")).join(get(1));
                session.file=if nearby.is_file(){nearby}else{PathBuf::from(get(3))};
            }
            ("Main","SoundFileInfo")=>{rate=get(5).parse().unwrap_or(0.);frames=get(6).parse().unwrap_or(0.);}
            ("View0","FX_Speed") if get(1)=="1"=>speed=get(3).parse::<f64>().unwrap_or(100000.)/100000.,
            ("Markers",kind @ ("S"|"M"|"B"))=>{
                let time=seconds(get(5)).ok_or("Tempo marker XSC non valido")?;
                let label=match kind{"S"=>"Sezione","M"=>"Misura",_=>"Beat"};
                session.marks.push((time,label.into(),get(3).into()));
            }
            ("Loops","L")=>if let (Some(a),Some(b))=(seconds(get(8)),seconds(get(9))){if b>a{session.loops.push((a,b,get(5).into()));}},
            _=>{}
        }
    }
    if rate<=0. || !session.file.is_file(){return Err("Dati audio mancanti: controlla che il file audio sia accanto al progetto XSC.".into())}
    for m in &mut session.marks {m.0*=rate;}
    for l in &mut session.loops {l.0*=rate;l.1*=rate;}
    session.settings=Some(Settings{speed,cents:0.,volume:0.8,bpm:120.,mode:0,click:false,gains:[0.;31],position:0.,region:None,a:0.,b:frames,zoom:1.,start:0.,transpose:0});
    Ok(session)
}
#[cfg(test)]
mod tests {
    #[test]
    fn reads_session_saved_by_transcribe_970(){
        let p=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../reference/accordo-970/esempio-970.xsc");
        let s=super::open(&p).unwrap();
        assert_eq!(s.settings.unwrap().speed,0.5);
        assert_eq!(s.marks.iter().map(|m|m.0 as u32).collect::<Vec<_>>(),[24000,60000,120000]);
        assert!(s.file.is_file());
    }
}
