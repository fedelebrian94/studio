use std::ffi::c_void;
use std::ptr::NonNull;

type State = *mut c_void;
#[link(name = "rubberband", kind = "dylib")]
extern "C" {
    fn rubberband_new(rate:u32, channels:u32, options:i32, ratio:f64, pitch:f64) -> State;
    fn rubberband_delete(s:State);
    fn rubberband_get_preferred_start_pad(s:State) -> u32;
    fn rubberband_get_start_delay(s:State) -> u32;
    fn rubberband_set_max_process_size(s:State, frames:u32);
    fn rubberband_set_time_ratio(s:State, ratio:f64);
    fn rubberband_set_pitch_scale(s:State, pitch:f64);
    fn rubberband_process(s:State, input:*const *const f32, frames:u32, last:i32);
    fn rubberband_available(s:State) -> i32;
    fn rubberband_retrieve(s:State, output:*const *mut f32, frames:u32) -> u32;
}

#[derive(Default)]
pub struct Stretch {
    state: Option<NonNull<c_void>>,
    rate: u32,
    input_pos: f64,
    pad: usize,
    trim: usize,
    speed: f64,
    pitch: f64,
}
// Each handle belongs to one Engine. The playback stream locks that Engine before processing.
unsafe impl Send for Stretch {}
impl Clone for Stretch { fn clone(&self) -> Self { Self::default() } }
impl Drop for Stretch {
    fn drop(&mut self) { if let Some(s)=self.state.take() {unsafe {rubberband_delete(s.as_ptr())}} }
}
impl Stretch {
    pub fn render(&mut self, mut sample:impl FnMut(usize)->[f32;2], length:usize, pos:f64, source_rate:f64, output_rate:f64, speed:f64, cents:f64, block:&mut Vec<[f32;2]>) {
        const N:usize=256;
        let rate=output_rate.round() as u32;
        let pitch=2f64.powf(cents/1200.);
        if self.state.is_none() || self.rate!=rate {
            *self=Self::default();
            let s=unsafe {rubberband_new(rate,2,0x30000001,1./speed,pitch)};
            self.state=Some(NonNull::new(s).expect("Rubber Band initialization"));
            unsafe {rubberband_set_max_process_size(s,N as u32)};
            self.pad=unsafe {rubberband_get_preferred_start_pad(s)} as usize;
            self.trim=unsafe {rubberband_get_start_delay(s)} as usize;
            self.input_pos=pos; self.rate=rate; self.speed=speed; self.pitch=pitch;
        }
        let s=self.state.unwrap().as_ptr();
        if speed!=self.speed {unsafe {rubberband_set_time_ratio(s,1./speed)}; self.speed=speed;}
        if pitch!=self.pitch {unsafe {rubberband_set_pitch_scale(s,pitch)}; self.pitch=pitch;}
        block.clear();
        while block.len()<N {
            let available=unsafe {rubberband_available(s)}.max(0) as usize;
            if available>0 {
                let count=available.min(N).min(if self.trim>0 {self.trim} else {N-block.len()});
                let mut l=[0.;N]; let mut r=[0.;N];
                let got=unsafe {rubberband_retrieve(s,[l.as_mut_ptr(),r.as_mut_ptr()].as_ptr(),count as u32)} as usize;
                if self.trim>0 {self.trim-=got;} else {block.extend((0..got).map(|i|[l[i],r[i]]));}
            } else {
                let mut l=[0.;N]; let mut r=[0.;N];
                for i in 0..N {
                    if self.pad>0 {self.pad-=1; continue;}
                    let idx=self.input_pos as usize;
                    if idx<length {let a=sample(idx);
                        let b=if idx+1<length{sample(idx+1)}else{a}; let t=self.input_pos.fract() as f32;
                        l[i]=a[0]+t*(b[0]-a[0]); r[i]=a[1]+t*(b[1]-a[1]);
                    }
                    self.input_pos+=source_rate/output_rate;
                }
                unsafe {rubberband_process(s,[l.as_ptr(),r.as_ptr()].as_ptr(),N as u32,0)};
            }
        }
    }
}
