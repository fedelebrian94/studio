#![windows_subsystem="windows"]
mod audio;
mod tracks;
mod xsc;
mod media;
mod decode;
mod video;
mod youtube;
use audio::Engine;
use eframe::egui::{self,Color32,Pos2,Stroke};
use serde::{Serialize,Deserialize};
use std::{path::PathBuf,sync::{Arc,Mutex}};
#[derive(Default,Serialize,Deserialize)]
struct Session{#[serde(default)]snap:bool,#[serde(default)]positions:Vec<(f64,String)>,#[serde(default)]settings:Option<Settings>,file:PathBuf,marks:Vec<(f64,String,String)>,loops:Vec<(f64,f64,String)>}
#[derive(Serialize,Deserialize)]struct Settings{speed:f64,cents:f64,volume:f32,bpm:f64,mode:usize,click:bool,gains:[f32;31],position:f64,region:Option<(f64,f64)>,a:f64,b:f64,zoom:f64,start:f64,transpose:i32}
struct Desk{youtube_job:Option<youtube::Download>,youtube_media:Option<youtube::Download>,pending_youtube:Option<youtube::Download>,follow:bool,nav_drag:Option<OverviewDrag>,light:bool,pending_audio:Option<PathBuf>,tracks:tracks::Tracks,play_key:egui::Key,transpose:i32,video:Option<video::Video>,midi:Option<midir::MidiInputConnection<()>>,rec:Option<media::Recording>,engine:Arc<Mutex<Engine>>,_stream:Option<cpal::Stream>,session:Session,shot:Option<PathBuf>,frames:u32,status:String,zoom:f64,start:f64,a:f64,b:f64,label:String,kind:String,eq:bool}
#[derive(Clone,Copy)]
struct OverviewDrag {
    origin: Pos2,
    zoom: f64,
    anchor: f64,
    fraction: f64,
    dragged: bool,
}
fn theme_file()->Option<PathBuf>{Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("StudioTrascrizione/tema.txt"))}
fn accent(light:bool)->Color32{if light{Color32::from_rgb(61,44,190)}else{Color32::from_rgb(193,180,255)}}
fn signal()->Color32{Color32::from_rgb(213,255,58)}
fn display_fonts(ctx:&egui::Context){
    let mut fonts=egui::FontDefinitions::default();
    fonts.font_data.insert("studio-body".into(),egui::FontData::from_static(include_bytes!("../assets/fonts/SpaceGrotesk-SemiBold.ttf")).into());
    fonts.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0,"studio-body".into());
    let path=std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_default().join("Fonts/ariblk.ttf");
    let mut names=fonts.families[&egui::FontFamily::Proportional].clone();
    if let Ok(bytes)=std::fs::read(path){
        fonts.font_data.insert("studio-display".into(),egui::FontData::from_owned(bytes).into());names.insert(0,"studio-display".into());
    }
    fonts.families.insert(egui::FontFamily::Name("Display".into()),names);ctx.set_fonts(fonts);
}
fn headline(text:&str,size:f32)->egui::RichText{egui::RichText::new(text).font(egui::FontId::new(size,egui::FontFamily::Name("Display".into())))}
fn block_button(ui:&mut egui::Ui,label:&str,selected:bool,primary:bool)->egui::Response {
    let depth=if primary{8.}else{5.};
    let size=if primary{22.}else{15.};
    let font=egui::FontId::new(size,egui::FontFamily::Name("Display".into()));
    let text=ui.painter().layout_no_wrap(label.to_owned(),font,Color32::BLACK);
    let face_size=egui::vec2((text.size().x+24.).max(if primary{78.}else{0.}),if primary{39.}else{30.});
    let (bounds,response)=ui.allocate_exact_size(face_size+egui::vec2(depth,depth),egui::Sense::click());
    let base=egui::Rect::from_min_size(bounds.min,face_size);
    let travel=if response.is_pointer_button_down_on(){depth-1.}else if response.hovered(){1.}else{0.};
    let face=base.translate(egui::vec2(travel,travel));
    let rear=base.translate(egui::vec2(depth,depth));
    let painter=ui.painter();
    painter.add(egui::Shape::convex_polygon(vec![face.left_top(),face.right_top(),rear.right_top(),rear.right_bottom(),rear.left_bottom(),face.left_bottom()],Color32::BLACK,Stroke::NONE));
    let fill=if !ui.is_enabled(){Color32::from_gray(143)}else if primary{signal()}else if selected{Color32::from_rgb(190,168,255)}else if ui.visuals().dark_mode{Color32::from_rgb(193,186,209)}else{Color32::from_rgb(255,253,238)};
    painter.rect_filled(face,0.,fill);
    painter.rect_stroke(face,0.,Stroke::new(2.,Color32::BLACK),egui::StrokeKind::Inside);
    painter.galley(face.center()-text.size()*0.5,text,Color32::BLACK);
    if response.has_focus(){painter.rect_stroke(face.shrink(4.),0.,Stroke::new(1.,Color32::BLACK),egui::StrokeKind::Inside);}
    response.widget_info(||egui::WidgetInfo::selected(egui::WidgetType::Button,ui.is_enabled(),selected,label));
    response
}
fn set_theme(ctx:&egui::Context,light:bool){
    let mut v=if light{egui::Visuals::light()}else{egui::Visuals::dark()};
    let ink=if light{Color32::from_rgb(26,23,34)}else{Color32::from_rgb(239,236,249)};
    let sheet=if light{Color32::from_rgb(244,241,221)}else{Color32::from_rgb(67,60,80)};
    let tile=if light{Color32::from_rgb(255,254,247)}else{Color32::from_rgb(50,45,65)};
    v.panel_fill=sheet;v.window_fill=sheet;v.window_corner_radius=0.into();v.menu_corner_radius=0.into();
    for w in [&mut v.widgets.inactive,&mut v.widgets.hovered,&mut v.widgets.active,&mut v.widgets.open]{
        w.corner_radius=0.into();w.bg_fill=tile;w.weak_bg_fill=tile;w.bg_stroke=Stroke::new(1.5,ink);w.fg_stroke=Stroke::new(1.5,ink);
    }
    let focus=if light{Color32::from_rgb(218,208,255)}else{Color32::from_rgb(78,61,112)};
    v.widgets.hovered.weak_bg_fill=focus;v.widgets.active.weak_bg_fill=focus;v.selection.bg_fill=focus;v.selection.stroke=Stroke::new(2.,ink);
    v.window_stroke=Stroke::new(2.,ink);ctx.set_visuals(v);
    ctx.style_mut(|s|{for role in [egui::TextStyle::Body,egui::TextStyle::Button]{s.text_styles.insert(role,egui::FontId::proportional(15.));}s.spacing.item_spacing=egui::vec2(8.,6.);s.spacing.button_padding=egui::vec2(11.,5.);s.spacing.interact_size.y=28.;});
}
fn follow_start(position:f64,length:f64,visible:f64)->f64{
    position.clamp(0.,length)-visible/2.
}
#[test]
fn follow_keeps_playhead_centered_including_track_edges(){
    assert_eq!(follow_start(420.,1000.,200.),320.);
    assert_eq!(follow_start(20.,1000.,200.),-80.);
    assert_eq!(follow_start(990.,1000.,200.),890.);
    assert_eq!(follow_start(500.,1000.,1000.),0.);
    for pos in [0.,1.,20.,420.,999.,1000.] {
        assert_eq!(pos-follow_start(pos,1000.,200.),100.);
    }
    assert_eq!(follow_start(421.,1000.,200.)-follow_start(420.,1000.,200.),1.);
}
fn overview_zoom(length:f64,initial:f64,up:f64,anchor:f64,fraction:f64,pan:f64)->(f64,f64){
    let zoom=(initial*(up/90.).exp2()).clamp(1.,64.);
    let span=length/zoom;
    (zoom,(anchor-fraction*span+pan).clamp(0.,length-span))
}
#[cfg(test)]
#[test]
fn overview_zoom_tracks_anchor_and_bounds(){
    assert_eq!(overview_zoom(1000.,2.,90.,450.,0.4,0.),(4.,350.));
    assert_eq!(overview_zoom(1000.,4.,-90.,450.,0.4,0.),(2.,250.));
    assert_eq!(overview_zoom(1000.,2.,-900.,990.,0.5,0.),(1.,0.));
    assert_eq!(overview_zoom(1024.,32.,900.,1024.,0.5,0.),(64.,1008.));
    assert_eq!(overview_zoom(1000.,2.,0.,450.,0.4,120.),(2.,370.));
    assert_eq!(overview_zoom(1000.,2.,90.,450.,0.4,120.),(4.,470.));
    assert_eq!(overview_zoom(1000.,2.,90.,450.,0.4,-120.),(4.,230.));
    assert_eq!(overview_zoom(1000.,2.,90.,450.,0.4,900.),(4.,750.));
    assert_eq!(overview_zoom(1000.,2.,90.,450.,0.4,-900.),(4.,0.));
}
impl Desk{
fn save_project(&mut self)->Result<bool,String>{
    let Some(p)=rfd::FileDialog::new().add_filter("Sessione",&["json"]).save_file() else{return Ok(false)};
    let e=self.engine.lock().unwrap();self.session.settings=Some(Settings{speed:e.speed,cents:e.cents,volume:e.volume,bpm:e.bpm,mode:e.mode,click:e.click,gains:e.gains,position:e.pos,region:e.region,a:self.a,b:self.b,zoom:self.zoom,start:self.start,transpose:self.transpose});drop(e);let rel=self.tracks.save_media(&p,&self.session.file)?;let mut json=serde_json::to_value(&self.session).map_err(|e|e.to_string())?;json["file"]=serde_json::json!(rel);let mut tmp=tempfile::NamedTempFile::new_in(p.parent().unwrap()).map_err(|e|e.to_string())?;serde_json::to_writer_pretty(&mut tmp,&json).map_err(|e|e.to_string())?;tmp.persist(&p).map_err(|e|e.to_string())?;Ok(true)
}
fn paste_youtube(&mut self){
    let result=youtube::clipboard_url().and_then(|url|youtube::Download::start(&url));
    match result{
        Ok(job)=>{self.youtube_job=Some(job);self.status="Caricamento audio da YouTube…".into();}
        Err(error)=>self.status=error,
    }
}
fn poll_youtube(&mut self,ctx:&egui::Context){
    let result=self.youtube_job.as_mut().and_then(|job|job.poll());
    if let Some(result)=result{
        let job=self.youtube_job.take().unwrap();
        match result{
            Ok(path)=>{
                self.request_audio(path.clone());
                if self.pending_audio.is_some(){self.pending_youtube=Some(job);}
                else if self.session.file==path{self.youtube_media=Some(job);}
            }
            Err(error)=>self.status=error,
        }
    }
    if self.youtube_job.is_some(){ctx.request_repaint_after(std::time::Duration::from_millis(100));}
}
fn request_audio(&mut self,path:PathBuf){
    self.youtube_job=None;
    self.pending_youtube=None;
    if self.rec.is_some(){self.status="Termina la registrazione prima di aprire un altro brano.".into();return;}
    if self.tracks.has_stems() || self.tracks.busy() || !self.session.marks.is_empty() || !self.session.loops.is_empty() || !self.session.positions.is_empty(){
        self.pending_audio=Some(path);
    }else if let Err(err)=self.load(path){self.status=err;}
}

fn open_session(&mut self,p:&std::path::Path)->Result<(),String>{let mut s:Session=if p.extension().is_some_and(|v|v.eq_ignore_ascii_case("xsc")){self.status="Importazione XSC: audio, velocità, marker e intervalli loop. Gli altri effetti usano le impostazioni predefinite.".into();xsc::open(&p)?}else{serde_json::from_slice(&std::fs::read(&p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?};let bundled=s.file.is_relative() && s.file.parent().is_some_and(|d|d.extension().is_some_and(|e|e=="media"));if bundled{s.file=p.parent().unwrap().join(&s.file);}self.load(s.file.clone())?;if bundled{self.tracks.restore(s.file.parent().unwrap(),&s.file);}if let Some(v)=&s.settings{let mut e=self.engine.lock().unwrap();e.speed=v.speed.clamp(0.05,2.);e.cents=v.cents.clamp(-3600.,3600.);e.volume=v.volume.clamp(0.,1.);e.bpm=v.bpm.clamp(20.,360.);e.mode=v.mode;e.click=v.click;e.gains=v.gains;e.anchor=v.region.map_or(v.position,|r|r.0);e.seek(v.position);e.region=v.region;self.a=v.a;self.b=v.b;self.zoom=v.zoom.clamp(1.,64.);self.start=v.start;self.transpose=v.transpose;e.semitones=self.transpose;}self.session=s;Ok(())}

fn load(&mut self,p:PathBuf)->Result<(),String>{let (data,rate)=decode::open(&p)?;self.status.clear();self.transpose=0;self.video=None;if p.extension().is_some_and(|ext|["mp4","mov","m4v","avi","mkv"].contains(&ext.to_string_lossy().to_lowercase().as_str())){match video::Video::open(&p){Ok(v)=>self.video=Some(v),Err(err)=>self.status=err}}let mut e=self.engine.lock().unwrap();let output=e.output;*e=Engine::default();e.output=output;e.playing=false;e.region=None;e.anchor=0.;e.data=Arc::new(data);self.tracks.load(&p,e.data.clone());e.rate=rate;e.seek(0.);self.start=0.;self.zoom=1.;self.a=0.;self.b=e.data.len() as f64;self.session=Session{file:p,..Default::default()};self.youtube_job=None;self.youtube_media=None;Ok(())}
fn toggle(e:&mut Engine){let playing=e.playing;e.restart();if playing{e.playing=false;}}
}
impl eframe::App for Desk{fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
 self.poll_youtube(ctx);
 if self.pending_audio.is_none(){
    if let Some(path)=ctx.input(|i|i.raw.dropped_files.iter().find_map(|f|f.path.clone())){
        self.request_audio(path);
    }
 }
 if let Some(path)=self.pending_audio.clone(){
    egui::Modal::new(egui::Id::new("replace_audio")).show(ctx,|ui|{
        ui.heading("Salvare il progetto corrente?");
        ui.label(format!("Stai per aprire {}.",path.file_name().unwrap_or_default().to_string_lossy()));
        if self.tracks.busy(){ui.label("Attendi la fine della separazione per salvare anche gli stem.");}
        if !self.status.is_empty(){ui.label(&self.status);}
        ui.horizontal(|ui|{
            let save=ui.add_enabled(!self.tracks.busy(),egui::Button::new("Salva e apri")).clicked();
            let discard=ui.button("Apri senza salvare").clicked();
            if ui.button("Annulla").clicked(){self.pending_audio=None;self.pending_youtube=None;}
            if discard || (save && match self.save_project(){Ok(done)=>done,Err(e)=>{self.status=e;false}}){
                self.pending_audio=None;
                let media=self.pending_youtube.take();
                match self.load(path){Ok(())=>self.youtube_media=media,Err(e)=>self.status=e}
            }
        });
    });
 }
 self.frames+=1;if let Some(path)=self.shot.as_ref(){if self.frames==120{ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));}ctx.input(|i|for event in &i.events{if let egui::Event::Screenshot{image,..}=event{if let Some(p)=path.parent(){let _=std::fs::create_dir_all(p);}let bytes:Vec<_>=image.pixels.iter().flat_map(|c|c.to_array()).collect();image::save_buffer(path,&bytes,image.width() as u32,image.height() as u32,image::ColorType::Rgba8).expect("PNG");let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR"));if path.components().any(|v|v.as_os_str()=="checks"){let shots=root.join("shots");if std::fs::create_dir_all(&shots).is_ok(){let _=std::fs::copy(path,shots.join("now.png"));}}ctx.send_viewport_cmd(egui::ViewportCommand::Close);}});ctx.request_repaint();}
 egui::TopBottomPanel::top("files").show(ctx,|ui|{ui.horizontal(|ui|{egui::Frame::new().fill(signal()).stroke(Stroke::new(2.,Color32::BLACK)).inner_margin(egui::Margin::symmetric(10,1)).show(ui,|ui|{ui.label(headline("STUDIO",27.).color(Color32::BLACK));});ui.separator();let file=block_button(ui,"File",false,false);let menu=file.id.with("menu");if file.clicked(){ui.memory_mut(|m|m.toggle_popup(menu));}egui::popup_below_widget(ui,menu,&file,egui::PopupCloseBehavior::CloseOnClickOutside,|ui|{ui.set_width(205.);ui.style_mut().wrap_mode=Some(egui::TextWrapMode::Extend);ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min),|ui|{if ui.button("Apri audio o video").clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("Audio o video",&["wav","flac","mp3","ogg","m4a","aac","aiff","mp4","mov","mkv"]).pick_file(){self.request_audio(p);}}
 if ui.button("Apri sessione").clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("Sessione",&["json","xsc"]).pick_file(){let res=self.open_session(&p);if let Err(err)=res{self.status=err;}}}
 if ui.add_enabled(!self.session.file.as_os_str().is_empty() && !self.tracks.busy(),egui::Button::new("Salva progetto")).clicked(){match self.save_project(){Ok(true)=>self.status="Progetto salvato con i media".into(),Ok(false)=>{},Err(err)=>self.status=err}}});});
    let paste=ui.add_enabled_ui(self.youtube_job.is_none() && self.pending_audio.is_none() && self.rec.is_none(),|ui|block_button(ui,"Incolla link YouTube",false,false)).inner;
    if paste.clicked(){self.paste_youtube();}
    paste.on_hover_text("Copia un link YouTube e premi qui per aprire l’audio");
    if self.youtube_job.is_some(){ui.spinner();}
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
        let previous=self.light;
        if block_button(ui,"Chiaro",self.light,false).clicked(){self.light=true;}if block_button(ui,"Scuro",!self.light,false).clicked(){self.light=false;}
        if self.light!=previous{set_theme(ctx,self.light);if let Some(p)=theme_file(){if let Some(parent)=p.parent(){let _=std::fs::create_dir_all(parent);}let _=std::fs::write(p,if self.light{"light"}else{"dark"});}}
    });});});
 egui::TopBottomPanel::top("stems").show(ctx,|ui|self.tracks_ui(ui)); let mut e=self.engine.lock().unwrap().clone();let was_playing=e.playing;let original_revision=e.revision;let original_note=e.reference;
 let amber=accent(self.light);let ink=ctx.style().visuals.strong_text_color();let paper=if self.light{Color32::from_rgb(255,254,246)}else{Color32::from_rgb(20,17,32)};
 let transport_key = !ctx.wants_keyboard_input() && ctx.input_mut(|input| {
    let mut pressed=false;
    input.events.retain(|event| {
        if let egui::Event::Key{key,pressed:down,repeat,..}=event {
            if *key==egui::Key::Space || *key==self.play_key { pressed |= *down && !*repeat; return false; }
        }
        true
    });
    pressed
 });
 egui::TopBottomPanel::bottom("transport").show(ctx,|ui|{ui.add_space(5.);
 ui.horizontal_wrapped(|ui|{if block_button(ui,if e.playing{"■"}else{"▶"},false,true).clicked() || transport_key {Self::toggle(&mut e);}if ui.button("⏮").clicked(){self.a=0.;self.b=0.;e.select(0.,0.);}ui.separator();for (title,forward) in [("◀ Marker",false),("Marker ▶",true)]{if ui.button(title).clicked(){let at=self.session.marks.iter().map(|m|m.0).filter(|&v|if forward{v>e.pos+1.}else{v<e.pos-1.}).min_by(|a,b|if forward{a.total_cmp(b)}else{b.total_cmp(a)});if let Some(at)=at{self.a=at;self.b=at;e.select(at,at);}}}ui.separator();let sec=e.pos/e.rate;ui.label(egui::RichText::new(format!("{:02}:{:05.2}",sec as u64/60,sec%60.)).monospace().strong().size(24.));ui.separator();for v in [0.5,0.75,1.]{if block_button(ui,&format!("{}%",v*100.),e.speed==v,false).clicked(){e.speed=v;}}ui.add(egui::Slider::new(&mut e.speed,0.05..=2.).text("Velocità"));});
 ui.collapsing("Accordatura, volume ed effetti",|ui|{ui.horizontal_wrapped(|ui|{ui.add(egui::Slider::new(&mut e.cents,-3600.0..=3600.).text("Accordatura (cent)"));ui.add(egui::Slider::new(&mut e.volume,0.0..=1.).text("Volume"));for (i,n) in ["Stereo","Mono","Karaoke"].iter().enumerate(){ui.selectable_value(&mut e.mode,i,*n);}});
 ui.horizontal_wrapped(|ui|{ui.label(format!("{:.1} BPM in uscita",e.bpm*e.speed));ui.label("Trasposizione");ui.add(egui::DragValue::new(&mut self.transpose).range(-24..=24).suffix(" semitoni"));e.semitones=self.transpose;ui.checkbox(&mut e.click,"Click");ui.add(egui::DragValue::new(&mut e.bpm).range(20.0..=360.).suffix(" BPM"));ui.checkbox(&mut self.eq,"Equalizzatore");egui::ComboBox::from_label("Tasto Play / Stop").selected_text(self.play_key.name()).show_ui(ui,|ui|{for key in [egui::Key::Space,egui::Key::Enter,egui::Key::P,egui::Key::F8]{ui.selectable_value(&mut self.play_key,key,key.name());}});});});ui.add_space(4.);});
 egui::CentralPanel::default().show(ctx,|ui|{egui::ScrollArea::vertical().show(ui,|ui|{
 ui.horizontal_wrapped(|ui|{
        let title=self.session.file.file_stem().and_then(|n|n.to_str()).unwrap_or("Apri un brano");
        let width=ui.available_width().max(1.);
        let family=egui::FontFamily::Name("Display".into());
        let full=ui.painter().layout_no_wrap(title.to_owned(),egui::FontId::new(39.,family),ui.visuals().text_color());
        let size=(39.*width/full.size().x.max(1.)).floor().clamp(18.,39.);
        ui.add(egui::Label::new(headline(title,size)).wrap());
    });ui.add_space(4.);
 let len=e.data.len().max(1) as f64;let visible=len/self.zoom;self.start=if self.follow{self.start.clamp(-visible/2.,len-visible/2.)}else{self.start.clamp(0.,(len-visible).max(0.))};let (nav,nr)=ui.allocate_exact_size(egui::vec2(ui.available_width(),24.),egui::Sense::click_and_drag());
 let at_x=|x:f32| ((x-nav.left())/nav.width().max(1.)).clamp(0.,1.) as f64*len;
 if !e.data.is_empty(){
    for event in ctx.input(|i|i.events.clone()){
        let (pos,released)=match event{
            egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed:true,..}
                if nav.contains(pos) && ctx.layer_id_at(pos)==Some(ui.layer_id())=>{
                    let anchor=at_x(pos.x);
                    let fraction=if (self.start..=self.start+visible).contains(&anchor){(anchor-self.start)/visible}else{0.5};
                    self.nav_drag=Some(OverviewDrag{origin:pos,zoom:self.zoom,anchor,fraction,dragged:false});
                    continue;
                }
            egui::Event::PointerMoved(pos)=>(pos,false),
            egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed:false,..}=>(pos,true),
            _=>continue,
        };
        if let Some(drag)=self.nav_drag.as_mut(){
            let delta=pos-drag.origin;
            drag.dragged|=delta.length_sq()>36.;
            if drag.dragged{
                let pan=delta.x as f64/nav.width().max(1.) as f64*len;
                (self.zoom,self.start)=overview_zoom(len,drag.zoom,-delta.y as f64,drag.anchor,drag.fraction,pan);
                self.follow=false;
            }else if released{
                let at=at_x(pos.x);self.a=at;self.b=at;e.select(at,at);
                if !self.follow && !(self.start..=self.start+visible).contains(&at){
                    self.start=(at-visible/2.).clamp(0.,(len-visible).max(0.));
                }
            }
        }
        if released{self.nav_drag=None;}
    }
 }
 if !ctx.input(|i|i.pointer.primary_down()){self.nav_drag=None;}
 nr.on_hover_text("Clic: cursore · Trascina in orizzontale: scorri la vista · In verticale: zoom");
 let visible=len/self.zoom;
 if self.follow && !ctx.input(|i|i.pointer.primary_down()){ self.start=follow_start(e.pos,len,visible); }
 let np=ui.painter_at(nav);np.rect_filled(nav,3.,paper);
 let w=nav.width().max(1.) as usize;
 for c in 0..w {let a=c*e.data.len()/w;let b=(c+1)*e.data.len()/w;if a<b{let peak=(a..b).step_by(((b-a)/20).max(1)).map(|i|e.sample(i)).map(|f|f[0].abs().max(f[1].abs())).fold(0.,f32::max);np.vline(nav.left()+c as f32,nav.center().y-peak*10. ..=nav.center().y+peak*10.,Stroke::new(1.,amber));}}
 let viewport=egui::Rect::from_x_y_ranges((nav.left()+(self.start/len) as f32*nav.width())..=(nav.left()+((self.start+visible)/len) as f32*nav.width()),nav.y_range());np.rect_filled(viewport,0.,amber.gamma_multiply(0.12));np.rect_stroke(viewport,0.,Stroke::new(2.,amber),egui::StrokeKind::Inside);
 if !e.data.is_empty(){
    let head=(nav.left()+nav.width()*(e.pos/len).clamp(0.,1.) as f32).clamp(nav.left(),nav.right());
    np.vline(head,nav.y_range(),Stroke::new(4.,Color32::BLACK));
    np.vline(head,nav.y_range(),Stroke::new(2.,signal()));
    np.add(egui::Shape::convex_polygon(vec![Pos2::new(head-4.,nav.top()),Pos2::new(head+4.,nav.top()),Pos2::new(head,nav.top()+6.)],signal(),Stroke::new(1.,Color32::BLACK)));
 }

 let (r,resp)=ui.allocate_exact_size(egui::vec2(ui.available_width(),(ui.available_height()*0.58).clamp(135.,390.)),egui::Sense::click_and_drag());ui.painter().rect_filled(r.translate(egui::vec2(4.,4.)),0.,Color32::BLACK);let p=ui.painter_at(r);p.rect_filled(r,0.,paper);p.rect_stroke(r,0.,Stroke::new(2.,ink),egui::StrokeKind::Inside);let x=|v:f64|r.left()+((v-self.start)/visible) as f32*r.width();
 if self.a!=self.b && (self.a>0.||self.b<len||e.region.is_some()){p.rect_filled(egui::Rect::from_min_max(Pos2::new(x(self.a.min(self.b)),r.top()),Pos2::new(x(self.a.max(self.b)),r.bottom())),0.,ui.visuals().selection.bg_fill);}
 for i in 0..=10{let frac=i as f32/10.;let time=self.start+visible*frac as f64;if !(0. ..=len).contains(&time){continue}let xx=r.left()+frac*r.width();p.vline(xx,r.y_range(),Stroke::new(0.5,ui.visuals().widgets.noninteractive.bg_stroke.color));p.text(Pos2::new(xx+3.,r.top()+2.),egui::Align2::LEFT_TOP,format!("{:.1}s",(self.start+visible*frac as f64)/e.rate),egui::FontId::monospace(10.),ui.visuals().text_color());}
 for ch in 0..2{let mid=r.top()+r.height()*(0.32+0.44*ch as f32);p.hline(r.x_range(),mid,Stroke::new(0.6,Color32::from_gray(74)));for col in 0..r.width() as usize{let from=self.start+col as f64*visible/r.width() as f64;let to=self.start+(col+1) as f64*visible/r.width() as f64;if to<=0.||from>=len{continue}let a=from.max(0.) as usize;let b=(to as usize).max(a+1).min(e.data.len());if a<b{let (lo,hi)=(a..b).step_by(((b-a)/48).max(1)).map(|i|e.sample(i)).fold((0f32,0f32),|(lo,hi),f|(lo.min(f[ch]),hi.max(f[ch])));p.vline(r.left()+col as f32,mid-hi*r.height()*0.2..=mid-lo*r.height()*0.2,Stroke::new(1.,amber));}}}
 if self.a!=self.b && (self.a>0.||self.b<len||e.region.is_some()){for (v,label) in [(self.a.min(self.b),"A"),(self.a.max(self.b),"B")]{p.vline(x(v),r.y_range(),Stroke::new(1.,amber));p.text(Pos2::new(x(v)+2.,r.bottom()-16.),egui::Align2::LEFT_TOP,label,egui::FontId::monospace(12.),amber);}}
 for (at,kind,_) in &self.session.marks{p.text(Pos2::new(x(*at),r.top()+17.),egui::Align2::LEFT_TOP,kind,egui::FontId::proportional(13.),amber);}
 if e.playing {p.vline(x(e.anchor),r.y_range(),Stroke::new(1.,amber));}p.vline(x(e.pos),r.y_range(),Stroke::new(1.5,ink));if e.data.is_empty(){p.text(r.center(),egui::Align2::CENTER_CENTER,"Trascina qui un file audio",egui::FontId::proportional(18.),ink);}
 if let Some(pt)=resp.interact_pointer_pos(){let at=(self.start+visible*((pt.x-r.left())/r.width()) as f64).clamp(0.,len);let at=if self.session.snap{self.session.marks.iter().map(|m|m.0).filter(|m|(m-at).abs()<=visible*12./r.width() as f64).min_by(|a,b|(a-at).abs().total_cmp(&(b-at).abs())).unwrap_or(at)}else{at};if resp.clicked(){self.a=at;self.b=at;e.select(at,at);}
 if resp.drag_started(){self.a=at; if let Some(origin)=ctx.input(|i|i.pointer.press_origin()){let start=(self.start+visible*((origin.x-r.left())/r.width()) as f64).clamp(0.,len);self.a=if self.session.snap{self.session.marks.iter().map(|m|m.0).filter(|m|(m-start).abs()<=visible*12./r.width() as f64).min_by(|a,b|(a-start).abs().total_cmp(&(b-start).abs())).unwrap_or(start)}else{start};}}
 if resp.dragged()||resp.drag_stopped(){self.b=at;}
 if resp.drag_stopped(){e.select(self.a,self.b);}}
 ui.horizontal_wrapped(|ui|{ui.checkbox(&mut self.session.snap,"Aggancia ai marker");ui.add(egui::Slider::new(&mut self.zoom,1.0..=64.).logarithmic(true).text("Zoom"));let mut scroll=self.start;
 let scrolling=ui.add(egui::Slider::new(&mut scroll,(if self.follow{-visible/2.}else{0.})..=(if self.follow{len-visible/2.}else{(len-visible).max(0.)})).fixed_decimals(0).text("Scorrimento"));
 if scrolling.changed() && (scrolling.dragged() || scrolling.is_pointer_button_down_on() || scrolling.has_focus() || ctx.wants_keyboard_input()){
    self.start=scroll;self.follow=false;
 }
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
    let (rect,response)=ui.allocate_exact_size(egui::vec2(44.,26.),egui::Sense::click());
    if response.clicked(){self.follow=!self.follow;}
    response.widget_info(||egui::WidgetInfo::selected(egui::WidgetType::Button,true,self.follow,"Segui cursore"));
    let painter=ui.painter_at(rect);let bg=if self.follow{signal()}else{ui.visuals().widgets.inactive.weak_bg_fill};
    let fg=if self.follow{Color32::BLACK}else{ui.visuals().strong_text_color()};
    painter.rect_filled(rect,0.,bg);painter.rect_stroke(rect,0.,Stroke::new(if response.has_focus()||response.hovered(){2.}else{1.},fg),egui::StrokeKind::Inside);
    let c=rect.center();for offset in [-11.,-5.,1.]{let x=c.x+offset;for (a,b) in [(-8.,-3.),(3.,8.)]{painter.vline(x,c.y+a..=c.y+b,Stroke::new(1.5,fg));}}
    painter.arrow(c-egui::vec2(14.,0.),egui::vec2(28.,0.),Stroke::new(2.,fg));
    response.on_hover_text("Segui cursore");
 });});
 ui.collapsing("Marker e loop salvati",|ui|{ui.horizontal_wrapped(|ui|{ui.add(egui::TextEdit::singleline(&mut self.label).hint_text("Nome o annotazione"));egui::ComboBox::from_id_salt("kind").selected_text(&self.kind).show_ui(ui,|ui|{for k in ["Beat","Misura","Sezione"]{ui.selectable_value(&mut self.kind,k.into(),k);}});if ui.button("Aggiungi marker").clicked(){self.session.marks.push((e.pos,self.kind.clone(),self.label.clone()));}if ui.button("Memorizza loop").clicked() && self.a!=self.b{self.session.loops.push((self.a.min(self.b),self.a.max(self.b),self.label.clone()));}if ui.selectable_label(e.region.is_some(),"Loop").clicked(){e.region=if e.region.is_some(){None}else if self.a!=self.b{let a=self.a.min(self.b);e.seek(a);Some((a,self.a.max(self.b)))}else{None};}});
 ui.horizontal_wrapped(|ui|{for (at,k,name) in &self.session.marks{if ui.button(format!("{k} {name} · {:.1}s",at/e.rate)).clicked(){self.a=*at;self.b=*at;e.select(*at,*at);}}for (a,b,name) in &self.session.loops{if ui.button(format!("Loop {name}")).clicked(){self.a=*a;self.b=*b;e.seek(*a);e.region=Some((*a,*b));}}});});
 if self.eq{egui::ScrollArea::horizontal().show(ui,|ui|{ui.horizontal(|ui|{for (i,g) in e.gains.iter_mut().enumerate(){ui.add(egui::Slider::new(g,-18.0..=18.).vertical().text(format!("{:.0}",20.*2f32.powf(i as f32/3.))));}});});}ui.label(&self.status);
 ui.collapsing("Registrazione, export e MIDI",|ui|{ui.horizontal_wrapped(|ui|{if ui.add_enabled(!e.data.is_empty(),egui::Button::new("Esporta WAV")).clicked(){if let Some(path)=rfd::FileDialog::new().add_filter("WAV",&["wav"]).save_file(){self.status=media::export(&e,&path).map(|_|"Esportazione completata".into()).unwrap_or_else(|s|s);}}if self.rec.is_none(){if ui.button("Registra microfono").clicked(){e.playing=false;match media::Recording::start(){Ok(rec)=>self.rec=Some(rec),Err(err)=>self.status=err}}}else if ui.button("Termina e salva registrazione").clicked(){if let Some(path)=rfd::FileDialog::new().add_filter("WAV",&["wav"]).save_file(){if !path.exists(){let recorded=self.rec.take().unwrap().finish();match media::export(&recorded,&path){Ok(())=>{e.data=recorded.data;self.tracks.load(&path,e.data.clone());e.rate=recorded.rate;e.region=None;e.seek(0.);self.session=Session{file:path,..Default::default()};self.a=0.;self.b=e.data.len() as f64;},Err(err)=>self.status=err}}else{self.status="Scegli un nuovo nome per conservare il file esistente".into();}}}});
 ui.horizontal(|ui|{if self.midi.is_some(){if ui.button("Scollega pedale MIDI").clicked(){self.midi=None;}}else{ui.menu_button("Collega pedale MIDI",|ui|{if let Ok(input)=midir::MidiInput::new("Studio"){let ports=input.ports();if ports.is_empty(){ui.label("Nessun ingresso MIDI disponibile");}for port in ports{if ui.button(input.port_name(&port).unwrap_or_default()).clicked(){let engine=self.engine.clone();match input.connect(&port,"Pedale",move|_,msg,_|{if msg.len()>=3 && ((msg[0]&0xf0==0x90 && msg[2]>0)||(msg[0]&0xf0==0xb0 && msg[2]>=64)){if let Ok(mut engine)=engine.lock(){Desk::toggle(&mut engine);}}},()){Ok(conn)=>self.midi=Some(conn),Err(err)=>self.status=err.to_string()}ui.close_menu();break;}}}});}});});});});{let mut live=self.engine.lock().unwrap();live.anchor=e.anchor;live.semitones=self.transpose;live.speed=e.speed;live.cents=e.cents;live.volume=e.volume;live.gains=e.gains;live.region=e.region;live.mode=e.mode;live.bpm=e.bpm;live.click=e.click;if e.reference!=original_note{live.reference=e.reference;}if was_playing!=e.playing{live.playing=e.playing;}if original_revision!=e.revision{live.data=e.data.clone();live.rate=e.rate;live.seek(e.pos);}}if let Some(v)=&mut self.video{if let Err(err)=v.sync(e.playing,e.speed,(e.pos/e.rate*1000.) as i64){self.status=err;self.video=None;}}if self.follow && e.playing{ctx.request_repaint();}else if e.playing||self.midi.is_some(){ctx.request_repaint_after(std::time::Duration::from_millis(30));}
}}
fn main()->eframe::Result{let mut args=std::env::args_os().skip(1);let first=args.next();let (shot,document)=if first.as_deref()==Some(std::ffi::OsStr::new("--screenshot")){(args.next().map(PathBuf::from),args.next().map(PathBuf::from))}else{(None,first.map(PathBuf::from))};let mut viewport=egui::ViewportBuilder::default().with_inner_size([1100.,630.]);if shot.is_some(){viewport=viewport.with_active(false);#[cfg(windows)]{viewport=viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);}}
 let options = eframe::NativeOptions { viewport, ..Default::default() };
 #[cfg(target_os = "macos")]
 let options = {
     let mut options = options;
     if shot.is_some() {
         options.event_loop_builder = Some(Box::new(|builder| {
             use winit::platform::macos::EventLoopBuilderExtMacOS;
             builder.with_activate_ignoring_other_apps(false);
         }));
     }
     options
 };
 eframe::run_native("Studio di trascrizione",options,Box::new(move |cc|{let light=theme_file().and_then(|p|std::fs::read_to_string(p).ok()).is_some_and(|v|v=="light");
display_fonts(&cc.egui_ctx);set_theme(&cc.egui_ctx,light);let engine=Arc::new(Mutex::new(Engine::default()));let s=audio::stream(engine.clone());let status=s.as_ref().err().cloned().unwrap_or_default();let mut desk=Desk{youtube_job:None,youtube_media:None,pending_youtube:None,follow:false,nav_drag:None,light,pending_audio:None,tracks:Default::default(),play_key:egui::Key::Space,transpose:0,video:None,midi:None,rec:None,engine,_stream:s.ok(),session:Default::default(),shot,frames:0,status,zoom:1.,start:0.,a:0.,b:0.,label:String::new(),kind:"Beat".into(),eq:false};if let Some(p)=document{let session=p.extension().is_some_and(|v|v.eq_ignore_ascii_case("xsc")||v.eq_ignore_ascii_case("json"));let opened=if session{desk.open_session(&p)}else{desk.load(p)};if let Err(err)=opened{desk.status=err;}} Ok(Box::new(desk))}))}

#[cfg(test)]
mod transport_sequence {
 use super::*;
 #[test]
 fn space_plays_stops_and_returns_to_user_cursor() {
    let mut e=Engine::default();
    e.data=Arc::new(vec![[0.;2];48000]);
    assert_eq!((e.anchor,e.pos,e.playing),(0.,0.,false));
    e.select(12000.,12000.);
    Desk::toggle(&mut e);assert_eq!((e.pos,e.playing),(12000.,true));
    for _ in 0..512 {e.next();}
    assert_eq!(e.pos,12512.);
    Desk::toggle(&mut e);assert_eq!((e.pos,e.playing),(12000.,false));
    e.next();assert_eq!(e.pos,12000.);
    Desk::toggle(&mut e);assert_eq!((e.pos,e.playing),(12000.,true));
 }
}
