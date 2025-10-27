/*
By: <Austin Smith>
Date: 2025-09-24
Program Details: <This program will desplay part of the nursery rhymes.>
*/

mod modules;

use std::process::exit;

use macroquad::prelude::*;

use crate::modules::label::Label;

use crate::modules::text_button::TextButton;

 use crate::modules::preload_image::TextureManager;
    use crate::modules::preload_image::LoadingScreenOptions;
use crate::modules::still_image::StillImage;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "rhyme".to_string(),
        window_width: 1024,
        window_height: 768,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
     let tm = TextureManager::new();
 tm.preload_with_loading_screen(&["assets/black.png","assets/mouse.png","assets/monkey_five.png"], None).await;

let mut lbl_rhyme = Label::new("", 50.0, 160.0, 30);

let mut lbl_head = Label::new("Click a button for a Nursery Rhyme", 150.0, 50.0, 50);

let mut img = StillImage::new(
        "",
        160.0,  // width
        160.0,  // height
        350.0,  // x position
        300.0,   // y position
        true,   // Enable stretching
        1.0,    // Normal zoom (100%)
    ).await;

let mut btn_tock = TextButton::new(
        70.0,
        500.0,
        250.0,
        60.0,
        "Hickory Dickory Dock",
        BLUE,
        GRAY,
        26
    );


    let mut btn_black = TextButton::new(
        350.0,
        500.0,
        200.0,
        60.0,
        "Black Sheep",
        GREEN,
        ORANGE,
        30
    );

    let btn_exit = TextButton::new(
        330.0,
        600.0,
        200.0,
        60.0,
        "Exit",
        RED,
        MAROON,
        30
    );



    let mut btn_monkey = TextButton::new(
        590.0,
        500.0,
        200.0,
        60.0,
        "Little Monkeys",
        BROWN,
        GOLD,
        30
    );

let font = load_ttf_font("assets/magic_vintage.ttf").await.unwrap();
lbl_rhyme.with_font(font);
let font_new = load_ttf_font("assets/winter_monkey.ttf").await.unwrap();
lbl_head.with_font(font_new);


    loop {
        clear_background(WHITE);
img.draw();
        lbl_rhyme.draw();
        lbl_head.draw();

if btn_black.click() {
lbl_rhyme.set_text("Baa, baa, black sheep, have you any wool?
Yes, sir, yes, sir, three bags full
One for the master,
one for the dame,
One for the little boy who lives down the lane
");
img.set_preload(tm.get_preload("assets/black.png").unwrap());
}

if btn_monkey.click() {
lbl_rhyme.set_text("Five little monkeys jumping on the bed,
One fell down and bumped his head,
Mama called the doctor and the doctor said,
No more monkeys jumping on the bed!
");
img.set_preload(tm.get_preload("assets/monkey_five.png").unwrap());
}

if btn_tock.click() {
lbl_rhyme.set_text("Hickory dickory dock!
The mouse ran up the clock!
The clock struck 1
The mouse ran down
Hickory dickory dock!
");
img.set_preload(tm.get_preload("assets/mouse.png").unwrap());
}

if btn_exit.click() {
    exit(0);
}

btn_monkey.with_round(10.0);
btn_tock.with_round(20.0);
btn_black.with_round(10.0);


        next_frame().await;
    }
}
