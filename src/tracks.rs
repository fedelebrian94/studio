use super::{decode, Desk};
use std::{path::{Path,PathBuf},process::{Command,Child},sync::Arc};
use std::os::windows::process::CommandExt;

#[derive(Default)]
pub struct Tracks {
    original: Arc<Vec<[f32;2]>>,
    folder: PathBuf,
    pub selected: Vec<PathBuf>,
    files: Vec<PathBuf>,
    job: Option<Child>,
    temp: Option<tempfile::TempDir>,
    high: bool,
}

impl Tracks {
    pub fn load(&mut self, path:&Path, pcm:Arc<Vec<[f32;2]>>) {
        *self=Self::default();self.original=pcm;self.high=true;
        let _=path;
    }
    pub fn has_stems(&self)->bool{!self.files.is_empty()}
    pub fn busy(&self)->bool{self.job.is_some()}
    pub fn restore(&mut self,folder:&Path,source:&Path){
        self.folder=folder.to_owned();self.refresh(source);
    }
    pub fn save_media(&self,project:&Path,source:&Path)->Result<PathBuf,String>{
        use std::{fs,io::{self,Read}};
        fn copy(src:&Path,dst:&Path)->io::Result<()>{
            if dst.is_file(){
                if src.canonicalize()?==dst.canonicalize()? {return Ok(());}
                let mut a=fs::File::open(src)?;let mut b=fs::File::open(dst)?;
                let mut x=[0;65536];let mut y=[0;65536];
                loop{let n=a.read(&mut x)?;let m=b.read(&mut y)?;if n!=m || x[..n]!=y[..m]{return Err(io::Error::other("Media differenti già presenti: scegli un nuovo nome per il progetto"));}if n==0{return Ok(());}}
            }
            let mut temp=tempfile::NamedTempFile::new_in(dst.parent().unwrap())?;
            io::copy(&mut fs::File::open(src)?,&mut temp)?;
            temp.persist_noclobber(dst)?;Ok(())
        }
        let result=(||->io::Result<PathBuf>{
            let relative=PathBuf::from(format!("{}.media",project.file_name().unwrap().to_string_lossy()));
            let root=project.parent().unwrap().join(&relative);fs::create_dir_all(&root)?;
            let name=source.file_name().ok_or_else(||io::Error::other("Nome audio mancante"))?;
            copy(source,&root.join(name))?;
            if !self.files.is_empty(){let stems=root.join("htdemucs_6s").join(source.file_stem().unwrap());fs::create_dir_all(&stems)?;
            for file in &self.files{copy(file,&stems.join(file.file_name().unwrap()))?;}}
            Ok(relative.join(name))
        })();result.map_err(|e|e.to_string())
    }
    fn refresh(&mut self,source:&Path){
        let dir=self.folder.join("htdemucs_6s").join(source.file_stem().unwrap_or_default());
        self.files=["vocals","drums","bass","guitar","piano","other"].iter().map(|n|dir.join(format!("{n}.wav"))).collect();
        if !self.files.iter().all(|f|f.is_file()){self.files.clear();}
    }
    fn generate(&mut self,path:PathBuf,ctx:eframe::egui::Context)->Result<(),String>{
        let run=(||->std::io::Result<()>{
            let tmp=tempfile::Builder::new().prefix("Studio-stem-").tempdir()?;
            let python=std::env::var_os("STUDIO_STEM_PYTHON").map(PathBuf::from).unwrap_or_else(||Path::new(env!("CARGO_MANIFEST_DIR")).join(".stem-python/Scripts/python.exe"));
            let child=Command::new(python).creation_flags(0x08000000)
                .args(["-m","demucs","-n","htdemucs_6s","-d",&std::env::var("STUDIO_STEM_DEVICE").unwrap_or_else(|_|"cuda".into()),"--shifts",if self.high{"5"}else{"1"},"--overlap",if self.high{"0.5"}else{"0.25"},"-o"])
                .arg(tmp.path()).arg(path).spawn()?;
            self.folder=tmp.path().to_owned();self.temp=Some(tmp);self.job=Some(child);Ok(())
        })();
        ctx.request_repaint();run.map_err(|e|e.to_string())
    }
}
impl Drop for Tracks{
    fn drop(&mut self){if let Some(mut child)=self.job.take(){let _=child.kill();let _=child.wait();}}
}
impl Desk {
 pub fn tracks_ui(&mut self,ui:&mut eframe::egui::Ui){
    if self.tracks.original.is_empty(){return;}
    if let Some(child)=self.tracks.job.as_mut(){
        match child.try_wait(){
            Ok(Some(exit))=>{self.tracks.job=None;if exit.success(){self.tracks.refresh(&self.session.file);}self.status=if self.tracks.files.is_empty(){"Separazione fallita"}else{"Stem pronti"}.into();}
            Ok(None)=>ui.ctx().request_repaint_after(std::time::Duration::from_millis(300)),
            Err(e)=>self.status=e.to_string()
        }
    }
    
    let mut choice=None;
    ui.horizontal_wrapped(|ui|{
        if super::block_button(ui,"Originale",self.tracks.selected.is_empty(),false).clicked(){choice=Some(None);}
        for path in &self.tracks.files{
            let name=match path.file_stem().and_then(|s|s.to_str()).unwrap_or(""){"bass"=>"Basso","drums"=>"Batteria","vocals"=>"Voce","guitar"=>"Chitarra","piano"=>"Piano",_=>"Altro"};
            if super::block_button(ui,name,self.tracks.selected.contains(path),false).clicked(){choice=Some(Some(path.clone()));}
        }
        if self.tracks.job.is_some(){ui.spinner();ui.label("Separazione sulla GPU…");}
        else if self.tracks.files.is_empty(){ui.checkbox(&mut self.tracks.high,"Qualità alta");if super::block_button(ui,"Genera stem",false,false).clicked(){if let Err(e)=self.tracks.generate(self.session.file.clone(),ui.ctx().clone()){self.status=e;}}}
    });
    if let Some(path)=choice{
        let mut selected=self.tracks.selected.clone();
        match path {
            None=>selected.clear(),
            Some(p) if selected.contains(&p)=>selected.retain(|item|item!=&p),
            Some(p)=>selected.push(p),
        }
        let rate=self.engine.lock().unwrap().rate;
        let next=selected.iter().map(|p|super::audio::stem_mix::Stem::open(p,rate,self.tracks.original.len())).collect::<Result<Vec<_>,_>>();
        let next=match next{Ok(v)=>v,Err(err)=>{self.status=err;return;}};
        self.engine.lock().unwrap().change_stems(next);self.tracks.selected=selected;
    }
 }
}


#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn stereo_stems_play_together_at_half_speed(){
        let dir=std::env::temp_dir().join(format!("studio-mix-{}",std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let paths=[dir.join("left.wav"),dir.join("right.wav")];
        for (ch,path) in paths.iter().enumerate(){
            let sr=if ch==0{48000}else{44100};
            let mut w=hound::WavWriter::create(path,hound::WavSpec{channels:2,sample_rate:sr,bits_per_sample:16,sample_format:hound::SampleFormat::Int}).unwrap();
            for i in 0..sr{let v=((i as f64/sr as f64*[330.,550.][ch]*std::f64::consts::TAU).sin()*8000.) as i16;
                for c in 0..2{w.write_sample(if c==ch{v}else{0i16}).unwrap();}}
            w.finalize().unwrap();
        }
        let mut e=crate::audio::Engine::default();e.data=Arc::new(vec![[0.;2];48000]);e.change_stems(paths.iter().map(|p|crate::audio::stem_mix::Stem::open(p,48000.,48000).unwrap()).collect());e.speed=0.5;e.restart();
        let pcm:Vec<_>=(0..96000).map(|_|e.next()).collect();assert_eq!(e.pos,48000.);
        for ch in 0..2{let count=pcm[24000..72000].windows(2).filter(|w|w[0][ch]<=0. && w[1][ch]>0.).count();assert!(count.abs_diff([330,550][ch])<=2);}
        e.seek(0.);e.playing=true;e.change_stems(vec![]);for _ in 0..16000{e.next();}let before=e.pos;e.change_stems(vec![crate::audio::stem_mix::Stem::open(&paths[0],48000.,48000).unwrap()]);assert!(e.playing);assert_eq!(e.pos,before);let switched:Vec<_>=(0..24000).map(|_|e.next()).collect();assert!(switched[16000..].iter().any(|s|s[0].abs()>0.1));assert!(switched[16000..].iter().all(|s|s[1].abs()<0.01));drop(e);for path in paths{std::fs::remove_file(path).unwrap();}
        std::fs::remove_dir(dir).unwrap();
    }
}

#[cfg(test)]
mod storage_tests {
    use super::*;
    #[test]
    fn close_discards_preview_and_project_reopens_its_own_stems() {
        let project=tempfile::tempdir().unwrap();
        let source=project.path().join("song.wav");
        std::fs::write(&source,b"original").unwrap();
        let mut tracks=Tracks::default();
        let preview=tempfile::tempdir().unwrap();
        let transient=preview.path().to_owned();
        let stems=transient.join("htdemucs_6s/song");
        std::fs::create_dir_all(&stems).unwrap();
        for name in ["vocals","drums","bass","guitar","piano","other"]{
            std::fs::write(stems.join(format!("{name}.wav")),name.as_bytes()).unwrap();
        }
        tracks.temp=Some(preview);tracks.restore(&transient,&source);
        let saved=project.path().join(tracks.save_media(&project.path().join("study.json"),&source).unwrap());
        drop(tracks);
        assert!(!transient.exists());
        let mut reopened=Tracks::default();reopened.restore(saved.parent().unwrap(),&saved);
        assert_eq!(std::fs::read(saved).unwrap(),b"original");
        assert_eq!(reopened.files.len(),6);
        assert_eq!(std::fs::read(&reopened.files[3]).unwrap(),b"guitar");
    }
}
