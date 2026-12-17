use std::fmt::Display;

#[allow(dead_code)]
#[derive(derive_more::Display)]
pub enum Ansi {
    #[display("\x1b[0m")]
    Reset,
    #[display("\x1b[1m")]
    Bold,
    #[display("\x1b[2m")]
    Dim,
    #[display("\x1b[3m")]
    Italic,
    #[display("\x1b[4m")]
    Underline,
    #[display("\x1b[9m")]
    Strikethrough,
    #[display("\x1b[22m")]
    NormalIntensity,
    #[display("\x1b[23m")]
    NotItalic,
    #[display("\x1b[24m")]
    NotUnderlined,
    #[display("\x1b[29m")]
    NotStrikethrough,
    #[display("\x1b[30m")]
    Black,
    #[display("\x1b[31m")]
    Red,
    #[display("\x1b[32m")]
    Green,
    #[display("\x1b[33m")]
    Yellow,
    #[display("\x1b[34m")]
    Blue,
    #[display("\x1b[35m")]
    Magenta,
    #[display("\x1b[36m")]
    Cyan,
    #[display("\x1b[37m")]
    White,
    #[display("\x1b[40m")]
    BackgroundBlack,
    #[display("\x1b[41m")]
    BackgroundRed,
    #[display("\x1b[42m")]
    BackgroundGreen,
    #[display("\x1b[43m")]
    BackgroundYellow,
    #[display("\x1b[44m")]
    BackgroundBlue,
    #[display("\x1b[45m")]
    BackgroundMagenta,
    #[display("\x1b[46m")]
    BackgroundCyan,
    #[display("\x1b[47m")]
    BackgroundWhite,
    #[display("\x1b[90m")]
    BrightBlack,
    #[display("\x1b[91m")]
    BrightRed,
    #[display("\x1b[92m")]
    BrightGreen,
    #[display("\x1b[93m")]
    BrightYellow,
    #[display("\x1b[94m")]
    BrightBlue,
    #[display("\x1b[95m")]
    BrightMagenta,
    #[display("\x1b[96m")]
    BrightCyan,
    #[display("\x1b[97m")]
    BrightWhite,
    #[display("\x1b[100m")]
    BackgroundBrightBlack,
    #[display("\x1b[101m")]
    BackgroundBrightRed,
    #[display("\x1b[102m")]
    BackgroundBrightGreen,
    #[display("\x1b[103m")]
    BackgroundBrightYellow,
    #[display("\x1b[104m")]
    BackgroundBrightBlue,
    #[display("\x1b[105m")]
    BackgroundBrightMagenta,
    #[display("\x1b[106m")]
    BackgroundBrightCyan,
    #[display("\x1b[107m")]
    BackgroundBrightWhite,
}

impl Ansi {
    pub fn bounded(self, value: impl Display) -> String {
        format!("{self}{value}{}", Self::Reset)
    }
}

pub fn ansi_to_html(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut output = String::with_capacity(line.len());
    let mut style = AnsiStyle::default();
    let mut span_open = false;
    let mut offset = 0;

    while offset < bytes.len() {
        if bytes[offset] == 0x1b && bytes.get(offset + 1) == Some(&b'[') {
            let start = offset + 2;
            if let Some(relative_end) = bytes[start..].iter().position(|byte| (0x40..=0x7e).contains(byte)) {
                let end = start + relative_end;
                if bytes[end] == b'm' {
                    if span_open {
                        output.push_str("</span>");
                        span_open = false;
                    }
                    let parameters = std::str::from_utf8(&bytes[start..end]).unwrap_or_default();
                    apply_sgr(parameters, &mut style);
                    if let Some(attributes) = style.span_attributes() {
                        output.push_str("<span style=\"");
                        output.push_str(&attributes);
                        output.push_str("\">");
                        span_open = true;
                    }
                }
                offset = end + 1;
                continue;
            }
        }

        let character = line[offset..].chars().next().expect("offset is on a UTF-8 boundary");
        push_escaped_text(&mut output, character);
        offset += character.len_utf8();
    }

    if span_open {
        output.push_str("</span>");
    }
    output
}

// ------ Supporting ------

#[derive(Default)]
pub(crate) struct AnsiStyle {
    foreground: Option<String>,
    background: Option<String>,
    bold: bool,
    dim: bool,
    italic: bool,
    underline: bool,
    strikethrough: bool,
}

impl AnsiStyle {
    pub(crate) fn span_attributes(&self) -> Option<String> {
        let mut styles = Vec::new();
        if let Some(color) = &self.foreground {
            styles.push(format!("color:{color}"));
        }
        if let Some(color) = &self.background {
            styles.push(format!("background-color:{color}"));
        }
        if self.bold {
            styles.push("font-weight:bold".to_string());
        }
        if self.dim {
            styles.push("opacity:0.7".to_string());
        }
        if self.italic {
            styles.push("font-style:italic".to_string());
        }
        if self.underline || self.strikethrough {
            let mut decorations = Vec::new();
            if self.underline {
                decorations.push("underline");
            }
            if self.strikethrough {
                decorations.push("line-through");
            }
            styles.push(format!("text-decoration:{}", decorations.join(" ")));
        }

        (!styles.is_empty()).then(|| styles.join(";"))
    }
}

const ANSI_COLORS: [&str; 16] = [
    "#000000", "#aa0000", "#00aa00", "#aa5500", "#0000aa", "#aa00aa", "#00aaaa", "#aaaaaa", "#555555", "#ff5555",
    "#55ff55", "#ffff55", "#5555ff", "#ff55ff", "#55ffff", "#ffffff",
];

fn ansi_color(index: u16) -> String {
    let index = index.min(255) as u8;
    match index {
        0..=15 => ANSI_COLORS[index as usize].to_string(),
        16..=231 => {
            let levels = [0, 95, 135, 175, 215, 255];
            let cube_index = (index - 16) as usize;
            format!(
                "#{:02x}{:02x}{:02x}",
                levels[cube_index / 36],
                levels[(cube_index / 6) % 6],
                levels[cube_index % 6]
            )
        }
        _ => {
            let gray = 8 + 10 * (index - 232);
            format!("#{gray:02x}{gray:02x}{gray:02x}")
        }
    }
}

fn extended_ansi_color(codes: &[u16], index: &mut usize) -> Option<String> {
    match *codes.get(*index + 1)? {
        5 => {
            let color = ansi_color(*codes.get(*index + 2)?);
            *index += 2;
            Some(color)
        }
        2 => {
            let red = codes.get(*index + 2)?.min(&255);
            let green = codes.get(*index + 3)?.min(&255);
            let blue = codes.get(*index + 4)?.min(&255);
            *index += 4;
            Some(format!("#{:02x}{:02x}{:02x}", *red as u8, *green as u8, *blue as u8))
        }
        _ => None,
    }
}

pub(crate) fn apply_sgr(parameters: &str, style: &mut AnsiStyle) {
    let codes: Vec<u16> = if parameters.is_empty() {
        vec![0]
    } else {
        parameters.split(';').map(|value| value.parse().unwrap_or(0)).collect()
    };
    let mut index = 0;

    while index < codes.len() {
        let code = codes[index];
        match code {
            0 => *style = AnsiStyle::default(),
            1 => style.bold = true,
            2 => style.dim = true,
            3 => style.italic = true,
            4 => style.underline = true,
            9 => style.strikethrough = true,
            22 => {
                style.bold = false;
                style.dim = false;
            }
            23 => style.italic = false,
            24 => style.underline = false,
            29 => style.strikethrough = false,
            30..=37 => style.foreground = Some(ansi_color(code - 30)),
            38 => style.foreground = extended_ansi_color(&codes, &mut index),
            39 => style.foreground = None,
            40..=47 => style.background = Some(ansi_color(code - 40)),
            48 => style.background = extended_ansi_color(&codes, &mut index),
            49 => style.background = None,
            90..=97 => style.foreground = Some(ansi_color(code - 90 + 8)),
            100..=107 => style.background = Some(ansi_color(code - 100 + 8)),
            _ => {}
        }
        index += 1;
    }
}

fn push_escaped_text(output: &mut String, character: char) {
    match character {
        '&' => output.push_str("&amp;"),
        '<' => output.push_str("&lt;"),
        '>' => output.push_str("&gt;"),
        '\r' => output.push_str("&#13;"),
        '\n' => output.push_str("&#10;"),
        '\u{1b}' => output.push_str("&#27;"),
        _ => output.push(character),
    }
}
