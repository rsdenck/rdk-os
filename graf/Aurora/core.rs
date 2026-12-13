use std::{fs,env,path::PathBuf,time::Instant,sync::Mutex};
use std::os::raw::c_char;
use std::ffi::{CString,CStr};

static LAST:Mutex<Option<(u64,u64,u64,Instant)>>=Mutex::new(None);
fn metrics()->Option<String>{
 let stat=fs::read_to_string("/proc/stat").ok()?;
 let cpu:Vec<u64>=stat.lines().next()?.split_whitespace().skip(1).take(8).filter_map(|x|x.parse().ok()).collect();
 let total=cpu.iter().sum::<u64>();
 let idle=cpu.get(3)?+cpu.get(4)?;
 let mem=fs::read_to_string("/proc/meminfo").ok()?;
 let value=|key:&str|mem.lines().find(|s|s.starts_with(key))?.split_whitespace().nth(1)?.parse::<f64>().ok();
 let ram=100.0*(1.0-value("MemAvailable:")?/value("MemTotal:")?);
 let rx=fs::read_to_string("/proc/net/dev").ok()?.lines().filter_map(|s|{
 let (name,data)=s.split_once(':')?;
 if name.trim()=="lo"{return None}
 data.split_whitespace().next()?.parse::<u64>().ok()
 }).sum::<u64>();
 let now=Instant::now();
 let previous=LAST.lock().ok()?.replace((total,idle,rx,now));
 let (c,r)=match previous{
 Some((t,i,b,when)) if total>t=>{
 let usage=100.0*(1.0-idle.saturating_sub(i) as f64/(total-t) as f64);
 let rate=rx.saturating_sub(b) as f64/1024.0/now.duration_since(when).as_secs_f64().max(0.001);
 (format!("{:.1}%",usage.clamp(0.0,100.0)),format!("{:.1} KiB/s",rate))
 },
 _=>("…".into(),"…".into())};
 Some(format!("{}|{:.1}%|{}",c,ram,r))
}
fn path()->Option<PathBuf>{Some(PathBuf::from(env::var_os("HOME")?).join(".local/share/rdk-aurora/despesas.csv"))}
fn valid(s:&str)->bool{s.split(';').count()==4&&s.split(';').all(|v|v.parse::<f64>().map_or(false,|x|(0.0..=9999999.0).contains(&x)))}
fn save(s:&str)->Option<()>{
 if !valid(s){return None}
 let p=path()?;
 fs::create_dir_all(p.parent()?).ok()?;
 let tmp=p.with_extension(format!("{}.tmp",std::process::id()));
 use std::io::Write;
 let mut file=fs::OpenOptions::new().write(true).create_new(true).open(&tmp).ok()?;
 file.write_all(s.as_bytes()).ok()?;
 file.sync_all().ok()?;
 fs::rename(tmp,p).ok()
}
#[no_mangle]
pub unsafe extern "C" fn aurora(op:i32,arg:*const c_char)->*mut c_char{
 let result=match op{
 0=>metrics().unwrap_or_else(||":|:|:".into()),
 1=>path().and_then(|p|fs::read_to_string(p).ok()).filter(|s|valid(s)).unwrap_or_default(),
 2 if !arg.is_null()=>if save(CStr::from_ptr(arg).to_str().unwrap_or("")).is_some(){"ok".into()}else{String::new()},
 _=>String::new()};
 CString::new(result).unwrap_or_default().into_raw()
}
#[no_mangle]
pub unsafe extern "C" fn aurora_free(s:*mut c_char){if !s.is_null(){drop(CString::from_raw(s))}}
#[test] fn values(){assert!(valid("1;2.3;0;4"));assert!(!valid("1;2;NaN;4"));assert!(!valid("1;2"))}
