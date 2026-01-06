#![allow(unused)]

#[derive(Debug)]
pub(super) struct JimDeQue<T> {
    pub(super) capacity: usize,
    pub(super) data: Vec<T>,
}

#[derive(Debug)]
pub(super) struct Iter<'a, T> {
    pub(super) dqueue: Vec<&'a T>,
}

pub(super) struct IterMut<'a, T> {
    pub(super) dqueue: Vec<&'a mut T>,
}

pub(super) struct IntoIter<T> {
    pub(super) dqueue: JimDeQue<T>,
}

impl<T> JimDeQue<T> {
    pub(super) fn new(capacity: usize) -> Self {
        Self {
            capacity,
            data: Vec::with_capacity(capacity),
        }
    }
    pub(super) fn len(&self) -> usize {
        self.data.len()
    }
    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub(super) fn is_full(&self) -> bool {
        self.len() == self.capacity
    }
    pub(super) fn clear(&mut self) {
        self.data = Vec::with_capacity(self.capacity);
    }
    pub(super) fn push_front(&mut self, value: T) -> Result<(), String> {
        if self.len() == self.capacity {
            return Err("No space available.".to_string());
        }
        self.data.push(value);
        Ok(())
    }
    pub(super) fn pop_front(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        self.data.pop()
    }

    pub(super) fn push_back(&mut self, value: T) -> Result<(), String> {
        if self.len() == self.capacity {
            return Err("No more space available.".to_string());
        }
        self.data.insert(0, value);
        Ok(())
    }
    pub(super) fn pop_back(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        Some(self.data.remove(0))
    }
    pub(super) fn iter(&'_ self) -> Iter<'_, T> {
        let mut iterator = Iter {
            dqueue: Vec::with_capacity(self.capacity),
        };
        for item in self.data.iter() {
            iterator.dqueue.push(item);
        }
        iterator
    }
    pub(super) fn iter_mut(&'_ mut self) -> IterMut<'_, T> {
        let mut iterator = IterMut {
            dqueue: Vec::with_capacity(self.capacity),
        };
        for item in self.data.iter_mut() {
            iterator.dqueue.push(item)
        }
        iterator
    }

    pub(super) fn into_iter(self) -> IntoIter<T> {
        IntoIter { dqueue: self }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.dqueue.len() == 0 {
            return None;
        }
        Some(self.dqueue.remove(0))
    }
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.dqueue.len() == 0 {
            return None;
        }
        Some(self.dqueue.remove(0))
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.dqueue.data.is_empty() {
            return None;
        }
        Some(self.dqueue.data.remove(0))
    }
}
