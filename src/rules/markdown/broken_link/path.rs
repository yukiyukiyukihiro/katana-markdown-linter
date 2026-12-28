use percent_encoding::percent_decode_str;
use std::borrow::Cow;
use std::path::{Component, Path};

pub(super) fn local_target(destination: &str) -> Option<Cow<'_, str>> {
    /* WHY: 区切りを先に除去し、ファイル名中の %23 や %3F は文字として扱う。 */
    let path = destination.split(['#', '?']).next()?;
    if path.is_empty() || path.starts_with('/') || path.split('/').next()?.contains(':') {
        return None;
    }
    let decoded = percent_decode_str(path)
        .decode_utf8()
        .unwrap_or(Cow::Borrowed(path));
    /* WHY: デコードで絶対パスに変わる場合もローカル相対リンクの検査対象外とする。 */
    match Path::new(decoded.as_ref()).components().next()? {
        Component::Prefix(_) | Component::RootDir => None,
        _ => Some(decoded),
    }
}
