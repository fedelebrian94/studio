#[path="../audio.rs"] mod audio;
#[path="../media.rs"] mod media;
use std::path::PathBuf;
use serde::Deserialize;
#[derive(Deserialize)]struct Job{source:PathBuf,destination:PathBuf,speed_percent:f64,#[serde(default)]pitch_cents:f64}
fn main()->Result<(),Box<dyn std::error::Error>>{let path=std::env::args_os().nth(1).ok_or("Specificare una lista di lavori in JSON")?;let jobs:Vec<Job>=serde_json::from_slice(&std::fs::read(path)?)?;for j in jobs{if !(5.0..=200.).contains(&j.speed_percent)|| !(-3600.0..=3600.).contains(&j.pitch_cents){return Err("Velocità o pitch fuori intervallo".into())}let (data,rate)=audio::read(&j.source)?;let mut e=audio::Engine::default();e.data=std::sync::Arc::new(data);e.rate=rate;e.output=rate;e.speed=j.speed_percent/100.;e.cents=j.pitch_cents;e.volume=1.;media::export(&e,&j.destination)?;}Ok(())}
