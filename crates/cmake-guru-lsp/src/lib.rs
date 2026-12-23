pub mod lsp;

mod builtin;
mod capabilities;
mod completion;
mod document_symbols;
mod folding_ranges;
mod goto_definition;
mod hover;
mod inlay_hint;
mod notification;
mod references;
mod request;
mod text_document;

#[cfg(test)]
pub(crate) fn extract_cursor_offset(text: &str) -> Option<(String, u32)> {
    const CURSOR_MARKER: &str = "?";
    let cursor_pos = text.rfind(CURSOR_MARKER)?;
    let mut new_text = String::with_capacity(text.len() - CURSOR_MARKER.len());
    new_text.push_str(&text[..cursor_pos]);
    new_text.push_str(&text[cursor_pos + CURSOR_MARKER.len()..]);
    Some((new_text, cursor_pos as u32))
}
