use serde::Serialize;
use std::{path::{Path,PathBuf},process::{Command,Stdio},time::{Duration,Instant}};
use sysinfo::{System,Disks,Networks};
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct Snapshot {
    cpu:f32, memory_used:u64, memory_total:u64, swap_used:u64, swap_total:u64,
    hostname:String, os:String, uptime:u64, cores:usize, processes:Vec<ProcessRow>,
    disks:Vec<DiskRow>, network:Vec<NetworkRow>,
}
#[derive(Serialize)]
struct ProcessRow { pid:u32, name:String, cpu:f32, memory:u64 }
#[derive(Serialize)]
struct DiskRow { name:String, mount:String, total:u64, available:u64 }
#[derive(Serialize)]
struct NetworkRow { name:String, received:u64, transmitted:u64 }
pub struct Monitor { sys:System, disks:Disks, networks:Networks }
impl Monitor {
    pub fn new()->Self { Self { sys:System::new_all(),disks:Disks::new_with_refreshed_list(),networks:Networks::new_with_refreshed_list() } }
    pub fn sample(&mut self)->Snapshot {
        self.sys.refresh_all();
        // Rebuild lists to capture newly mounted volumes and active interfaces.
        self.disks=Disks::new_with_refreshed_list();
        self.networks=Networks::new_with_refreshed_list();
        let mut processes:Vec<_>=self.sys.processes().iter().map(|(pid,p)| ProcessRow {
            pid:pid.as_u32(),name:p.name().to_string_lossy().into_owned(),cpu:p.cpu_usage(),memory:p.memory()
        }).collect();
        processes.sort_by(|a,b|b.cpu.total_cmp(&a.cpu)); processes.truncate(40);
        Snapshot { cpu:self.sys.global_cpu_usage(), memory_used:self.sys.used_memory(),
            memory_total:self.sys.total_memory(),swap_used:self.sys.used_swap(),swap_total:self.sys.total_swap(),
            hostname:System::host_name().unwrap_or_default(),os:System::long_os_version().unwrap_or_default(),
            uptime:System::uptime(),cores:self.sys.cpus().len(),processes,
            disks:self.disks.iter().map(|d|DiskRow { name:d.name().to_string_lossy().into_owned(),mount:d.mount_point().display().to_string(),total:d.total_space(),available:d.available_space() }).collect(),
            network:self.networks.iter().map(|(name,n)|NetworkRow {name:name.clone(),received:n.total_received(),transmitted:n.total_transmitted()}).collect() }
    }
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct ProjectInfo { is_git:bool, branch:String, changes:Vec<String>, entries:Vec<Entry>, error:Option<String> }
#[derive(Serialize)]
struct Entry { name:String, directory:bool }
fn directory(path:&str)->Result<PathBuf,String> {
    let p=Path::new(path).canonicalize().map_err(|e|e.to_string())?;
    if !p.is_dir() {return Err("Select a directory".into());} Ok(p)
}
fn git(path:&Path,args:&[&str])->Result<String,String> {
    // No shell interpolation, external diff, hooks or fsmonitor.
    let child=Command::new("/usr/bin/git").arg("-c").arg("core.fsmonitor=false")
        .arg("-c").arg("core.hooksPath=/dev/null").args(args).current_dir(path)
        .env("GIT_OPTIONAL_LOCKS","0").env("GIT_TERMINAL_PROMPT","0")
        .stdin(Stdio::null()).output().map_err(|e|e.to_string())?;
    if !child.status.success() {return Err(String::from_utf8_lossy(&child.stderr).trim().to_string());}
    Ok(String::from_utf8_lossy(&child.stdout).trim().to_string())
}
#[tauri::command]
pub async fn inspect_project(path:String)->Result<ProjectInfo,String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path=directory(&path)?;
        let mut entries=Vec::new();
        for entry in std::fs::read_dir(&path).map_err(|e|e.to_string())?.take(500) {
            let entry=entry.map_err(|e|e.to_string())?;
            entries.push(Entry{name:entry.file_name().to_string_lossy().into_owned(),directory:entry.file_type().map_err(|e|e.to_string())?.is_dir()});
        }
        entries.sort_by(|a,b|b.directory.cmp(&a.directory).then(a.name.cmp(&b.name)));
        let is_git=git(&path,&["rev-parse","--is-inside-work-tree"]).is_ok_and(|v|v=="true");
        let mut error=None;
        let branch=if is_git {git(&path,&["rev-parse","--abbrev-ref","HEAD"]).unwrap_or_else(|_|"unborn".into())}else{String::new()};
        let changes=if is_git {match git(&path,&["status","--porcelain=v1","--untracked-files=normal"]) {
            Ok(out)=>out.lines().take(200).map(str::to_owned).collect(),
            Err(e)=>{error=Some(e);Vec::new()}
        }}else{Vec::new()};
        Ok(ProjectInfo{is_git,branch,changes,entries,error})
    }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn open_project(path:String, target:String)->Result<(),String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path=directory(&path)?;
        let mut cmd=Command::new("/usr/bin/open");
        match target.as_str() {"finder"=>{},"terminal"=>{cmd.args(["-a","Terminal"]);},"code"=>{cmd.args(["-a","Visual Studio Code"]);},_=>return Err("Unknown destination".into())}
        let out=cmd.arg(path).output().map_err(|e|e.to_string())?;
        if out.status.success(){Ok(())}else{Err(String::from_utf8_lossy(&out.stderr).into_owned())}
    }).await.map_err(|e|e.to_string())?
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct Probe { status:Option<u16>, latency_ms:u64, error:Option<String> }
#[tauri::command]
pub async fn probe_endpoint(url:String)->Result<Probe,String> {
    let url=reqwest::Url::parse(&url).map_err(|e|e.to_string())?;
    if !matches!(url.scheme(),"http"|"https") || url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() {return Err("Use an HTTP(S) URL without credentials".into());}
    let client=reqwest::Client::builder().timeout(Duration::from_secs(8)).redirect(reqwest::redirect::Policy::none()).build().map_err(|e|e.to_string())?;
    let start=Instant::now();
    let result=client.get(url).send().await;
    let latency_ms=start.elapsed().as_millis() as u64;
    Ok(match result {Ok(r)=>Probe{status:Some(r.status().as_u16()),latency_ms,error:None},Err(e)=>Probe{status:None,latency_ms,error:Some(e.without_url().to_string())}})
}
