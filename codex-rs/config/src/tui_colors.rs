#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TuiRgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub fn parse_tui_hex_color(value: &str) -> Option<TuiRgbColor> {
    let hex = value.strip_prefix('#').unwrap_or(value);
    if hex.len() != 6 {
        return None;
    }

    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;

    Some(TuiRgbColor { r, g, b })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tui_hex_color_accepts_hash_and_bare_forms() {
        assert_eq!(
            (
                parse_tui_hex_color("#E6B450"),
                parse_tui_hex_color("d19a66")
            ),
            (
                Some(TuiRgbColor {
                    r: 0xe6,
                    g: 0xb4,
                    b: 0x50
                }),
                Some(TuiRgbColor {
                    r: 0xd1,
                    g: 0x9a,
                    b: 0x66
                })
            )
        );
    }

    #[test]
    fn parse_tui_hex_color_rejects_invalid_values() {
        assert_eq!(
            (
                parse_tui_hex_color("12345"),
                parse_tui_hex_color("#12345x"),
                parse_tui_hex_color("not-a-color")
            ),
            (None, None, None)
        );
    }
}
