use crate::utils::ansi::{AnsiStyle, apply_sgr};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

/// Renders a line containing ANSI SGR sequences as styled, escaped text.
#[component]
pub async fn ansi(cx: &Cx, #[into] text: &str) -> Result<impl View> {
    let segments = ansi_segments(text);

    Ok(view! {
        for (style, text) in segments {
            if let Some(style) = style {
                <span style=(style)>(text)</span>
            } else {
                (text)
            }
        }
    })
}

fn ansi_segments(line: &str) -> Vec<(Option<String>, String)> {
    let bytes = line.as_bytes();
    let mut segments = Vec::new();
    let mut style = AnsiStyle::default();
    let mut text = String::new();
    let mut offset = 0;

    while offset < bytes.len() {
        if bytes[offset] == 0x1b && bytes.get(offset + 1) == Some(&b'[') {
            let start = offset + 2;
            if let Some(relative_end) = bytes[start..].iter().position(|byte| (0x40..=0x7e).contains(byte)) {
                let end = start + relative_end;
                if bytes[end] == b'm' {
                    push_segment(&mut segments, &mut text, &style);
                    let parameters = std::str::from_utf8(&bytes[start..end]).unwrap_or_default();
                    apply_sgr(parameters, &mut style);
                }
                offset = end + 1;
                continue;
            }
        }

        let character = line[offset..].chars().next().expect("offset is on a UTF-8 boundary");
        text.push(character);
        offset += character.len_utf8();
    }

    push_segment(&mut segments, &mut text, &style);
    segments
}

fn push_segment(segments: &mut Vec<(Option<String>, String)>, text: &mut String, style: &AnsiStyle) {
    if !text.is_empty() {
        segments.push((style.span_attributes(), std::mem::take(text)));
    }
}

#[cfg(test)]
mod tests {
    use super::{ansi, ansi_segments};
    use topcoat::view::ViewExt;
    use topcoat::{context::Cx, view::view};

    #[tokio::test]
    async fn ansi_line_renders_styled_and_escaped_text() {
        let cx = &Cx::new();
        let html = view! { ansi(text: "\x1b[31m<unsafe>&\x1b[0m") }.single().await.unwrap().render(cx);

        assert_eq!(html, r#"<span style="color:#aa0000">&lt;unsafe&gt;&amp;</span>"#);
    }

    #[test]
    fn ansi_segments_preserve_styles_and_reset_them() {
        let segments = ansi_segments("normal \x1b[1;31merror\x1b[0m done");

        assert_eq!(segments.len(), 3);
        assert_eq!(segments[0], (None, "normal ".to_string()));
        assert_eq!(segments[1], (Some("color:#aa0000;font-weight:bold".to_string()), "error".to_string()));
        assert_eq!(segments[2], (None, " done".to_string()));
    }

    #[test]
    fn ansi_segments_support_extended_colors() {
        let segments = ansi_segments("\x1b[38;2;12;34;56mcolor");
        assert_eq!(segments[0], (Some("color:#0c2238".to_string()), "color".to_string()));
    }

    #[test]
    fn ansi_segments_ignore_control_sequences_and_keep_utf8_text() {
        let segments = ansi_segments("é\x1b[2J<&");
        assert_eq!(segments, vec![(None, "é<&".to_string())]);
    }
}
