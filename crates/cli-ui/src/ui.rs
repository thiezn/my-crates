use std::io::{self, IsTerminal, Write};

use crate::markdown::{MarkdownLine, MarkdownLineKind, MarkdownSpanStyle, parse_markdown};
use unicode_width::UnicodeWidthStr;

/// Writes status messages, Markdown, and rendered diagrams to the terminal.
#[derive(Clone, Debug)]
pub struct UI {
    show_pretty_colors: bool,
}

impl Default for UI {
    fn default() -> Self {
        Self {
            show_pretty_colors: io::stdout().is_terminal(),
        }
    }
}

impl UI {
    const OK_COLOR: &'static str = "\x1b[34m";
    const WARNING_COLOR: &'static str = "\x1b[33m";
    const NOTOK_COLOR: &'static str = "\x1b[31m";
    const DEBUG_COLOR: &'static str = "\x1b[36m";
    const END: &'static str = "\x1b[0m";
    const BOLD: &'static str = "\x1b[1m";
    const UNDERLINE: &'static str = "\x1b[4m";

    /// Creates a UI with explicitly selected colored output.
    pub fn new(show_pretty_colors: bool) -> Self {
        Self { show_pretty_colors }
    }

    /// Prints a message without a status indicator.
    pub fn print(&self, message: impl std::fmt::Display) {
        println!("{message}");
    }

    /// Prints an informational message.
    pub fn info(&self, message: impl std::fmt::Display) {
        self.print_message(message, Self::END, "[.]");
    }

    /// Prints a successful status message.
    pub fn ok(&self, message: impl std::fmt::Display) {
        self.print_message(message, Self::OK_COLOR, "[+]");
    }

    /// Prints a warning status message.
    pub fn warning(&self, message: impl std::fmt::Display) {
        self.print_message(message, Self::WARNING_COLOR, "[~]");
    }

    /// Prints a failure status message.
    pub fn notok(&self, message: impl std::fmt::Display) {
        self.print_message(message, Self::NOTOK_COLOR, "[-]");
    }

    /// Prints a debug message when `SPICE_DEBUG` is set to a non-empty value.
    pub fn debug(&self, message: impl std::fmt::Display) {
        if std::env::var("SPICE_DEBUG").is_ok_and(|value| !value.is_empty()) {
            self.print_message(message, Self::DEBUG_COLOR, "[*]");
        }
    }

    /// Prints a heading with an underline.
    pub fn heading(&self, message: impl std::fmt::Display) {
        let message = message.to_string();
        if self.show_pretty_colors {
            println!("{}{message}\n{}{}", Self::BOLD, Self::UNDERLINE, Self::END);
        } else {
            println!("{message}\n{}", "=".repeat(message.chars().count()));
        }
    }

    /// Renders Mermaid source as plain Unicode art and prints the result.
    pub fn diagram(&self, source: &str) {
        if let Some(diagram) = mermaid_utf8::render_plain(source, None) {
            self.print(diagram);
        }
    }

    /// Parses Markdown and prints a terminal-formatted version.
    pub fn markdown(&self, source: &str) {
        let document = parse_markdown(source);
        let mut rendered_lines = Vec::new();
        let mut index = 0;
        while index < document.lines.len() {
            if matches!(
                document.lines[index].kind,
                MarkdownLineKind::TableHeader | MarkdownLineKind::TableRow
            ) {
                let start = index;
                while index < document.lines.len()
                    && matches!(
                        document.lines[index].kind,
                        MarkdownLineKind::TableHeader | MarkdownLineKind::TableRow
                    )
                {
                    index += 1;
                }
                rendered_lines.push(self.render_markdown_table(&document.lines[start..index]));
            } else {
                rendered_lines.push(self.render_markdown_line(&document.lines[index]));
                index += 1;
            }
        }
        let rendered = rendered_lines.join("\n");
        if !rendered.is_empty() {
            self.print(rendered);
        }
    }

    fn render_markdown_table(&self, rows: &[MarkdownLine]) -> String {
        let column_count = rows.iter().map(|row| row.spans.len()).max().unwrap_or(0);
        if column_count == 0 {
            return String::new();
        }

        let mut widths = vec![0; column_count];
        for row in rows {
            for (index, cell) in row.spans.iter().enumerate() {
                widths[index] = widths[index].max(UnicodeWidthStr::width(cell.text.as_str()));
            }
        }

        let mut rendered = vec![table_border(&widths, '┌', '┬', '┐')];
        for (row_index, row) in rows.iter().enumerate() {
            let is_header = matches!(row.kind, MarkdownLineKind::TableHeader);
            let mut line = String::from("│");
            for (column, width) in widths.iter().enumerate() {
                let cell = row.spans.get(column);
                let text = cell.map_or("", |cell| cell.text.as_str());
                let style = cell.map_or(MarkdownSpanStyle::default(), |cell| cell.style);
                let style = MarkdownSpanStyle {
                    strong: style.strong || is_header,
                    ..style
                };
                line.push(' ');
                line.push_str(&self.render_markdown_span(text, style, false));
                line.push_str(&" ".repeat(width.saturating_sub(UnicodeWidthStr::width(text))));
                line.push_str(" │");
            }
            rendered.push(line);
            if row_index == 0 && is_header && rows.len() > 1 {
                rendered.push(table_border(&widths, '├', '┼', '┤'));
            }
        }
        rendered.push(table_border(&widths, '└', '┴', '┘'));
        rendered.join("\n")
    }

    fn render_markdown_line(&self, line: &MarkdownLine) -> String {
        let heading = matches!(line.kind, MarkdownLineKind::Heading { .. });
        let mut rendered = line.prefix.clone();
        for span in &line.spans {
            rendered.push_str(&self.render_markdown_span(&span.text, span.style, heading));
        }
        rendered
    }

    fn render_markdown_span(&self, text: &str, style: MarkdownSpanStyle, heading: bool) -> String {
        if !self.show_pretty_colors {
            return text.to_owned();
        }

        let mut styles = Vec::new();
        if heading || style.strong {
            styles.push("1");
        }
        if heading || style.link {
            styles.push("4");
        }
        if style.emphasis {
            styles.push("3");
        }
        if style.code {
            styles.push("36");
        }
        if style.link {
            styles.push("34");
        }
        if style.strikethrough {
            styles.push("9");
        }

        if styles.is_empty() {
            text.to_owned()
        } else {
            format!("\x1b[{}m{text}{}", styles.join(";"), Self::END)
        }
    }

    fn print_message(
        &self,
        message: impl std::fmt::Display,
        color: &'static str,
        indicator: &'static str,
    ) {
        if self.show_pretty_colors {
            println!("{color}{indicator}{} {message}", Self::END);
        } else {
            println!("{indicator} {message}");
        }
        let _ = io::stdout().flush();
    }
}

fn table_border(widths: &[usize], left: char, middle: char, right: char) -> String {
    let mut border = String::new();
    border.push(left);
    for (index, width) in widths.iter().enumerate() {
        border.push_str(&"─".repeat(width + 2));
        border.push(if index + 1 == widths.len() {
            right
        } else {
            middle
        });
    }
    border
}

#[cfg(test)]
mod tests {
    use super::UI;

    #[test]
    fn renders_markdown_tables_with_aligned_borders() {
        let ui = UI::new(false);
        let rows = crate::markdown::parse_markdown(
            "| Skill | Status |\n| --- | --- |\n| alpha | synced |\n| beta-long | kept |\n",
        );
        let rendered = ui.render_markdown_table(&rows.lines);
        assert!(rendered.contains("┌───────────┬────────┐"));
        assert!(rendered.contains("│ alpha     │ synced │"));
        assert!(rendered.contains("│ beta-long │ kept   │"));
    }
}
