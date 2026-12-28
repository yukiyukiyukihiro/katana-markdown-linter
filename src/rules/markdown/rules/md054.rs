mod replacement;
#[cfg(test)]
mod tests;

use crate::rules::markdown::document::{LinkStyle, ResolvedLink};
use crate::rules::markdown::settings::{ConfiguredRule, Evaluation, Settings};
use crate::rules::markdown::{
    DiagnosticFix, DiagnosticSeverity, DocumentContext, MarkdownDiagnostic, MarkdownRule,
    OfficialRuleMeta,
};

pub struct LinkStyleRule;

struct Allowed {
    autolink: bool,
    inline: bool,
    full: bool,
    collapsed: bool,
    shortcut: bool,
    url_inline: bool,
}

impl Allowed {
    fn read(settings: Settings<'_>) -> Result<Self, crate::Error> {
        Ok(Self {
            autolink: settings.read("autolink", true)?,
            inline: settings.read("inline", true)?,
            full: settings.read("full", true)?,
            collapsed: settings.read("collapsed", true)?,
            shortcut: settings.read("shortcut", true)?,
            url_inline: settings.read("url_inline", true)?,
        })
    }

    fn all(&self) -> bool {
        self.autolink
            && self.inline
            && self.full
            && self.collapsed
            && self.shortcut
            && self.url_inline
    }

    fn allows(&self, ctx: &DocumentContext<'_>, link: ResolvedLink) -> bool {
        match link.style {
            LinkStyle::Inline => {
                self.inline
                    && (self.url_inline
                        || !self.autolink
                        || replacement::url_label(ctx, link).is_none())
            }
            LinkStyle::Autolink | LinkStyle::Email => self.autolink,
            LinkStyle::Full => self.full,
            LinkStyle::Collapsed => self.collapsed,
            LinkStyle::Shortcut => self.shortcut,
        }
    }
}

impl ConfiguredRule for LinkStyleRule {
    const ID: &'static str = "MD054";

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation {
        let allowed = Allowed::read(settings)?;
        if allowed.all() {
            return Ok(Vec::new());
        }
        let meta = self.official_meta().expect("always Some for MD054");
        Ok(ctx
            .resolved_links()
            .iter()
            .copied()
            .filter(|link| !allowed.allows(ctx, *link))
            .map(|link| diagnostic(ctx, link, &allowed, &meta))
            .collect())
    }
}

fn diagnostic(
    ctx: &DocumentContext<'_>,
    link: ResolvedLink,
    allowed: &Allowed,
    meta: &OfficialRuleMeta,
) -> MarkdownDiagnostic {
    let range = ctx.diagnostic_range(link.range);
    let fix_info = replacement::suggest(ctx, link, allowed).map(|replacement| DiagnosticFix {
        start_line: range.start_line,
        start_column: range.start_column,
        end_line: range.end_line,
        end_column: range.end_column,
        replacement,
    });
    MarkdownDiagnostic {
        file: ctx.file_path().to_path_buf(),
        severity: DiagnosticSeverity::Warning,
        range,
        message: meta.description.to_string(),
        rule_id: meta.code.to_string(),
        official_meta: Some(meta.clone()),
        fix_info,
    }
}
