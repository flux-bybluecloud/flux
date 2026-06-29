fn main() -> Int {
    // A simple number guessing game!
    // Since we don't have random number generation yet, the secret is hardcoded.
    let secret = 42
    
    // Print a start signal (1111 represents "Start")
    print_int(1111)

    mut guess = 0

    while (guess != secret) {
        // Wait for user input
        guess = read_int()

        if (guess == secret) {
            // Success signal
            print_int(9999)
        } else {
            // Try again signal
            print_int(0)
        }
    }

    return 0
}
