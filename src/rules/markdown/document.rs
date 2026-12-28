mod context;
mod fences;
mod headings;
mod lines;
mod links;
mod position;
mod protection;
mod syntax;
mod tables;
mod types;

pub(crate) use syntax::MarkdownSemanticSignature;

pub(super) use fences::fence_line_marker;
pub(in crate::rules::markdown) use headings::{atx_prefix, parse_heading};
pub use types::{
    BlockRange, DocumentContext, FenceKind, Heading, LineInfo, Link, SourceRange, TableBlock,
    TableCell, TableRow,
};
pub(in crate::rules::markdown) use types::{LinkStyle, ParsedEmphasisSpan, ResolvedLink};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod boundaries;
