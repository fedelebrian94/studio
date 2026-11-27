#[path="stretch.rs"] mod stretch;
use std::{path::Path, sync::{Arc,Mutex}};
use cpal::traits::{HostTrait,DeviceTrait,StreamTrait};
#[path="stem_mix.rs"] pub mod stem_mix;
pub type Stereo=[f32;2];
#[derive(Clone)]
pub struct Engine {
 pub stems:stem_mix::Mix,pub previous:stem_mix::Mix,pub fade:usize,pub reference:Option<(f64,usize)>,pub capture:Option<Vec<f32>>,pub revision:u64,pub data:Arc<Vec<Stereo>>,pub rate:f64,pub output:f64,pub anchor:f64,pub semitones:i32,pub pos:f64,pub speed:f64,pub cents:f64,pub volume:f32,pub mode:usize,pub playing:bool,pub region:Option<(f64,f64)>,pub bpm:f64,pub click:bool,
 stretch:stretch::Stretch,block:Vec<Stereo>,index:usize,valid:bool,pub gains:[f32;31], filters:[[f32;5];31], memory:[[[f32;2];2];31],cached:[f32;31],
}
impl Default for Engine {fn default()->Self{Self{stems:vec![],previous:vec![],fade:0,reference:None,capture:None,revision:0,data:Arc::new(vec![]),rate:48000.,output:48000.,anchor:0.,semitones:0,pos:0.,speed:1.,cents:0.,volume:0.8,mode:0,playing:false,region:None,bpm:120.,click:false,stretch:Default::default(),block:vec![],index:0,valid:false,gains:[0.;31],cached:[f32::NAN;31],filters:[[0.;5];31],memory:[[[0.;2];2];31]}}}
impl Engine{
 pub fn sample(&self,i:usize)->Stereo{stem_mix::sample(&self.stems,&self.data,i)}
 pub fn change_stems(&mut self,next:stem_mix::Mix){self.previous=std::mem::replace(&mut self.stems,next);self.fade=if self.playing{512}else{0};}
 pub fn select(&mut self,a:f64,b:f64){
    self.anchor=a.min(b);
    self.region=if a==b{None}else{Some((self.anchor,a.max(b)))};
    self.seek(self.anchor);
 }
 pub fn restart(&mut self){
    self.seek(self.region.map_or(self.anchor,|r|r.0));
    self.playing=!self.data.is_empty();
 }

 pub fn seek(&mut self,p:f64){self.revision=self.revision.wrapping_add(1);self.pos=p.clamp(0.,self.data.len() as f64);self.index=self.block.len();self.valid=false;self.stretch=Default::default();self.memory=[[[0.;2];2];31];}
 fn prepare(&mut self) {
    let data=&self.data;let current=&self.stems;let prev=&self.previous;let fade=&mut self.fade;
    self.stretch.render(|i|{let mut a=stem_mix::sample(current,data,i);if *fade>0{let b=stem_mix::sample(prev,data,i);let w=*fade as f32/512.;for ch in 0..2{a[ch]+=(b[ch]-a[ch])*w;}*fade-=1;}a},data.len(),self.pos,self.rate,self.output,self.speed,self.cents+100.*self.semitones as f64,&mut self.block);
    self.index=0;
 }
 pub fn next(&mut self)->Stereo{if !self.playing{return [0.;2]}if let Some((a,b))=self.region{if self.pos>=b{self.seek(a)}}if self.pos>=self.data.len() as f64{self.playing=false;return [0.;2]}if self.index>=self.block.len(){self.prepare()}let mut s=self.block[self.index];self.index+=1;
 for i in 0..31{let gain=self.gains[i];if gain==0.{continue}if self.cached[i]!=gain{let w=std::f32::consts::TAU*(20.*2f32.powf(i as f32/3.)).min(self.output as f32*0.46)/self.output as f32;let alpha=w.sin()/8.6;let a=10f32.powf(gain/40.);let k=1.+alpha/a;self.filters[i]=[(1.+alpha*a)/k,-2.*w.cos()/k,(1.-alpha*a)/k,-2.*w.cos()/k,(1.-alpha/a)/k];self.cached[i]=gain;}let f=self.filters[i];for c in 0..2{let m=&mut self.memory[i][c];let y=f[0]*s[c]+m[0];m[0]=f[1]*s[c]-f[3]*y+m[1];m[1]=f[2]*s[c]-f[4]*y;s[c]=y;}}
 if self.mode==1{s=[(s[0]+s[1])*0.5;2]}if self.mode==2{s=[(s[0]-s[1])*0.5;2]}let t=(self.pos/self.rate)%(60./self.bpm);let click=if self.click && t<0.02{(t*7200.).sin() as f32*(1.-t as f32/0.02)*0.25}else{0.};self.pos+=self.speed*self.rate/self.output;s.map(|v|((v+click)*self.volume).clamp(-1.,1.))}
}
pub fn read(path:&Path)->Result<(Vec<Stereo>,f64),String>{let mut r=hound::WavReader::open(path).map_err(|e|e.to_string())?;let spec=r.spec();let raw:Result<Vec<f32>,_>=match spec.sample_format{hound::SampleFormat::Float=>r.samples::<f32>().collect(),_=>r.samples::<i32>().map(|s|s.map(|x|x as f32/2f32.powi(spec.bits_per_sample as i32-1))).collect()};Ok((raw.map_err(|e|e.to_string())?.chunks_exact(spec.channels as usize).map(|f|[f[0],*f.get(1).unwrap_or(&f[0])]).collect(),spec.sample_rate as f64))}
pub fn stream(engine:Arc<Mutex<Engine>>)->Result<cpal::Stream,String>{let d=cpal::default_host().default_output_device().ok_or("Uscita audio assente")?;let cfg=d.default_output_config().map_err(|e|e.to_string())?;let n=cfg.channels() as usize;engine.lock().unwrap().output=cfg.sample_rate().0 as f64;
 macro_rules! open{($ty:ty)=>{d.build_output_stream(&cfg.clone().into(),move |buf:&mut [$ty],_|{let mut e=engine.lock().unwrap();for f in buf.chunks_mut(n){let active=e.playing && e.pos<e.data.len() as f64;let mut s=e.next();if let Some((hz,i))=e.reference{let t=i as f64/e.output;let v=((std::f64::consts::TAU*hz*t).sin()*(-6.*t).exp()*(t*100.).min(1.)*0.3) as f32*e.volume;s=s.map(|x|(x+v).clamp(-1.,1.));e.reference=if t<0.65{Some((hz,i+1))}else{None};}if active{if let Some(samples)=&mut e.capture{samples.push(s[0]);}}for (i,v) in f.iter_mut().enumerate(){*v=<$ty as cpal::FromSample<f32>>::from_sample_(if n==1{(s[0]+s[1])*0.5}else{s[i%2]});}}},|err|eprintln!("{err}"),None)}}
 let s=match cfg.sample_format(){cpal::SampleFormat::F32=>open!(f32),cpal::SampleFormat::I16=>open!(i16),cpal::SampleFormat::U16=>open!(u16),_=>return Err("Formato uscita non supportato".into())}.map_err(|e|e.to_string())?;s.play().map_err(|e|e.to_string())?;Ok(s)}

#[cfg(test)]
mod transport_tests {
 use super::*;
 #[test]
 fn selection_repeats_and_restart_uses_anchor(){
   let mut e=Engine::default();e.data=Arc::new(vec![[0.;2];48000]);
   e.select(24000.,12000.); e.restart();
   assert_eq!(e.pos,12000.);
   for _ in 0..12001{e.next();}
   assert_eq!(e.pos,12001.);e.restart();assert_eq!(e.pos,12000.);assert!(e.playing);
   e.select(4200.,4200.);e.next();e.restart();assert_eq!(e.pos,4200.);assert!(e.region.is_none());
 }
 #[test]
 fn transpose_raises_rendered_a_by_one_semitone_at_half_speed(){
    let mut e=Engine::default();e.data=Arc::new((0..96000).map(|i|[(std::f64::consts::TAU*440.*i as f64/48000.).sin() as f32*0.2;2]).collect());
    e.speed=0.5;e.semitones=1;e.restart();
    let pcm:Vec<_>=(0..96000).map(|_|e.next()[0]).collect();
    let crossings:Vec<_>=pcm[24000..].windows(2).enumerate().filter(|(_,w)|w[0]<=0. && w[1]>0.).map(|(i,_)|i).collect();
    let hz=(crossings.len()-1) as f64*48000./(crossings.last().unwrap()-crossings[0]) as f64;
    println!("Measured {hz:.3} Hz");assert!((hz-466.164).abs()<0.5);
 }
}
