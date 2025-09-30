mod stack;
mod queue;
mod ordered_map;

use crate::stack::Stack;
use crate::queue::Queue;
use crate::ordered_map::OrderedDictionary;

fn main() {
    // Demostracion de las estructuras: Stack (LIFO), Queue (FIFO), OrderedDictionary (orden por insercion)

    println!("== Stack (LIFO) ==");
    let mut stack = Stack::with_capacity(8);
    println!("is_empty (before pushes): {}", stack.is_empty());
    stack.push(10);
    stack.push(20);
    stack.push(30);
    println!("peek: {:?}", stack.peek()); // Esperado: 30
    println!("pop: {:?}", stack.pop());   // Esperado: 30
    println!("len: {}", stack.len());     // Esperado: 2
    stack.clear();
    println!("cleared -> is_empty: {}, len: {}", stack.is_empty(), stack.len());

    println!("\n== Queue (FIFO) ==");
    let mut queue = Queue::with_capacity(8);
    println!("is_empty (before enqueues): {}", queue.is_empty());
    queue.enqueue("alpha");
    queue.enqueue("beta");
    queue.enqueue("gamma");
    println!("peek: {:?}", queue.peek());   // Esperado: "alpha"
    println!("dequeue: {:?}", queue.dequeue()); // Esperado: "alpha"
    println!("len: {}", queue.len());       // Esperado: 2
    queue.clear();
    println!("cleared -> is_empty: {}, len: {}", queue.is_empty(), queue.len());

    println!("\n== OrderedDictionary (insertion order) ==");
    let mut dict: OrderedDictionary<&str, i32> = OrderedDictionary::new();
    dict.insert("one", 1);
    dict.insert("two", 2);
    dict.insert("three", 3);
    // Actualiza un valor existente sin cambiar el orden
    dict.insert("two", 22);
    println!("contains_key('two'): {}", dict.contains_key(&"two"));
    println!("get('two'): {:?}", dict.get(&"two"));
    if let Some(v) = dict.get_mut(&"three") { *v = 33; }

    println!("keys in order: {:?}", dict.keys());
    println!("values in order: {:?}", dict.values_in_order());
    println!("iter:");
    for (k, v) in dict.iter() {
        println!("  {} => {}", k, v);
    }

    // Remover una clave y mostrar el orden resultante
    let _ = dict.remove(&"one");
    println!("after remove('one') keys: {:?}", dict.keys());
    println!("len: {}, is_empty: {}", dict.len(), dict.is_empty());
    dict.clear();
    println!("after clear -> len: {}, is_empty: {}", dict.len(), dict.is_empty());
}
