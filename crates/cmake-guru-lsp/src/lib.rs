pub mod lsp;

mod capabilities;
mod document_symbols;
mod folding_ranges;
mod notification;
mod request;
mod text_document;

use cmake_guru_syntax::syntax_kind::SourceLoc;

pub(crate) fn source_loc_to_lsp_range(loc: SourceLoc) -> lsp_types::Range {
    let lsp_start_pos = lsp_types::Position::new(loc.start().line(), loc.start().column());
    let lsp_end_pos = lsp_types::Position::new(loc.end().line(), loc.end().column());
    lsp_types::Range::new(lsp_start_pos, lsp_end_pos)
}
