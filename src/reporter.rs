use ariadne::Color;
use ariadne::Label;
use ariadne::Report;
use ariadne::ReportKind;
use ariadne::Source;

use cmake_guru_syntax::diagnostic::Diagnostic;

pub(crate) fn report_diagnostics(
    source_file_path: &str,
    source_file_content: &str,
    diagnostics: &[Diagnostic],
) -> std::io::Result<()> {
    if diagnostics.is_empty() {
        return Ok(());
    }

    let source_content = Source::from(source_file_content);
    for diagnostic in diagnostics.iter() {
        let range_start: usize = diagnostic.text_range().start().into();
        let range_end: usize = diagnostic.text_range().end().into();
        let mut report_builder =
            Report::build(ReportKind::Error, (source_file_path, range_start..range_end))
                .with_message(diagnostic.message())
                .with_label(
                    Label::new((source_file_path, range_start..range_end))
                        .with_message("unexpected")
                        .with_color(Color::Red),
                );

        if let Some(help) = diagnostic.help() {
            report_builder = report_builder.with_help(help);
        }

        report_builder.finish().print((source_file_path, &source_content))?;
    }

    Ok(())
}
