/*
By: <Seren Greig>
Date: 2026-04-02
Program Details: <A basic calculator program>
*/

mod modules;

use crate::modules::label::Label;
use crate::modules::text_button::TextButton;
use crate::modules::text_input::TextInput;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "calculator".to_string(),
        window_width: 1150,
        window_height: 600,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let btn_exit = TextButton::new(1075.0, 25.0, 50.0, 40.0, "x", RED, DARKGRAY, 35);
    let mut txt_num1 = TextInput::new(100.0, 100.0, 425.0, 50.0, 30.0);
    txt_num1.set_prompt("please enter your first number");
    let mut txt_num2 = TextInput::new(625.0, 100.0, 425.0, 50.0, 30.0);
    txt_num2.set_prompt("please enter your second number");

    let btn_plus = TextButton::new(300.0, 200.0, 100.0, 100.0, "+", DARKBLUE, DARKBLUE, 70);
    let btn_minus = TextButton::new(450.0, 200.0, 100.0, 100.0, "-", DARKBLUE, DARKBLUE, 70);
    let btn_mult = TextButton::new(600.0, 200.0, 100.0, 100.0, "x", DARKBLUE, DARKBLUE, 70);
    let btn_div = TextButton::new(750.0, 200.0, 100.0, 100.0, "÷", DARKBLUE, DARKBLUE, 70);

    let mut lbl_out = Label::new("", 150.0, 400.0, 50);
    lbl_out.with_fixed_size(850.0, 150.0);
    lbl_out.with_colors(BLACK, Some(WHITE));

    loop {
        clear_background(GRAY);
        txt_num1.draw();
        txt_num2.draw();
        lbl_out.draw();
        if btn_exit.click() {
            break;
        }
        if btn_plus.click() {
            let num1 = txt_num1.get_text().parse::<i32>();
            let num2 = txt_num2.get_text().parse::<i32>();
            if let (Ok(num1), Ok(num2)) = (num1, num2) {
                let answer = num1 + num2;
                lbl_out.set_text(&format!("{} + {} is equal to {}", num1, num2, answer));
            }
            txt_num1.set_text("");
            txt_num2.set_text("");
        }
        if btn_minus.click() {
            let num1 = txt_num1.get_text().parse::<i32>();
            let num2 = txt_num2.get_text().parse::<i32>();
            if let (Ok(num1), Ok(num2)) = (num1, num2) {
                let answer = num1 - num2;
                lbl_out.set_text(&format!("{} - {} is equal to {}", num1, num2, answer));
            }
            txt_num1.set_text("");
            txt_num2.set_text("");
        }
        if btn_mult.click() {
            let num1 = txt_num1.get_text().parse::<i32>();
            let num2 = txt_num2.get_text().parse::<i32>();
            if let (Ok(num1), Ok(num2)) = (num1, num2) {
                let answer = num1 * num2;
                lbl_out.set_text(&format!("{} x {} is equal to {}", num1, num2, answer));
            }
            txt_num1.set_text("");
            txt_num2.set_text("");
        }
        if btn_div.click() {
            let num1 = txt_num1.get_text().parse::<i32>();
            let num2 = txt_num2.get_text().parse::<i32>();
            if let (Ok(num1), Ok(num2)) = (num1, num2) {
                let answer = num1 / num2;
                lbl_out.set_text(&format!("{} ÷ {} is equal to {}", num1, num2, answer));
            }
            txt_num1.set_text("");
            txt_num2.set_text("");
        }
        next_frame().await;
    }
}
