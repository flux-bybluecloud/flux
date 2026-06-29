/// Generics — demonstrates generic functions, structs, traits, and constraints.

fn main() {
    demo_generic_functions()
    demo_generic_structs()
    demo_trait_bounds()
    demo_generic_collections()
}


fn demo_generic_functions() {
    print("=== Generic Functions ===")

    // Identity function — works with any type
    print("  identity(42) = {identity(42)}")
    print("  identity(\"hello\") = {identity("hello")}")

    // Swap
    let (a, b) = swap(1, 2)
    print("  swap(1, 2) = ({a}, {b})")

    // Max with Comparable bound
    print("  max(3, 7) = {max(3, 7)}")
    print("  max(\"apple\", \"banana\") = {max("apple", "banana")}")
}

fn identity<T>(value: T) -> T {
    return value
}

fn swap<A, B>(a: A, b: B) -> (B, A) {
    return (b, a)
}

fn max<T: Comparable>(a: T, b: T) -> T {
    if a.greater_than(b) { return a }
    return b
}


fn demo_generic_structs() {
    print("\n=== Generic Structs ===")

    // Pair
    let pair = Pair.new("name", 42)
    print("  Pair: ({pair.first}, {pair.second})")

    // Stack
    mut stack = Stack<Int>.new()
    stack.push(10)
    stack.push(20)
    stack.push(30)

    print("  Stack size: {stack.size()}")
    print("  Stack top: {stack.peek()}")

    while let Some(value) = stack.pop() {
        print("  Popped: {value}")
    }
    print("  Stack empty: {stack.is_empty()}")
}

struct Pair<A, B> {
    first: A
    second: B
}

impl<A, B> Pair<A, B> {
    fn new(first: A, second: B) -> Pair<A, B> {
        return Pair { first: first, second: second }
    }
}

struct Stack<T> {
    items: List<T>
}

impl<T> Stack<T> {
    fn new() -> Stack<T> {
        return Stack { items: List.new() }
    }

    fn push(mut self, item: T) {
        self.items.append(item)
    }

    fn pop(mut self) -> Option<T> {
        return self.items.pop()
    }

    fn peek(self) -> Option<&T> {
        if self.items.is_empty() {
            return None
        }
        return Some(&self.items[self.items.length - 1])
    }

    fn size(self) -> Int {
        return self.items.length
    }

    fn is_empty(self) -> Bool {
        return self.items.is_empty()
    }
}


fn demo_trait_bounds() {
    print("\n=== Trait Bounds ===")

    trait Summable {
        fn zero() -> Self
        fn add(self, other: Self) -> Self
    }

    impl Summable for Int {
        fn zero() -> Int = 0
        fn add(self, other: Int) -> Int = self + other
    }

    impl Summable for Float64 {
        fn zero() -> Float64 = 0.0
        fn add(self, other: Float64) -> Float64 = self + other
    }

    fn sum_all<T: Summable>(items: List<T>) -> T {
        mut total = T.zero()
        for item in items {
            total = total.add(item)
        }
        return total
    }

    let int_sum = sum_all([1, 2, 3, 4, 5])
    let float_sum = sum_all([1.1, 2.2, 3.3])

    print("  sum([1,2,3,4,5]) = {int_sum}")
    print("  sum([1.1,2.2,3.3]) = {float_sum}")
}


fn demo_generic_collections() {
    print("\n=== Generic Collections ===")

    // A simple generic map function
    let numbers = [1, 2, 3, 4, 5]
    let doubled = map_list(numbers, (x) => x * 2)
    let strings = map_list(numbers, (x) => "item_{x}")

    print("  Original: {numbers}")
    print("  Doubled: {doubled}")
    print("  Strings: {strings}")

    // Generic filter
    let evens = filter_list(numbers, (x) => x % 2 == 0)
    print("  Evens: {evens}")

    // Generic reduce
    let product = reduce_list(numbers, 1, (acc, x) => acc * x)
    print("  Product: {product}")
}

fn map_list<T, U>(items: List<T>, transform: fn(T) -> U) -> List<U> {
    mut result = List<U>.new()
    for item in items {
        result.append(transform(item))
    }
    return result
}

fn filter_list<T>(items: List<T>, predicate: fn(&T) -> Bool) -> List<T>
    where T: Clone {
    mut result = List<T>.new()
    for item in &items {
        if predicate(item) {
            result.append(item.clone())
        }
    }
    return result
}

fn reduce_list<T, U>(items: List<T>, initial: U, combine: fn(U, T) -> U) -> U {
    mut accumulator = initial
    for item in items {
        accumulator = combine(accumulator, item)
    }
    return accumulator
}
