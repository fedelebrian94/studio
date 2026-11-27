
use std::{fs::File,io::Cursor,path::Path,sync::Arc};
use memmap2::Mmap;
pub struct Stem { map:Mmap, offset:usize, frames:usize, ratio:f64 }
impl Stem {
    pub fn open(path:&Path,rate:f64,length:usize)->Result<Arc<Self>,String>{
        let file=File::open(path).map_err(|e|e.to_string())?;
        // Studio reads completed Demucs exports; it never modifies a mapped WAV.
        let map=unsafe{Mmap::map(&file)}.map_err(|e|e.to_string())?;
        let reader=hound::WavReader::new(Cursor::new(&map[..])).map_err(|e|e.to_string())?;
        let spec=reader.spec();let frames=reader.duration() as usize;
        if spec.bits_per_sample!=16 || spec.channels!=2 || spec.sample_format!=hound::SampleFormat::Int{return Err("Stem WAV stereo PCM 16 bit richiesto".into());}
        if (frames as f64/spec.sample_rate as f64-length as f64/rate).abs()>0.15{return Err("Durata stem incompatibile".into());}
        let offset=reader.into_inner().position() as usize;
        if frames>(map.len()-offset)/4{return Err("Stem incompleto".into());}
        Ok(Arc::new(Self{map,offset,frames,ratio:spec.sample_rate as f64/rate}))
    }
    fn sample(&self,i:usize)->[f32;2]{
        let t=i as f64*self.ratio;let k=t as usize;if k>=self.frames{return [0.;2]}
        let sample=|frame:usize,ch:usize|{let n=self.offset+4*frame+ch*2;i16::from_le_bytes([self.map[n],self.map[n+1]]) as f32/32768.};
        std::array::from_fn(|ch|{let a=sample(k,ch);a+(sample((k+1).min(self.frames-1),ch)-a)*t.fract() as f32})
    }
}
pub type Mix=Vec<Arc<Stem>>;
pub fn sample(stems:&Mix,original:&[[f32;2]],i:usize)->[f32;2]{
    if stems.is_empty(){return original.get(i).copied().unwrap_or_default();}
    stems.iter().fold([0.;2],|mut sum,s|{let v=s.sample(i);sum[0]+=v[0];sum[1]+=v[1];sum})
}
