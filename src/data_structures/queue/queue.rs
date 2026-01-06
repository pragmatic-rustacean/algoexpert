#![allow(unused)]

use std::fmt::Debug;

#[derive(Debug)]
pub(crate) struct JimQue<T> {
    pub(crate) capacity: usize,
    pub(crate) data: Vec<T>,
}

#[derive(Debug)]
pub(crate) struct Iter<'a, T> {
    pub(crate) data: Vec<&'a T>,
}

#[derive(Debug)]
pub(crate) struct IterMut<'a, T> {
    pub(crate) data: Vec<&'a mut T>,
}

#[derive(Debug)]
pub(crate) struct IntoIter<T> {
    pub(crate) queue: JimQue<T>,
}

impl<T> JimQue<T> {
    pub(super) fn new(size: usize) -> Self {
        Self {
            capacity: size,
            data: Vec::new(),
        }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub(super) fn len(&self) -> usize {
        self.data.len()
    }
    pub(super) fn is_full(&self) -> bool {
        self.len() == self.capacity
    }
    pub(super) fn size(&self) -> usize {
        self.capacity
    }
    pub(super) fn clear(&mut self) {
        self.data = Vec::with_capacity(self.capacity);
    }
    pub(super) fn enqueue(&mut self, value: T) -> Result<(), String> {
        if self.is_full() {
            return Err("No space available for more".to_string());
        }
        self.data.insert(0, value);
        Ok(())
    }
    pub(super) fn dequeue(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        self.data.pop()
    }
    pub(crate) fn iter(&'_ self) -> Iter<'_, T> {
        let mut iterator = Iter { data: Vec::new() };
        for item in self.data.iter() {
            iterator.data.push(item);
        }
        iterator
    }
    pub(crate) fn iter_mut(&'_ mut self) -> IterMut<'_, T> {
        let mut iterator = IterMut { data: Vec::new() };
        for item in self.data.iter_mut() {
            iterator.data.push(item);
        }
        iterator
    }
    pub(crate) fn into_iter(self) -> IntoIter<T> {
        IntoIter { queue: self }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.data.len() == 0 {
            return None;
        }
        Some(self.data.remove(0))
    }
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.data.len() == 0 {
            return None;
        }

        Some(self.data.remove(0))
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.queue.is_empty() {
            return None;
        }
        Some(self.queue.data.remove(0))
    }
}
