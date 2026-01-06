#![allow(unused)]

use crate::data_structures::{
    queue::application::{basic, hot_potatoe_game},
    stack::application::{test, test_binary},
};

mod big_o;
mod data_structures;

fn main() {
    println!("The awesomest coder");
    // test();
    // test_binary();
    // basic();
    let test = vec!["James", "Caroh", "Marto", "Staicy", "Marion"];
    let res = hot_potatoe_game(&test[..], 5);
    println!("Here is the only remaining person: {res}");
}
