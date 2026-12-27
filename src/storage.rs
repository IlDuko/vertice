use crate::model::{Design, Profile, SCHEMA, Settings};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use flate2::{Compression, read::ZlibDecoder, write::ZlibEncoder};
use serde::{Deserialize, Serialize};
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const MAX_FILE: usize = 64 * 1024 * 1024;
const MAX_SHARE: usize = 4 * 1024 * 1024;
const LIMIT: &str = "El archivo supera el límite / File exceeds the size limit";
const INVALID: &str = "Archivo dañado o incompatible / Damaged or incompatible file";

pub fn limited(path: &Path, max: usize) -> Result<Vec<u8>, String> {
    let input = File::open(path).map_err(|e| e.to_string())?;
    let info = input.metadata().map_err(|e| e.to_string())?;
    if !info.is_file() || info.len() > max as u64 {
        return Err(LIMIT.into());
    }
    read_limit(input, max)
}

fn read_limit(input: impl Read, max: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    input
        .take(max as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > max {
        return Err(LIMIT.into());
    }
    Ok(bytes)
}

#[cfg(windows)]
fn replace(from: &Path, to: &Path) -> std::io::Result<()> {
    use windows::{
        Win32::Storage::FileSystem::{
            MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
        },
        core::HSTRING,
    };
    // Los HSTRING mantienen vivas ambas rutas UTF-16 hasta completar el cambio de nombre.
    unsafe {
        MoveFileExW(
            &HSTRING::from(from.as_os_str()),
            &HSTRING::from(to.as_os_str()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    }
    .map_err(Into::into)
}
#[cfg(not(windows))]
fn replace(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::rename(from, to)
}

pub fn atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tmp = path.with_file_name(format!(".vertice-{}-{time}.tmp", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    if let Err(e) = result.and_then(|_| replace(&tmp, path)) {
        let _ = fs::remove_file(tmp);
        return Err(e.to_string());
    }
    Ok(())
}

pub fn parse(bytes: &[u8]) -> Result<Settings, String> {
    if bytes.len() > MAX_FILE {
        return Err(LIMIT.into());
    }
    let settings: Settings = serde_json::from_slice(bytes).map_err(|_| INVALID)?;
    settings.validate()?;
    Ok(settings)
}

pub fn serialized(settings: &Settings) -> Result<Vec<u8>, String> {
    let bytes = serde_json::to_vec(settings).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_FILE {
        return Err(LIMIT.into());
    }
    Ok(bytes)
}

pub struct Store {
    pub folder: PathBuf,
    pub portable: bool,
    keep_backup: bool,
}

impl Store {
    pub fn discover() -> Result<Self, String> {
        let exe = env::current_exe().map_err(|e| e.to_string())?;
        let parent = exe.parent().ok_or(INVALID)?;
        let portable = parent.join("portable.flag").is_file();
        let folder = if portable {
            parent.join("Datos")
        } else {
            PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA")?).join("Vertice")
        };
        fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        Ok(Self {
            folder,
            portable,
            keep_backup: false,
        })
    }
    pub fn load(&mut self) -> (Settings, Option<String>) {
        let path = self.folder.join("settings.json");
        let backup = self.folder.join("settings.prev.json");
        if !path.exists() && !backup.exists() {
            return (Settings::default(), None);
        }
        if let Ok(value) = limited(&path, MAX_FILE).and_then(|b| parse(&b)) {
            return (value, None);
        }
        self.keep_backup = true;
        let recovered = limited(&backup, MAX_FILE).and_then(|b| parse(&b));
        let msg = if recovered.is_ok() {
            "Configuración recuperada de la copia anterior / Recovered previous settings"
        } else {
            "Configuración dañada. Se restauraron los valores iniciales / Damaged settings. Defaults restored"
        };
        self.log(msg);
        let mut value = recovered.unwrap_or_default();
        value.prefs.active = false;
        (value, Some(msg.into()))
    }
    pub fn save(&mut self, settings: &Settings) -> Result<(), String> {
        let bytes = serialized(settings)?;
        let path = self.folder.join("settings.json");
        if path.exists() {
            if self.keep_backup {
                let time = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos();
                fs::copy(&path, self.folder.join(format!("damaged-{time}.json")))
                    .map_err(|e| e.to_string())?;
            } else {
                let previous = limited(&path, MAX_FILE)?;
                atomic(&self.folder.join("settings.prev.json"), &previous)?;
            }
        }
        atomic(&path, &bytes)?;
        self.keep_backup = false;
        Ok(())
    }
    pub fn log(&self, error: &str) {
        let path = self.folder.join("vertice.log");
        if path.metadata().is_ok_and(|m| m.len() > 512 * 1024) {
            let _ = replace(&path, &self.folder.join("vertice.prev.log"));
        }
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let _ = writeln!(f, "{now}  {error}");
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    version: u32,
    pub design: Design,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<Profile>,
}
impl Package {
    pub fn new(design: &Design, profile: Option<&Profile>) -> Self {
        Self {
            version: SCHEMA,
            design: design.clone(),
            profile: profile.cloned(),
        }
    }
    pub fn json(&self) -> Result<Vec<u8>, String> {
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        if bytes.len() > MAX_FILE {
            return Err(LIMIT.into());
        }
        Ok(bytes)
    }
    pub fn from_json(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MAX_FILE {
            return Err(LIMIT.into());
        }
        let value: Self = serde_json::from_slice(bytes).map_err(|_| INVALID)?;
        if value.version != SCHEMA
            || value
                .profile
                .as_ref()
                .is_some_and(|p| !p.valid() || p.design != value.design.id)
        {
            return Err(INVALID.into());
        }
        value.design.validate()?;
        Ok(value)
    }
    pub fn code(&self) -> Result<String, String> {
        let bytes = self.json()?;
        if bytes.len() > MAX_SHARE {
            return Err(LIMIT.into());
        }
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::fast());
        enc.write_all(&bytes).map_err(|e| e.to_string())?;
        Ok(format!(
            "VTX1-{}",
            URL_SAFE_NO_PAD.encode(enc.finish().map_err(|e| e.to_string())?)
        ))
    }
    pub fn from_code(code: &str) -> Result<Self, String> {
        let code = code.trim().strip_prefix("VTX1-").ok_or(INVALID)?;
        if code.len() > MAX_SHARE * 2 {
            return Err(LIMIT.into());
        }
        let bytes = URL_SAFE_NO_PAD.decode(code).map_err(|_| INVALID)?;
        Self::from_json(&read_limit(ZlibDecoder::new(bytes.as_slice()), MAX_SHARE)?)
    }
    pub fn install(self, settings: &mut Settings) -> Result<(), String> {
        let mut updated = settings.clone();
        let previous = updated.profile().design;
        updated.add(self.design);
        if let Some(mut p) = self.profile {
            p.design = updated.profile().design;
            updated.profile_mut().design = previous;
            updated.current = updated.profiles.len();
            updated.profiles.push(p);
        }
        serialized(&updated)?;
        *settings = updated;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interrupted_write_and_corruption_preserve_backup() {
        let dir = env::temp_dir().join(format!("vertice-recovery-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut store = Store {
            folder: dir.clone(),
            portable: true,
            keep_backup: false,
        };
        let mut s = Settings::default();
        s.profile_mut().x = 70;
        store.save(&s).unwrap();
        s.profile_mut().x = 151;
        store.save(&s).unwrap();
        fs::write(dir.join(".unfinished.tmp"), b"{").unwrap();
        assert_eq!(store.load().0, s);
        fs::write(dir.join("settings.json"), b"bad").unwrap();
        let (restored, message) = store.load();
        assert!(message.is_some());
        assert_eq!(restored.profile().x, 70);
        store.save(&restored).unwrap();
        assert_eq!(store.load().0, restored);
        assert_eq!(
            parse(&fs::read(dir.join("settings.prev.json")).unwrap()).unwrap(),
            restored
        );
        assert!(
            fs::read_dir(&dir)
                .unwrap()
                .flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("damaged-"))
        );
        fs::write(dir.join("settings.json"), b"oops").unwrap();
        fs::write(dir.join("settings.prev.json"), b"oops").unwrap();
        assert_eq!(store.load().0, Settings::default());
        fs::remove_dir_all(&dir).unwrap();
    }
}
