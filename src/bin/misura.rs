#[path="../audio.rs"] mod audio;
#[path="../measure.rs"] mod measure;
fn main()->Result<(),Box<dyn std::error::Error>>{println!("{}",measure::measure()?);Ok(())}
