use crate::data_structures::queue::queue::Kyue;

pub(crate) fn basic() {
    let mut queue = Kyue::new(4);
    let _ = queue.enqueue(1);
    let _ = queue.enqueue(2);
    let _ = queue.enqueue(3);
    let _ = queue.enqueue(4);

    if let Err(data) = queue.enqueue(5) {
        println!("Enqueu error: {}", data);
    }
    if let Some(data) = queue.dequeue() {
        println!("Dequeue data: {data}")
    } else {
        println!("Empty queue")
    }

    println!("empty: {}, length: {}", queue.is_empty(), queue.len());
    println!("full: {}", queue.is_full());
    println!("The queue: {:#?}", queue);
    queue.clear();
    println!("The queue: {:#?}", queue);
}

pub(crate) fn hot_potatoe_game<'a>(names: &'a [&str], num: usize) -> &'a str {
    let mut queue = Kyue::new(names.len());
    for name in names {
        let _ = queue.enqueue(*name);
    }
    println!("Queue: {:#?}", queue);
    while queue.len() >= names.len() + 1 {
        todo!("Fix the while condition");
        for _ in 0..num {
            let name = queue.dequeue();
            // let _ = queue.enqueue(name);
            if let Some(name) = name {
                let _ = queue.enqueue(name);
            } else {
                println!("I don't have an AIdea what went right");
            }
        }
        let _ = queue.dequeue();
    }
    queue.dequeue().unwrap()
}
