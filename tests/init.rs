#[test]
fn init() {
    let parser = vt100::Parser::default();
    assert_eq!(parser.screen().size(), (24, 80));
    assert_eq!(parser.screen().cursor_position(), (0, 0));

    let cell = parser.screen().cell(0, 0);
    assert_eq!(cell.unwrap().contents(), "");
    let cell = parser.screen().cell(23, 79);
    assert_eq!(cell.unwrap().contents(), "");
    let cell = parser.screen().cell(24, 0);
    assert!(cell.is_none());
    let cell = parser.screen().cell(0, 80);
    assert!(cell.is_none());

    assert_eq!(parser.screen().contents(), "");
    assert_eq!(
        parser.screen().contents_formatted(),
        b"\x1b[?25h\x1b[m\x1b[H\x1b[J"
    );

    assert!(!parser.screen().application_keypad());
    assert!(!parser.screen().application_cursor());
    assert!(!parser.screen().hide_cursor());
    assert!(!parser.screen().bracketed_paste());
    assert_eq!(
        parser.screen().mouse_protocol_mode(),
        vt100::MouseProtocolMode::None
    );
    assert_eq!(
        parser.screen().mouse_protocol_encoding(),
        vt100::MouseProtocolEncoding::Default
    );
}

#[test]
fn zero_size() {
    // a 0x0 pty is clamped to 1x1 rather than panicking on the grid's
    // `rows - 1` / `cols - 1` arithmetic
    let mut parser = vt100::Parser::new(0, 0, 0);
    assert_eq!(parser.screen().size(), (1, 1));
    parser.process(b"foo\r\nbar\x1b[H\x1b[2J");
    parser.screen_mut().set_size(0, 0);
    assert_eq!(parser.screen().size(), (1, 1));
    parser.process(b"baz");
}

#[test]
fn one_row_wrap() {
    // wrapping on a one row grid scrolls the drawn row straight into the
    // scrollback
    let mut parser = vt100::Parser::new(1, 4, 0);
    parser.process(b"abcdef");
    assert_eq!(parser.screen().contents(), "ef");
}
