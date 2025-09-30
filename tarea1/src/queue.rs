// Implementacion de una cola (QUEUE) con politica FIFO (First In First Out)

use std::collections::VecDeque;

pub struct Queue<T> {
    items: VecDeque<T>,
}
impl<T> Queue<T> {
    /// Crea una cola vacia
    pub fn new() -> Self {
        Self {
            items: VecDeque::new(),
        }
    }

    /// Crea una cola con capacidad pre-reservada
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            items: VecDeque::with_capacity(capacity),
        }
    }

    /// Inserta un elemento al final (enqueue)
    pub fn enqueue(&mut self, value: T) {
        self.items.push_back(value);
    }

    /// Remueve y devuelve el primer elemento (dequeue). Devuelve None si esta vacia
    pub fn dequeue(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    /// Devuelve una referencia al primer elemento sin removerlo (peek)
    pub fn peek(&self) -> Option<&T> {
        self.items.front()
    }

    /// Indica si la cola esta vacia
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Devuelve la cantidad de elementos
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Elimina todos los elementos
    pub fn clear(&mut self) {
        self.items.clear();
    }
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::Queue;

    #[test]
    fn enqueue_dequeue_fifo_order() {
        let mut q = Queue::new();
        q.enqueue(1);
        q.enqueue(2);
        q.enqueue(3);

        assert_eq!(q.dequeue(), Some(1));
        assert_eq!(q.dequeue(), Some(2));
        assert_eq!(q.dequeue(), Some(3));
        assert_eq!(q.dequeue(), None);
    }

    #[test]
    fn peek_does_not_remove() {
        let mut q = Queue::new();
        q.enqueue("x");
        q.enqueue("y");
        assert_eq!(q.peek(), Some(&"x"));
        assert_eq!(q.len(), 2);
    }

    #[test]
    fn empty_len_clear() {
        let mut q: Queue<u32> = Queue::with_capacity(8);
        assert!(q.is_empty());
        assert_eq!(q.len(), 0);
        q.enqueue(10);
        q.enqueue(20);
        assert!(!q.is_empty());
        assert_eq!(q.len(), 2);
        q.clear();
        assert!(q.is_empty());
        assert_eq!(q.len(), 0);
    }
}


