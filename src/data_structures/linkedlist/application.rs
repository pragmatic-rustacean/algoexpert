use crate::data_structures::linkedlist::linkedlist::List;

pub(crate) fn test_linked_list() {
    let mut list = List::new();
    list.push(1);
    list.push(2);
    list.push(3);
    list.push(4);
    println!("Linkedlist: {:#?}", list);
    println!("List len: {}", list.len());
    println!("Is empty: {}", list.is_empty());
    println!("Popped: {:?}", list.pop());
    println!("Peeked: {:?}", list.peek());
    list.clear();
    println!("Linkedlist: {:?}", list);
}
