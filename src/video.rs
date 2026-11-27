use std::{ffi::OsStr,os::windows::ffi::OsStrExt,path::Path};
#[link(name="winmm")]
extern "system"{fn mciSendStringW(cmd:*const u16,reply:*mut u16,len:u32,callback:usize)->u32;}
fn cmd(command:&str)->Result<String,String>{let words:Vec<_>=OsStr::new(command).encode_wide().chain(Some(0)).collect();let mut reply=[0u16;256];let err=unsafe{mciSendStringW(words.as_ptr(),reply.as_mut_ptr(),256,0)};if err!=0{return Err(format!("Video Windows: errore {err}"));}Ok(String::from_utf16_lossy(&reply[..reply.iter().position(|&x|x==0).unwrap_or(255)]))}
pub struct Video{playing:bool,speed:u32,last:i64}
impl Video{pub fn open(path:&Path)->Result<Self,String>{cmd(&format!("open \"{}\" type mpegvideo alias studiovideo",path.display()))?;let video=Self{playing:false,speed:1000,last:-1};cmd("setaudio studiovideo off")?;cmd("set studiovideo time format milliseconds")?;cmd("window studiovideo state show")?;Ok(video)}
pub fn sync(&mut self,playing:bool,speed:f64,ms:i64)->Result<(),String>{let rate=(speed*1000.) as u32;if rate!=self.speed{cmd(&format!("set studiovideo speed {rate}"))?;self.speed=rate;}if !playing && self.playing{cmd("pause studiovideo")?;}let at=cmd("status studiovideo position")?.trim().parse::<i64>().unwrap_or(-1000);if (playing && (ms-at).abs()>120)||(!playing && self.last!=ms){cmd(&format!("seek studiovideo to {ms}"))?;if playing{cmd("play studiovideo")?;}}else if playing && !self.playing{cmd("play studiovideo")?;}self.playing=playing;self.last=ms;Ok(())}}
impl Drop for Video{fn drop(&mut self){let _=cmd("close studiovideo");}}
