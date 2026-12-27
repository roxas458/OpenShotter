use std::{io, path::PathBuf};
fn file() -> PathBuf {
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("OpenShotter").join("folder.json")
}
fn parse_folder(bytes: &[u8]) -> Option<PathBuf> {
    serde_json::from_slice::<PathBuf>(bytes).ok().filter(|p| p.is_absolute())
}
pub fn folder() -> PathBuf {
    std::fs::read(file()).ok().and_then(|b| parse_folder(&b)).unwrap_or_else(|| dirs::picture_dir().or_else(dirs::home_dir).unwrap_or_else(std::env::temp_dir).join("OpenShotter"))
}
pub fn choose() -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = rfd::FileDialog::new().set_directory(folder()).pick_folder() {
        std::fs::create_dir_all(&path)?;
        let f = file();
        std::fs::create_dir_all(f.parent().ok_or_else(|| io::Error::other("Missing config directory"))?)?;
        let tmp = f.with_extension("json.tmp");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            use std::io::Write;
            let mut out = std::fs::File::create(&tmp)?;
            out.write_all(&serde_json::to_vec(&path)?)?;
            out.sync_all()?;
            drop(out);
            std::fs::rename(&tmp, &f)?;
            Ok(())
        })();
        if result.is_err() { let _ = std::fs::remove_file(&tmp); }
        result?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rejects_invalid_json() { assert!(parse_folder(b"{").is_none()); }
    #[test] fn rejects_relative_path() { assert!(parse_folder(br#""relative/path""#).is_none()); }
    #[test] fn accepts_absolute_path() {
        let path = std::env::temp_dir();
        assert_eq!(parse_folder(&serde_json::to_vec(&path).unwrap()), Some(path));
    }
}
