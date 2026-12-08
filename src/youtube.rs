use std::{
    fs::{self, File},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};
use tempfile::TempDir;

pub fn clipboard_url() -> Result<String, String> {
    let text = arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.get_text())
        .map_err(|_| "Gli appunti non contengono testo. Copia un link YouTube.".to_owned())?;
    video_url(&text)
}

fn video_url(text: &str) -> Result<String, String> {
    let invalid = || "Copia il link di un video YouTube e premi Incolla link YouTube.".to_owned();
    let url = url::Url::parse(text.trim()).map_err(|_| invalid())?;
    if !matches!(url.scheme(), "https" | "http") || !url.username().is_empty() || url.password().is_some() {
        return Err(invalid());
    }
    let segments: Vec<_> = url.path_segments().ok_or_else(invalid)?.collect();
    let id = match url.host_str().unwrap_or_default() {
        "youtu.be" if segments.len() == 1 => Some(segments[0].to_owned()),
        "youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com" => {
            match segments.as_slice() {
                ["watch"] => url.query_pairs().find(|(key, _)| key == "v").map(|(_, value)| value.into_owned()),
                ["shorts" | "embed" | "live", id] => Some((*id).to_owned()),
                _ => None,
            }
        }
        _ => None,
    }.ok_or_else(invalid)?;
    if id.len() != 11 || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-') {
        return Err(invalid());
    }
    Ok(format!("https://www.youtube.com/watch?v={id}"))
}

pub struct Download {
    child: Option<Child>,
    pub folder: TempDir,
}

impl Download {
    pub fn start(url: &str) -> Result<Self, String> {
        let run = || -> std::io::Result<Self> {
            let folder = tempfile::Builder::new().prefix("Studio-youtube-").tempdir()?;
            let tools = std::env::current_exe()?.parent().unwrap().join("tools");
            let bundled = tools.join("yt-dlp.exe");
            let executable = if bundled.is_file() { bundled } else { PathBuf::from("yt-dlp.exe") };
            let bundled_node = tools.join("node.exe");
            let runtime = if bundled_node.is_file() { format!("node:{}", bundled_node.display()) } else { "node".into() };
            let child = Command::new(executable)
                .creation_flags(0x08000000)
                .args([
                    "--ignore-config", "--no-plugin-dirs", "--no-playlist", "--no-cache-dir",
                    "--no-progress", "--no-simulate", "--windows-filenames", "--encoding", "utf-8",
                    "--socket-timeout", "30", "--retries", "3", "--match-filters", "!is_live",
                    "--js-runtimes", &runtime, "-f", "bestaudio[ext=m4a]/bestaudio",
                    "--print", "after_move:filepath", "-P",
                ])
                .arg(folder.path())
                .args(["-o", "%(title).150s [%(id)s].%(ext)s", "--", url])
                .stdin(Stdio::null())
                .stdout(File::create(folder.path().join("output.txt"))?)
                .stderr(File::create(folder.path().join("error.txt"))?)
                .spawn()?;
            Ok(Self { child: Some(child), folder })
        };
        run().map_err(|e| format!("Importazione YouTube non avviata: {e}. Controlla tools/yt-dlp.exe."))
    }

    pub fn poll(&mut self) -> Option<Result<PathBuf, String>> {
        let status = match self.child.as_mut()?.try_wait() {
            Ok(None) => return None,
            Ok(Some(status)) => status,
            Err(error) => return Some(Err(error.to_string())),
        };
        self.child = None;
        if !status.success() {
            let log = fs::read_to_string(self.folder.path().join("error.txt")).unwrap_or_default();
            let detail = log.lines().rev().find(|line| line.starts_with("ERROR:")).unwrap_or("Video non disponibile o connessione interrotta.");
            return Some(Err(format!("YouTube: {detail}")));
        }
        Some(downloaded_file(self.folder.path()))
    }
}

fn downloaded_file(folder: &Path) -> Result<PathBuf, String> {
    let output = fs::read_to_string(folder.join("output.txt")).map_err(|e| e.to_string())?;
    let path = PathBuf::from(output.trim());
    let canonical = path.canonicalize().map_err(|_| "YouTube: nessun audio scaricato. Controlla che il video sia disponibile e non sia una diretta.".to_owned())?;
    let root = folder.canonicalize().map_err(|e| e.to_string())?;
    if canonical.parent() != Some(root.as_path()) || !canonical.is_file() {
        return Err("YouTube: file audio non valido.".into());
    }
    Ok(path)
}

impl Drop for Download {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_video_links_and_removes_playlist_parameters() {
        for value in [
            " https://youtu.be/BaW_jenozKc?t=3 \n",
            "https://www.youtube.com/watch?v=BaW_jenozKc&list=PLabc&index=2",
            "https://music.youtube.com/watch?v=BaW_jenozKc",
            "https://m.youtube.com/shorts/BaW_jenozKc",
            "https://youtube.com/embed/BaW_jenozKc",
        ] {
            assert_eq!(video_url(value).unwrap(), "https://www.youtube.com/watch?v=BaW_jenozKc");
        }
        for value in ["", "hello", "https://youtube.com.evil.example/watch?v=BaW_jenozKc", "https://youtube.com/playlist?list=PLabc", "https://youtu.be/invalid", "file:///BaW_jenozKc", "https://youtube.com/watch?v=BaW_jenozKc\n--exec"] {
            assert!(video_url(value).is_err(), "{value}");
        }
    }

    #[test]
    fn download_result_stays_in_temporary_folder() {
        let folder = tempfile::tempdir().unwrap();
        let audio = folder.path().join("song.m4a");
        fs::write(&audio, b"audio").unwrap();
        fs::write(folder.path().join("output.txt"), audio.to_str().unwrap()).unwrap();
        assert_eq!(downloaded_file(folder.path()).unwrap(), audio);
        let outside = tempfile::NamedTempFile::new().unwrap();
        fs::write(folder.path().join("output.txt"), outside.path().to_str().unwrap()).unwrap();
        assert!(downloaded_file(folder.path()).is_err());
    }
}
