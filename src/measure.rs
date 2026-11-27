use crate::audio::{self,Engine};
use std::sync::{Arc,Mutex};
use std::fmt::Write as _;
pub fn measure()->Result<String,Box<dyn std::error::Error>>{
 let mut report=String::new();let sr=48000.;let length=96000;
 for speed in [1.,0.5]{for signal in ["tono","accordo","transitori"]{
 let mut e=Engine::default();e.speed=speed;e.volume=1.;e.playing=true;
 e.data=Arc::new((0..length).map(|i|{let t=i as f64/sr;let tone=|hz:f64|(std::f64::consts::TAU*t*hz).sin()*0.18;
 let y=match signal{"tono"=>tone(440.),"accordo"=>tone(261.63)+tone(329.63)+tone(392.),_=>if i%24000<96{(1.-(i%24000) as f64/96.)*0.8}else{0.}};[y as f32;2]}).collect());
 e.capture=Some(Vec::with_capacity(800000));let shared=Arc::new(Mutex::new(e));let stream=audio::stream(shared.clone())?;let deadline=std::time::Instant::now()+std::time::Duration::from_secs(12);while shared.lock().unwrap().playing{if std::time::Instant::now()>deadline{return Err("Timeout uscita audio".into())}std::thread::sleep(std::time::Duration::from_millis(15));}drop(stream);let mut guard=shared.lock().unwrap();let sr=guard.output;let pcm=guard.capture.take().unwrap();
 let duration=pcm.len() as f64/sr;write!(report,"{signal} {speed}x: {duration:.6} s")?;assert!((duration-2./speed).abs()<1./sr);
 let central=&pcm[12000..pcm.len()-12000];
 if signal=="tono"{let crossings:Vec<_>=central.windows(2).enumerate().filter(|(_,w)|w[0]<=0. && w[1]>0.).map(|(i,_)|i).collect();let hz=(crossings.len()-1) as f64*sr/(crossings.last().unwrap()-crossings[0]) as f64;write!(report,", {hz:.3} Hz")?;assert!((hz-440.).abs()<1.);}
 if signal=="accordo"{for f in [261.63,329.63,392.]{let mut best=(0.,0.);for j in -24..=24{let hz=f+j as f64*0.25;let mut re=0.;let mut im=0.;for (i,&s) in central.iter().enumerate().step_by(4){let phase=i as f64*hz*std::f64::consts::TAU/sr;re+=phase.cos()*s as f64;im+=phase.sin()*s as f64;}let power=re*re+im*im;if power>best.0{best=(power,hz);}}write!(report,", {:.2} Hz",best.1)?;}}
 if signal=="transitori"{let mut starts=vec![];let mut last=None;for (i,&s) in pcm.iter().enumerate(){if s.abs()>0.08{if last.map_or(true,|n|i-n>480){starts.push(i as f64/sr);}last=Some(i);}}write!(report,", attacchi {starts:?}")?;}writeln!(report)?;
 }}Ok(report)}
