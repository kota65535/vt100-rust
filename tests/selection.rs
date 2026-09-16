#[test]
fn selection_survives_the_screen_being_cleared() {
    let mut parser = vt100::Parser::new(5, 20, 100);
    parser.process(b"hello world\r\nsecond line\r\n");
    parser.screen_mut().set_selection(0, 0, 0, 4);
    assert_eq!(parser.screen().selected_text().as_deref(), Some("hello"));

    // A program clearing the screen erases every cell the selection covers. The selection is held
    // by the screen rather than by the cells, so the two have to stay in step through this.
    parser.process(b"\x1b[2J\x1b[H");
    parser.screen_mut().update_selection(1, 3);

    // The cells are empty now, so the selection covers nothing but the break between the two rows
    assert_eq!(parser.screen().selected_text().as_deref(), Some("\n"));

    parser.screen_mut().clear_selection();
    assert_eq!(parser.screen().selected_text(), None);
}
