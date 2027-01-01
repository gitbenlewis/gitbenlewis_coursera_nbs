use cli_utils::{
    config::LogLevel,
    messages::Message,
};

#[test]
fn rejected_update_preserves_text() {
    let mut msg = Message::new(
        LogLevel::Info,
        "Ready"
    ).unwrap();

    assert!(msg.set_text(" \t\n").is_err());

    assert_eq!(msg.text(), "Ready");
}