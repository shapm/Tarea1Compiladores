### Tarea 1 - Estructuras de Datos en Rust
Elaborado por Roberto Santos Moisés - A00823311

Este proyecto implementa y demuestra tres estructuras clasicas:

- **Stack (LIFO)**: `Stack<T>`
- **Queue (FIFO)**: `Queue<T>`
- **Ordered Dictionary**: `OrderedDictionary<K, V>` (mantiene el orden de insercion

### Estructuras y operaciones principales

- **Stack<T>** (`src/stack.rs`)
  - `new`, `with_capacity`, `push`, `pop`, `peek`, `is_empty`, `len`, `clear`
  - Politica LIFO: el ultimo en entrar es el primero en salir

- **Queue<T>** (`src/queue.rs`)
  - `new`, `with_capacity`, `enqueue`, `dequeue`, `peek`, `is_empty`, `len`, `clear`
  - Politica FIFO: el primero en entrar es el primero en salir

- **OrderedDictionary<K, V>** (`src/ordered_map.rs`)
  - `new`, `insert`, `get`, `get_mut`, `remove`, `contains_key`, `is_empty`, `len`, `clear`
  - `keys()`, `values_in_order()`, `iter()` devuelven vistas en orden de insercion
  - Implementacion desde 0 usando `Vec<K>` para el orden y `HashMap<K, V>` para almacenamiento

### Ejecutar la demo

```bash
cd tarea1
cargo run
```

La salida imprime operaciones basicas sobre cada estructura y muestra su comportamiento (LIFO/FIFO/orden por insercion).

### Tests unitarios

Cada estructura incluye su propio modulo de pruebas (`#[cfg(test)]`) en el mismo archivo fuente.

- **Stack**
  - Verifica orden LIFO en `push`/`pop`
  - `peek` no remueve y `len` refleja el tamano correcto
  - `is_empty` y `clear`

- **Queue**
  - Verifica orden FIFO en `enqueue`/`dequeue`
  - `peek` no remueve y `len` correcto
  - `is_empty` y `clear`

- **OrderedDictionary**
  - Mantiene el orden de insercion en `keys()` y `values_in_order()`
  - `insert` de una clave existente actualiza el valor sin duplicar la clave
  - `remove` elimina la clave preservando el orden del resto
  - `is_empty`, `len` y `clear`

Para ejecutar los tests:

```bash
cd tarea1
cargo test
```

### Notas de complejidad:

- `Stack` y `Queue` delegan en `Vec` / `VecDeque`, por lo que `push`/`pop` (Stack) y `enqueue`/`dequeue` (Queue) son O(1).
- `OrderedDictionary` preserva el orden de insercion; las operaciones `get`/`insert` usan `HashMap` (O(1) promedio). La operacion `remove` es O(n) porque se preserva el orden al borrar del `Vec` de claves.

### Atribución
- Las pruebas unitarias fueron generadas utilizando gpt-5
- Auto sugerencias generadas con Cursor