use std::{io, path::PathBuf};
fn file() -> PathBuf {
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("OpenShotter").join("folder.json")
}
pub fn folder() -> PathBuf {
    std::fs::read(file()).ok().and_then(|b| serde_json::from_slice::<PathBuf>(&b).ok())
        .filter(|p| p.is_absolute()).unwrap_or_else(|| dirs::picture_dir().or_else(dirs::home_dir).unwrap_or_else(std::env::temp_dir).join("OpenShotter"))
}
pub fn choose() -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = rfd::FileDialog::new().set_directory(folder()).pick_folder() {
        std::fs::create_dir_all(&path)?;
        let f = file();
        std::fs::create_dir_all(f.parent().ok_or_else(|| io::Error::other("Missing config directory"))?)?;
        std::fs::write(f, serde_json::to_vec(&path)?)?;
    }
    Ok(())
}
