use serde::{Deserialize,Serialize};
use std::{fs,io::Write,path::PathBuf,sync::Mutex};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct DeckState {
    pub projects: Vec<Project>,
    pub snippets: Vec<Snippet>,
    pub tasks: Vec<Task>,
    pub endpoints: Vec<Endpoint>,
    pub notes: String,
    pub focus: Focus,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project { pub id:String, pub name:String, pub path:String, pub favorite:bool }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snippet { pub id:String, pub title:String, pub language:String, pub code:String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Task { pub id:String, pub title:String, pub done:bool }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Endpoint { pub id:String, pub name:String, pub url:String }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Focus { pub minutes:u32, pub deadline:Option<u64>, pub completed:u32 }
impl Default for Focus { fn default()->Self { Self { minutes:25, deadline:None, completed:0 } } }
pub struct Store { path:PathBuf, lock:Mutex<()> }
impl Store {
    pub fn new(path:PathBuf)->Self { Self { path, lock:Mutex::new(()) } }
    pub fn load(&self)->Result<DeckState,String> {
        let _guard=self.lock.lock().map_err(|e|e.to_string())?;
        match fs::read(&self.path) {
            Ok(bytes)=>serde_json::from_slice(&bytes).map_err(|e|format!("Invalid local data: {e}")),
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(DeckState::default()),
            Err(e)=>Err(e.to_string()),
        }
    }
    pub fn save(&self,deck:&DeckState)->Result<(),String> {
        let _guard=self.lock.lock().map_err(|e|e.to_string())?;
        let bytes=serde_json::to_vec_pretty(deck).map_err(|e|e.to_string())?;
        if bytes.len()>5*1024*1024 { return Err("Local data exceeds 5 MiB".into()); }
        let dir=self.path.parent().ok_or("Invalid storage path")?;
        fs::create_dir_all(dir).map_err(|e|e.to_string())?;
        let mut tmp=tempfile::NamedTempFile::new_in(dir).map_err(|e|e.to_string())?;
        tmp.write_all(&bytes).map_err(|e|e.to_string())?;
        tmp.as_file().sync_all().map_err(|e|e.to_string())?;
        tmp.persist(&self.path).map_err(|e|e.to_string())?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn roundtrip_and_replace() {
        let dir=tempfile::tempdir().unwrap();
        let store=Store::new(dir.path().join("deck.json"));
        assert_eq!(store.load().unwrap().focus.minutes,25);
        let mut deck=DeckState::default(); deck.notes="first".into();
        store.save(&deck).unwrap(); deck.notes="second".into(); store.save(&deck).unwrap();
        assert_eq!(store.load().unwrap().notes,"second");
    }
    #[test] fn corrupted_store_is_not_silently_reset() {
        let dir=tempfile::tempdir().unwrap();
        let path=dir.path().join("deck.json"); fs::write(&path,b"invalid").unwrap();
        assert!(Store::new(path).load().is_err());
    }
}