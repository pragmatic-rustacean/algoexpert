#![allow(unused)]

type Link<T> = Option<Box<Node<T>>>;

// Linked list node definition.
#[derive(Debug)]
pub(crate) struct Node<T> {
    pub(crate) elem: T,       // data
    pub(crate) next: Link<T>, // link to the next node
}

// Linked list definition.
#[derive(Debug)]
pub(crate) struct List<T> {
    pub(crate) size: usize,   // number of nodes in the list
    pub(crate) head: Link<T>, // head node
}

pub(super) struct Iter<'a, T> {
    pub(super) next: Option<&'a Node<T>>,
}
pub(super) struct IterMut<'a, T> {
    pub(super) next: Option<&'a mut Node<T>>,
}
pub(super) struct IntoIter<T> {
    pub(super) next: List<T>,
}

impl<T> List<T> {
    pub(super) fn new() -> Self {
        Self {
            size: 0,
            head: None,
        }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub(super) fn len(&self) -> usize {
        self.size
    }
    pub(super) fn clear(&mut self) {
        self.size = 0;
        self.head = None;
    }
    pub(super) fn push(&mut self, value: T) {
        let node = Box::new(Node {
            elem: value,
            next: self.head.take(),
        });
        self.head = Some(node);
        self.size += 1;
    }
    pub(super) fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            self.size -= 1;
            node.elem
        })
    }
    pub(super) fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.elem)
    }

    pub(super) fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|node| &mut node.elem)
    }
    pub(super) fn iter(&'_ self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
        }
    }
    pub(super) fn iter_mut(&'_ mut self) -> IterMut<'_, T> {
        IterMut {
            next: self.head.as_deref_mut(),
        }
    }
    pub(super) fn into_iter(self) -> IntoIter<T> {
        IntoIter { next: self }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.elem
        })
    }
}
impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.take().map(|node| {
            self.next = node.next.as_deref_mut();
            &mut node.elem
        })
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.pop()
    }
}

impl<T> Drop for List<T> {
    fn drop(&mut self) {
        let mut link = self.head.take();
        while let Some(mut node) = link {
            link = node.next.take();
        }
    }
}
