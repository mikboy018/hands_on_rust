#![warn(clippy::all, clippy::pedantic)]
use emoji_printer::print_emojis;

fn ugly() {
    println!("Hello, world!");
}

fn main() {
    println!("Hello, world! :)");
    let emoji = 0x1F378;
    let martini_emoji = char::from_u32(emoji).expect("Not a valid code point");
    println!("{martini_emoji}");
    let greeting = print_emojis(":waving_hand: Hello, :globe_showing_Americas: World!");
    println!("{greeting}"); // 👋 Hello, 🌎 World!
    ugly();
    let my_list = ["one", "2", "THREE"];
    for i in &my_list {
        println!("{i}");
    }
    println!("👋");
}
