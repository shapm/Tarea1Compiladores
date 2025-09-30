// Implementacion de una pila (STACK) con politica LIFO
// Nombres de funciones en ingles, comentarios en espanol

pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    /// Crea una pila vacia
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Crea una pila con capacidad pre-reservada
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            items: Vec::with_capacity(capacity),
        }
    }

    /// Inserta un elemento en el tope (push)
    pub fn push(&mut self, value: T) {
        self.items.push(value);
    }

    /// Remueve y devuelve el elemento del tope (pop). Devuelve None si esta vacia
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    /// Devuelve una referencia al elemento del tope sin removerlo (peek)
    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    /// Indica si la pila esta vacia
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

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::Stack;

    #[test]
    fn push_pop_lifo_order() {
        let mut s = Stack::new();
        s.push(1);
        s.push(2);
        s.push(3);

        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.pop(), Some(2));
        assert_eq!(s.pop(), Some(1));
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn peek_does_not_remove() {
        let mut s = Stack::new();
        s.push("a");
        s.push("b");
        assert_eq!(s.peek(), Some(&"b"));
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn empty_len_clear() {
        let mut s: Stack<u32> = Stack::with_capacity(10);
        assert!(s.is_empty());
        assert_eq!(s.len(), 0);
        s.push(42);
        s.push(7);
        assert!(!s.is_empty());
        assert_eq!(s.len(), 2);
        s.clear();
        assert!(s.is_empty());
        assert_eq!(s.len(), 0);
    }
}


