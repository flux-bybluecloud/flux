/// A simple Hello World program demonstrating basic Flux syntax.

fn main() {
    print("Hello, Flux! ⚡")

    let name = "World"
    print("Hello, {name}!")

    // Variables
    let x = 42
    let pi = 3.14159
    let active = true

    print("x = {x}, pi = {pi}, active = {active}")

    // Mutable variable
    mut counter = 0
    counter += 1
    counter += 1
    print("Counter: {counter}")

    // Constant
    const MAX = 100
    print("Max value: {MAX}")

    // Function call
    let sum = add(10, 20)
    print("10 + 20 = {sum}")

    // String interpolation with expressions
    print("2 + 2 = {2 + 2}")
    print("Is 5 > 3? {5 > 3}")
}

fn add(a: Int, b: Int) -> Int {
    return a + b
}
