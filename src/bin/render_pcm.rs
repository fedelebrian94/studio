#[path = "../audio.rs"]
mod audio;
use std::{env, path::Path};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 4 { return Err("usage: render_pcm input.wav output.wav speed".into()); }
    let (frames, rate) = audio::read(Path::new(&args[1]))?;
    let speed: f64 = args[3].parse()?;
    if !(0.05..=2.0).contains(&speed) { return Err("invalid speed".into()); }
    let mut engine = audio::Engine::default();
    engine.data = std::sync::Arc::new(frames);
    engine.rate = rate;
    engine.output = rate;
    engine.speed = speed;
    engine.volume = 1.0;
    engine.playing = true;
    let spec = hound::WavSpec { channels: 2, sample_rate: rate as u32, bits_per_sample: 32, sample_format: hound::SampleFormat::Float };
    let mut writer = hound::WavWriter::new(std::io::BufWriter::new(std::fs::OpenOptions::new().write(true).create_new(true).open(&args[2])?), spec)?;
    while engine.pos < engine.data.len() as f64 {
        for sample in engine.next() { writer.write_sample(sample)?; }
    }
    writer.finalize()?;
    Ok(())
}
