use freya::prelude::*;

fn main() {
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(counter)
                .with_title("Freya Counter")
                .with_size(360., 240.),
        ),
    );
}

fn counter() -> impl IntoElement {
    use_init_theme(light_theme);
    let mut count = use_state(|| 0_i64);

    let on_decrement = move |_: Event<PressEventData>| *count.write() -= 1;
    let on_increment = move |_: Event<PressEventData>| *count.write() += 1;
    let on_reset = move |_: Event<PressEventData>| count.set_if_modified(0);

    let caption = format!("Count: {}", count.read());

    rect()
        .expanded()
        .center()
        .vertical()
        .spacing(16.)
        .theme_background()
        .child(label().theme_color().title().text(caption))
        .child(
            rect()
                .horizontal()
                .spacing(8.)
                .child(Button::new().on_press(on_decrement).child("Subtract"))
                .child(Button::new().on_press(on_reset).child("Reset"))
                .child(Button::new().filled().on_press(on_increment).child("Add")),
        )
}
