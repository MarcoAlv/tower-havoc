use sdl2::messagebox as msgbox;

pub fn call_on_collision() {
    let _ = msgbox::show_simple_message_box(msgbox::MessageBoxFlag::INFORMATION, "bound",
        "Touched a bound", None);
}
