#![allow(unused)]

use crate::data_structures::{
    dequeue::application::{basics, is_palidrome},
    linkedlist::application::test_linked_list,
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
    // let test = vec!["James", "Caroh", "Marto", "Staicy", "Marion"];
    // let res = hot_potatoe_game(&test[..], 5);
    // println!("Here is the only remaining person: {res}");
    // basics();
    // let test = "mum";
    // let test = "rustsur";
    // let res = is_palidrome(test);
    // println!("Is palidrome: {res}");
    // let test_b = "rust";
    // let res_b = is_palidrome(test_b);
    // println!("Is palidrome: {res_b}");
    test_linked_list();
}
