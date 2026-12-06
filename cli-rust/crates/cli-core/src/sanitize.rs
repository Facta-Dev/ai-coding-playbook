//! The terminal output sanitizer (`PLAYBOOK_CLI_RUST.md` Appendix D).
//!
//! Untrusted text — model output, server content, file content, filenames —
//! is sanitized **before** it reaches the terminal. The sanitizer strips:
//!
//! * CSI sequences (`ESC [ … final`),
//! * OSC sequences (`ESC ] … BEL` or `ESC ] … ESC \`),
//! * DCS / APC / PM / SOS string sequences (`ESC P|X|^|_ … ESC \`),
//! * any other `ESC` + one byte escape,
//! * C0 controls other than newline and tab,
//! * C1 controls (`U+0080`..=`U+009F`).
//!
//! Only renderer-generated sequences may reach the terminal; everything else
//! is data.

/// Strip every terminal control sequence and control character from `input`.
///
/// Newline and tab survive: they are layout, not injection. Everything else
/// that could move the cursor, change the colour, set a title or open a
/// hyperlink is removed.
#[must_use]
pub fn sanitize(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek().copied() {
                // CSI: ESC [ ... final byte in 0x40..=0x7E
                Some('[') => {
                    chars.next();
                    for ch in chars.by_ref() {
                        if ('\x40'..='\x7e').contains(&ch) {
                            break;
                        }
                    }
                }
                // OSC: ESC ] ... BEL, or ESC ] ... ESC \
                Some(']') => {
                    chars.next();
                    while let Some(ch) = chars.next() {
                        if ch == '\x07' {
                            break;
                        }
                        if ch == '\x1b' && chars.peek().copied() == Some('\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                // DCS / APC / PM / SOS: ESC P|X|^|_ ... ESC \
                Some('P' | 'X' | '^' | '_') => {
                    chars.next();
                    while let Some(ch) = chars.next() {
                        if ch == '\x1b' && chars.peek().copied() == Some('\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                // Any other two-byte escape: drop both bytes.
                Some(_) => {
                    chars.next();
                }
                // A trailing ESC with nothing after it.
                None => {}
            }
            continue;
        }

        if c == '\n' || c == '\t' {
            out.push(c);
        } else if !((c as u32) < 0x20 || (0x7f..=0x9f).contains(&(c as u32))) {
            // Keep every printable character; C0 (except \n, \t) and C1
            // controls fall through and are dropped.
            out.push(c);
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_passes_through_unchanged() {
        assert_eq!(sanitize("Hello, Ada!"), "Hello, Ada!");
    }

    #[test]
    fn a_csi_colour_sequence_is_stripped() {
        assert_eq!(sanitize("\x1b[31mred\x1b[0m"), "red");
    }

    #[test]
    fn an_osc_title_sequence_is_stripped() {
        assert_eq!(sanitize("\x1b]0;pwned\x07safe"), "safe");
    }

    #[test]
    fn an_osc_with_st_terminator_is_stripped() {
        assert_eq!(sanitize("\x1b]8;;https://evil.invalid\x1b\\link"), "link");
    }

    #[test]
    fn a_dcs_sequence_is_stripped() {
        assert_eq!(sanitize("\x1bPpayload\x1b\\after"), "after");
    }

    #[test]
    fn a_two_byte_escape_is_stripped() {
        assert_eq!(sanitize("a\x1b7b"), "ab");
    }

    #[test]
    fn c0_controls_are_dropped_but_newline_and_tab_survive() {
        assert_eq!(sanitize("a\u{0}b\nc\td"), "ab\nc\td");
    }

    #[test]
    fn c1_controls_are_dropped() {
        assert_eq!(sanitize("a\u{9b}b"), "ab");
    }

    #[test]
    fn an_escape_injection_payload_leaves_no_control_bytes() {
        let payload = "\x1b[2J\x1b[1;1H\x1b]0;stolen\x07\x1b[?1049h";
        let clean = sanitize(payload);
        assert!(clean.is_empty(), "{clean:?}");
        assert!(
            !clean
                .chars()
                .any(|c| (c as u32) < 0x20 || (0x7f..=0x9f).contains(&(c as u32)))
        );
    }

    #[test]
    fn a_truecolor_csi_sequence_is_stripped() {
        assert_eq!(sanitize("\x1b[38;2;255;0;0mtruecolor\x1b[0m"), "truecolor");
    }

    #[test]
    fn a_truncated_escape_sequence_is_dropped() {
        // A half-written sequence must not leak a bracket or an escape.
        assert_eq!(sanitize("\x1b"), "");
        assert_eq!(sanitize("\x1b["), "");
    }

    #[test]
    fn the_output_matches_the_playbook_reference_implementation() {
        // Appendix D of PLAYBOOK_CLI_RUST.md is the normative spec. These
        // are the reference outputs of that implementation, so a drift in
        // this crate fails the build instead of shipping a different
        // sanitizer than the playbook documents.
        let cases = [
            ("\x1b[31mred\x1b[0m", "red"),
            ("\x1b]0;pwned\x07safe", "safe"),
            ("\x1bPpayload\x1b\\after", "after"),
            ("a\x1b7b", "ab"),
            ("a\u{0}b\nc\td", "ab\nc\td"),
            ("a\u{9b}b", "ab"),
            ("\x1b[2J\x1b[1;1H\x1b]0;stolen\x07\x1b[?1049h", ""),
            ("\x1b[38;2;255;0;0mtruecolor\x1b[0m", "truecolor"),
            ("\x1b]8;;https://x\x1b\\link", "link"),
            ("hello", "hello"),
            ("\x1b", ""),
            ("\x1b[", ""),
            ("tab\there", "tab\there"),
        ];
        for (input, expected) in cases {
            assert_eq!(sanitize(input), expected, "{input:?}");
        }
    }
}
