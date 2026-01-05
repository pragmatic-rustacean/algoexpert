#![allow(unused)]

#[derive(Debug)]
pub(crate) struct Stack<T> {
    pub(crate) size: usize,
    pub(crate) data: Vec<T>,
}

pub(crate) struct IntoIter<T> {
    pub(crate) stack: Stack<T>,
}
pub(crate) struct Iter<'a, T> {
    pub(crate) stack: Vec<&'a T>,
}
pub(crate) struct IterMut<'a, T> {
    pub(crate) stack: Vec<&'a mut T>,
}

impl<'a, T> Iterator for Iter<'a, T>
where
    T: Clone,
{
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.stack.pop()
    }
}

impl<T> Iterator for IntoIter<T>
where
    T: Clone,
{
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.stack.is_empty() {
            self.stack.size -= 1;
            self.stack.data.pop()
        } else {
            None
        }
    }
}

impl<'a, T> Iterator for IterMut<'a, T>
where
    T: Clone,
{
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        self.stack.pop()
    }
}

impl<T> Stack<T> {
    pub(crate) fn new() -> Self {
        Self {
            size: 0,
            data: Vec::new(),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.size == 0
    }

    pub(crate) fn len(&self) -> usize {
        self.size
    }

    // Clear the stack
    pub(crate) fn clear(&mut self) {
        self.size = 0;
        self.data.clear();
    }

    pub(crate) fn push(&mut self, item: T) {
        self.data.push(item);
        self.size += 1;
    }

    pub(crate) fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        self.size -= 1;
        self.data.pop()
    }

    pub(crate) fn peek(&self) -> Option<&T> {
        if self.is_empty() {
            return None;
        }

        self.data.get(self.size - 1)
    }

    pub(crate) fn peek_mut(&mut self) -> Option<&mut T> {
        if self.is_empty() {
            return None;
        }

        self.data.get_mut(self.size - 1)
    }

    pub fn iter(&'_ self) -> Iter<'_, T> {
        let mut iterator = Iter { stack: Vec::new() };
        for item in self.data.iter() {
            iterator.stack.push(item);
        }
        iterator
    }

    pub fn into_iter(self) -> IntoIter<T> {
        IntoIter { stack: self }
    }

    pub fn iter_mut(&'_ mut self) -> IterMut<'_, T> {
        let mut iterator = IterMut { stack: Vec::new() };
        for item in self.data.iter_mut() {
            iterator.stack.push(item);
        }

        iterator
    }
}
