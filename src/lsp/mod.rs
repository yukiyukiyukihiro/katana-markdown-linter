mod document;
mod protocol;
mod range;
mod server;

use std::path::PathBuf;
use url::Url;

pub struct LspServerRunner;

impl LspServerRunner {
    pub fn run_stdio() -> Result<(), String> {
        server::LspServerRunner::run_stdio()
    }
}

pub(crate) struct LspUri;

impl LspUri {
    pub(crate) fn path(uri: &str) -> PathBuf {
        let local = Url::parse(uri).ok().filter(|url| url.scheme() == "file");
        if let Some(path) = local.as_ref().and_then(|url| url.to_file_path().ok()) {
            return path;
        }
        /* WHY: ドライブのない絶対パスも Windows のエディタから渡される。 */
        let raw = local
            .as_ref()
            .filter(|url| url.host_str().is_none())
            .map_or(uri, Url::path);
        PathBuf::from(
            percent_encoding::percent_decode_str(raw)
                .decode_utf8_lossy()
                .as_ref(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uri_path_parsing() {
        assert_eq!(
            LspUri::path("file:///home/user/doc.md"),
            PathBuf::from("/home/user/doc.md")
        );

        assert_eq!(
            LspUri::path("file://localhost/home/user/doc.md"),
            PathBuf::from("/home/user/doc.md")
        );

        assert_eq!(
            LspUri::path("file:///home/user/my%20doc.md"),
            PathBuf::from("/home/user/my doc.md")
        );

        assert_eq!(
            LspUri::path("file:///home/a%2520b.md?query#section"),
            PathBuf::from("/home/a%20b.md")
        );
        #[cfg(unix)]
        assert_eq!(
            LspUri::path("file://server/shared/notes.md"),
            PathBuf::from("file://server/shared/notes.md")
        );
    }

    #[test]
    fn drive_letter_is_platform_specific() {
        let win_uri = "file:///C:/path/to/file.md";
        let win_path = LspUri::path(win_uri);

        #[cfg(windows)]
        assert_eq!(win_path, PathBuf::from("C:/path/to/file.md"));

        #[cfg(not(windows))]
        assert_eq!(win_path, PathBuf::from("/C:/path/to/file.md"));
    }
}
