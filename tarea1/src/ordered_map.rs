// Implementacion de un diccionario ordenado por insercion (ORDERED DICTIONARY)

use std::collections::HashMap;
use std::hash::Hash;

pub struct OrderedDictionary<K, V> {
    order: Vec<K>,           // mantiene el orden de insercion de las claves
    values: HashMap<K, V>,   // almacena los valores por clave
}

impl<K, V> Default for OrderedDictionary<K, V>
where
    K: Eq + Hash + Clone,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> OrderedDictionary<K, V>
where
    K: Eq + Hash + Clone,
{
    /// Crea un diccionario ordenado vacio
    pub fn new() -> Self {
        Self {
            order: Vec::new(),
            values: HashMap::new(),
        }
    }

    /// Inserta o actualiza una clave. Si la clave no existia, conserva el orden de insercion
    /// Devuelve el valor anterior si la clave existia
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let existed = self.values.contains_key(&key);
        let previous = self.values.insert(key.clone(), value);
        if !existed {
            self.order.push(key);
        }
        previous
    }

    /// Obtiene una referencia inmutable al valor asociado a la clave
    pub fn get(&self, key: &K) -> Option<&V> {
        self.values.get(key)
    }

    /// Obtiene una referencia mutable al valor asociado a la clave
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.values.get_mut(key)
    }

    /// Remueve una clave y devuelve su valor si existia
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let removed = self.values.remove(key);
        if removed.is_some() {
            if let Some(pos) = self.order.iter().position(|k| k == key) {
                // Remueve preservando el orden (O(n))
                self.order.remove(pos);
            }
        }
        removed
    }

    /// Indica si la clave existe
    pub fn contains_key(&self, key: &K) -> bool {
        self.values.contains_key(key)
    }

    /// Cantidad de pares (clave, valor)
    pub fn len(&self) -> usize {
        self.order.len()
    }

    /// Indica si no contiene elementos
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// Elimina todos los elementos
    pub fn clear(&mut self) {
        self.order.clear();
        self.values.clear();
    }

    /// Devuelve las claves en orden de insercion
    pub fn keys(&self) -> Vec<&K> {
        self.order.iter().collect()
    }

    /// Devuelve los valores en orden de insercion
    pub fn values_in_order(&self) -> Vec<&V> {
        self.order
            .iter()
            .filter_map(|k| self.values.get(k))
            .collect()
    }

    /// Devuelve pares (&K, &V) en orden de insercion
    pub fn iter(&self) -> Vec<(&K, &V)> {
        self.order
            .iter()
            .filter_map(|k| self.values.get(k).map(|v| (k, v)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::OrderedDictionary;

    #[test]
    fn preserves_insertion_order() {
        let mut od: OrderedDictionary<&str, i32> = OrderedDictionary::new();
        od.insert("a", 1);
        od.insert("b", 2);
        od.insert("c", 3);

        let keys: Vec<&str> = od.keys().into_iter().copied().collect();
        assert_eq!(keys, vec!["a", "b", "c"]);

        let values: Vec<i32> = od.values_in_order().into_iter().copied().collect();
        assert_eq!(values, vec![1, 2, 3]);
    }

    #[test]
    fn update_does_not_duplicate_key() {
        let mut od: OrderedDictionary<&str, i32> = OrderedDictionary::new();
        assert_eq!(od.insert("x", 10), None);
        assert_eq!(od.insert("x", 99), Some(10));
        let keys: Vec<&str> = od.keys().into_iter().copied().collect();
        assert_eq!(keys, vec!["x"]);
        assert_eq!(od.get(&"x"), Some(&99));
    }

    #[test]
    fn remove_preserves_remaining_order() {
        let mut od: OrderedDictionary<&str, i32> = OrderedDictionary::new();
        od.insert("a", 1);
        od.insert("b", 2);
        od.insert("c", 3);
        assert_eq!(od.remove(&"b"), Some(2));
        let keys: Vec<&str> = od.keys().into_iter().copied().collect();
        assert_eq!(keys, vec!["a", "c"]);
        assert_eq!(od.get(&"a"), Some(&1));
        assert_eq!(od.get(&"c"), Some(&3));
    }

    #[test]
    fn empty_len_clear() {
        let mut od: OrderedDictionary<i32, &str> = OrderedDictionary::new();
        assert!(od.is_empty());
        od.insert(1, "uno");
        od.insert(2, "dos");
        assert_eq!(od.len(), 2);
        assert!(!od.is_empty());
        od.clear();
        assert!(od.is_empty());
        assert_eq!(od.len(), 0);
    }
}


