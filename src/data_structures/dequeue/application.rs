#![allow(unused)]

use crate::data_structures::dequeue::dequeue::JimDeQue;

pub(crate) fn basics() {
    let mut dcue = JimDeQue::new(5);
    dcue.push_back(1);
    dcue.push_back(2);
    dcue.push_front(3);
    dcue.push_front(4);
    dcue.push_back(5);

    if let Err(err) = dcue.push_back(6) {
        println!("Naah!!!, am full...: {err}");
    }
    println!("JimDeque: {:?}", dcue);
    match dcue.pop_back() {
        Some(item) => println!("I was removed from the back side: {item}"),
        None => println!("Addios.. Empty dequeue"),
    }
    println!("JimDeque: {:?}", dcue);
    match dcue.pop_front() {
        Some(item) => println!("I was removed from the front side: {item}"),
        None => println!("Addios.. Empty dequeue"),
    }
    println!("JimDeque: {:?}", dcue);
    println!("empty: {}, len: {}", dcue.is_empty(), dcue.len());
    println!("Full: {}", dcue.is_full());
    dcue.clear();
    println!("JimDeque: {:?}", dcue);
}

// Palidrome checker application.
pub(crate) fn is_palidrome(pal: &str) -> bool {
    let mut palique = JimDeQue::new(pal.len());
    for p in pal.chars() {
        palique.push_back(p);
    }

    let mut is_palidrome = true;
    while palique.len() > 1 && is_palidrome {
        let head = palique.pop_front().unwrap();
        let tail = palique.pop_back().unwrap();

        if head != tail {
            is_palidrome = false
        }
    }

    is_palidrome
}
