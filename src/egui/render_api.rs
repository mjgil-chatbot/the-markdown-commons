use super::render::{render_markdown_with_options, MarkdownRenderOptions};
use super::MarkdownCache;
use egui_extras::syntax_highlighting::{self, CodeTheme};

/// Render markdown content into an egui UI.
///
/// This is a convenience wrapper around [`render_markdown_with_options`] with
/// default rendering options.
///
/// - `ui`: the egui UI to render into
/// - `cache`: a reusable cache to avoid re-parsing the same content
/// - `content`: the markdown text to render
/// - `id_salt`: a unique ID for this render instance (used for egui state)
///
/// # Example
///
/// ```
/// use egui::Ui;
/// use tmc::egui::{render_markdown, MarkdownCache};
///
/// fn render_markdown_content(ui: &mut Ui, cache: &mut MarkdownCache, text: &str) {
///     render_markdown(ui, cache, text, "my-content");
/// }
/// ```
pub fn render_markdown(ui: &mut egui::Ui, cache: &mut MarkdownCache, content: &str, id_salt: &str) {
    render_markdown_with_options(
        ui,
        cache,
        content,
        id_salt,
        &MarkdownRenderOptions::default(),
    );
}

/// Render the visible portion of a code block as wrapped lines.
/// The caller owns the block boundary and can keep its copy control stable
/// while laying out different portions of the same block.
pub fn render_wrapped_code(ui: &mut egui::Ui, language: &str, code: &str) {
    let theme = CodeTheme::from_style(ui.style());
    for line in code.split('\n') {
        let highlighted =
            syntax_highlighting::highlight(ui.ctx(), ui.style(), &theme, line, language);
        ui.add(egui::Label::new(highlighted).wrap_mode(egui::TextWrapMode::Wrap));
    }
}
