/// Fibonacci sequence — demonstrates recursion, loops, and memoization.

fn main() {
    // Recursive (simple but slow for large n)
    print("Recursive Fibonacci:")
    for i in 0..10 {
        print("  fib({i}) = {fib_recursive(i)}")
    }

    // Iterative (fast)
    print("\nIterative Fibonacci:")
    for i in 0..20 {
        print("  fib({i}) = {fib_iterative(i)}")
    }

    // Generate a sequence
    print("\nFirst 15 Fibonacci numbers:")
    let sequence = fibonacci_sequence(15)
    print("  {sequence}")
}

/// Recursive Fibonacci — O(2^n) time
fn fib_recursive(n: Int) -> Int {
    if n <= 1 {
        return n
    }
    return fib_recursive(n - 1) + fib_recursive(n - 2)
}

/// Iterative Fibonacci — O(n) time, O(1) space
fn fib_iterative(n: Int) -> Int {
    if n <= 1 {
        return n
    }

    mut a = 0
    mut b = 1

    for _ in 2..=n {
        let temp = a + b
        a = b
        b = temp
    }

    return b
}

/// Generate a sequence of Fibonacci numbers
fn fibonacci_sequence(count: Int) -> List<Int> {
    mut result = List<Int>.new()

    for i in 0..count {
        result.append(fib_iterative(i))
    }

    return result
}
