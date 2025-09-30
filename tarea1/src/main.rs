mod stack;
mod queue;
mod ordered_map;

use crate::stack::Stack;
use crate::queue::Queue;
use crate::ordered_map::OrderedDictionary;

fn main() {
    // Demostracion de las estructuras: Stack (LIFO), Queue (FIFO), OrderedDictionary (orden por insercion)

    println!("== Stack (LIFO) ==");
    let mut stack = Stack::new();
    stack.push(10);
    stack.push(20);
    stack.push(30);
    println!("peek: {:?}", stack.peek()); // Esperado: 30
    println!("pop: {:?}", stack.pop());   // Esperado: 30
    println!("len: {}", stack.len());     // Esperado: 2

    println!("\n== Queue (FIFO) ==");
    let mut queue = Queue::new();
    queue.enqueue("alpha");
    queue.enqueue("beta");
    queue.enqueue("gamma");
    println!("peek: {:?}", queue.peek());   // Esperado: "alpha"
    println!("dequeue: {:?}", queue.dequeue()); // Esperado: "alpha"
    println!("len: {}", queue.len());       // Esperado: 2

    println!("\n== OrderedDictionary (insertion order) ==");
    let mut dict: OrderedDictionary<&str, i32> = OrderedDictionary::new();
    dict.insert("one", 1);
    dict.insert("two", 2);
    dict.insert("three", 3);
    // Actualiza un valor existente sin cambiar el orden
    dict.insert("two", 22);

    println!("keys in order: {:?}", dict.keys());
    println!("values in order: {:?}", dict.values_in_order());
    println!("iter:");
    for (k, v) in dict.iter() {
        println!("  {} => {}", k, v);
    }

    // Remover una clave y mostrar el orden resultante
    let _ = dict.remove(&"one");
    println!("after remove('one') keys: {:?}", dict.keys());
}
