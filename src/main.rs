use crate::data_structures::stack::Stack;

mod big_o;
mod data_structures;

fn peek() {
    let mut stack = Stack::new();
    stack.push("I");
    stack.push("am ");
    stack.push("attracted");
    stack.push("to");

    println!("Items in my stack {:#?}", stack);
    let peeked = stack.peek_mut();

    if let Some(top) = peeked {
        *top = "Joy";
    }

    println!("top ({:#?})", stack.peek().unwrap());
    println!("my stack: {:?}", stack);
}

fn main() {
    peek();
}
