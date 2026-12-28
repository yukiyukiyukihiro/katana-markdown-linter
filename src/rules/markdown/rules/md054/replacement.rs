use super::{Allowed, LinkStyle, ResolvedLink};
use crate::rules::markdown::inline::{is_escaped, normalize_label, InlineLink};
use crate::rules::markdown::DocumentContext;

pub(super) fn suggest(
    ctx: &DocumentContext<'_>,
    link: ResolvedLink,
    allowed: &Allowed,
) -> Option<String> {
    let source = &ctx.content()[link.range.start..link.range.end];
    if source.contains(['\n', '\r']) {
        return None;
    }
    match link.style {
        LinkStyle::Inline if allowed.autolink => url_label(ctx, link)
            .filter(|url| plain_label(url))
            .map(|url| format!("<{url}>")),
        LinkStyle::Autolink | LinkStyle::Email
            if allowed.inline && !ctx.content()[..link.range.start].ends_with('!') =>
        {
            expand_autolink(source, link.style)
        }
        LinkStyle::Full | LinkStyle::Collapsed | LinkStyle::Shortcut if allowed.inline => {
            expand_reference(ctx, link, source, allowed)
        }
        _ => None,
    }
}

fn token<'ctx, 'a>(
    ctx: &'ctx DocumentContext<'a>,
    link: ResolvedLink,
) -> Option<&'ctx InlineLink<'a>> {
    let links = ctx.inline_links();
    let index = links
        .binary_search_by_key(&link.range.start, |l| l.full_range.start)
        .ok()?;
    let token = &links[index];
    (token.full_range == link.range).then_some(token)
}

pub(super) fn url_label<'a>(ctx: &DocumentContext<'a>, link: ResolvedLink) -> Option<&'a str> {
    let token = token(ctx, link)?;
    let url = token.destination?;
    if token.kind.is_image() || token.text? != url || !is_absolute_url(url) {
        return None;
    }
    /* WHY: タイトル付きリンクを山括弧に置き換えるとタイトルが失われる。 */
    let end = token.destination_range?.end;
    let rest = &ctx.content()[end..link.range.end - 1];
    rest.strip_prefix('>')
        .unwrap_or(rest)
        .trim()
        .is_empty()
        .then_some(url)
}

fn is_absolute_url(url: &str) -> bool {
    let Some((scheme, tail)) = url.split_once(':') else {
        return false;
    };
    const SCHEME_LENGTH: std::ops::RangeInclusive<usize> = 2..=32;
    SCHEME_LENGTH.contains(&scheme.len())
        && scheme.starts_with(|ch: char| ch.is_ascii_alphabetic())
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
        && !tail.is_empty()
        && !url.contains(['<', '>'])
        && !url.chars().any(|ch| ch.is_control() || ch.is_whitespace())
}

fn plain_label(label: &str) -> bool {
    /* WHY: インライン形式で再解釈される文字参照や強調記号を自動変換しない。 */
    !label.contains(['[', ']', '\\', '`', '*', '<', '>', '~'])
        && !(label.contains('&') && label.contains(';'))
        && (label.matches('_').count() < 2 || underscores_inside_words(label))
}

fn underscores_inside_words(label: &str) -> bool {
    /* WHY: 英数字に挟まれた下線は CommonMark の強調の開始にも終了にもならない。 */
    label.match_indices('_').all(|(index, _)| {
        label[..index].ends_with(char::is_alphanumeric)
            && label[index + 1..].starts_with(char::is_alphanumeric)
    })
}

fn expand_autolink(source: &str, style: LinkStyle) -> Option<String> {
    let label = source.strip_prefix('<')?.strip_suffix('>')?;
    if !plain_label(label) || label.chars().any(char::is_whitespace) {
        return None;
    }
    let prefix = if style == LinkStyle::Email {
        "mailto:"
    } else {
        ""
    };
    let url = label.replace('(', "\\(").replace(')', "\\)");
    Some(format!("[{label}]({prefix}{url})"))
}

fn expand_reference(
    ctx: &DocumentContext<'_>,
    link: ResolvedLink,
    source: &str,
    allowed: &Allowed,
) -> Option<String> {
    let (text, label) = if link.style == LinkStyle::Shortcut {
        let label = source.strip_prefix('!').unwrap_or(source);
        (source, label.strip_prefix('[')?.strip_suffix(']')?)
    } else {
        let token = token(ctx, link)?;
        let end = token.text_range?.end + 1;
        (
            &ctx.content()[link.range.start..end],
            token.effective_label()?,
        )
    };
    let def = ctx.references().get(&normalize_label(label))?;
    if def.full_range.end > ctx.lines()[def.line].content_range.end {
        return None;
    }
    let target =
        ctx.content()[def.label_range.end + 2..def.full_range.end].trim_matches([' ', '\t']);
    if is_escaped(target, target.len()) {
        return None;
    }
    let plain = text.strip_prefix('[').and_then(|s| s.strip_suffix(']'));
    if !allowed.url_inline && allowed.autolink && plain == Some(target) && is_absolute_url(target) {
        return plain_label(target).then(|| format!("<{target}>"));
    }
    Some(format!("{text}({target})"))
}

#[cfg(test)]
mod tests;
