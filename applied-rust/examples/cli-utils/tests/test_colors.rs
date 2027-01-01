use cli_utils::colors::{ColorString, Color};

#[test]
fn test_red_coloring() {
    let mut color_string = ColorString {
        color: Color::Red,
        string: "Red".to_string(),
        colorized: "".to_string(),
    };
    color_string.paint();
    assert_eq!(color_string.colorized, "\x1b[31mRed\x1b[0m");
}

#[test]
fn green_preserves_original_text() {
    let mut msg = ColorString::new(
        Color::Green,
        "Ready"
    );

    assert!(msg.colorized.is_empty());

    msg.paint();

    assert_eq!(
        msg.colorized,
        "\x1b[32mReady\x1b[0m"
    );

    assert_eq!(msg.string, "Ready");
}

#[test]
fn blue_preserves_unicode() {
    let mut msg = ColorString::new(
        Color::Blue,
        "5 µL"
    );

    msg.paint();

    assert_eq!(
        msg.colorized,
        "\x1b[34m5 µL\x1b[0m"
    );
}

#[test]
fn bold_wraps_empty_text() {
    let mut msg = ColorString::new(
        Color::Bold,
        ""
    );

    msg.paint();

    assert_eq!(
        msg.colorized,
        "\x1b[1m\x1b[0m"
    );
}

#[test]
fn reset_preserves_the_selected_color() {
    let mut msg = ColorString::new(
        Color::Red,
        "Stop"
    );

    msg.paint();

    msg.reset();

    assert_eq!(
        msg.colorized,
        "\x1b[0mStop\x1b[0m"
    );

    assert_eq!(msg.color, Color::Red);

    msg.paint();

    assert_eq!(
        msg.colorized,
        "\x1b[31mStop\x1b[0m"
    );
}

#[test]
fn repaint_replaces_the_previous_style() {
    let mut msg = ColorString::new(
        Color::Red,
        "Sample"
    );

    msg.paint();

    let before = msg.colorized.clone();

    msg.color = Color::Blue;

    msg.paint();

    assert_ne!(msg.colorized, before);

    assert_eq!(
        msg.colorized,
        "\x1b[34mSample\x1b[0m"
    );
}