/// Async programming — demonstrates async/await, task groups, and channels.

use flux.async.{Task, TaskGroup, Channel}
use flux.time.{Duration, Instant}
use flux.http

/// Simulates fetching data from multiple URLs concurrently.
async fn main() {
    print("=== Async Tasks Demo ===\n")

    // 1. Sequential vs concurrent
    await demo_sequential_vs_concurrent()

    // 2. Task groups
    print("\n=== Task Group Demo ===\n")
    await demo_task_group()

    // 3. Channels
    print("\n=== Channel Demo ===\n")
    await demo_channels()

    // 4. Timeout
    print("\n=== Timeout Demo ===\n")
    await demo_timeout()
}


async fn demo_sequential_vs_concurrent() {
    let urls = [
        "https://api.example.com/users"
        "https://api.example.com/posts"
        "https://api.example.com/comments"
    ]

    // Sequential
    let start = Instant.now()
    for url in urls {
        let _ = await simulated_fetch(url)
    }
    let sequential_time = start.elapsed()
    print("Sequential: {sequential_time}")

    // Concurrent
    let start = Instant.now()
    let tasks = urls.map(fn(url) { spawn simulated_fetch(url) })
    for task in tasks {
        let _ = await task
    }
    let concurrent_time = start.elapsed()
    print("Concurrent: {concurrent_time}")
    print("Speedup: {sequential_time / concurrent_time:.1}x")
}


async fn demo_task_group() {
    let ids = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]

    let group = TaskGroup<String>.new()

    for id in ids {
        group.spawn(async {
            await Task.sleep(Duration.milliseconds(100))
            return "Result for item #{id}"
        })
    }

    let results = await group.collect()
    print("Got {results.length} results:")
    for result in results {
        print("  {result}")
    }
}


async fn demo_channels() {
    let (tx, rx) = Channel<Int>.bounded(5)

    // Producer
    let producer = spawn async {
        for i in 1..=10 {
            await tx.send(i * i)
            print("  Sent: {i * i}")
        }
        tx.close()
        print("  Producer done")
    }

    // Consumer
    let consumer = spawn async {
        mut sum = 0
        while let Some(value) = await rx.receive() {
            sum += value
            print("  Received: {value}")
        }
        print("  Sum of squares: {sum}")
    }

    await producer
    await consumer
}


async fn demo_timeout() {
    // This will succeed
    match await fast_operation().timeout(Duration.seconds(2)) {
        Ok(result) -> print("Fast operation succeeded: {result}")
        Err(_)     -> print("Fast operation timed out")
    }

    // This will time out
    match await slow_operation().timeout(Duration.milliseconds(500)) {
        Ok(result) -> print("Slow operation succeeded: {result}")
        Err(_)     -> print("Slow operation timed out (expected)")
    }
}


async fn simulated_fetch(url: String) -> String {
    await Task.sleep(Duration.milliseconds(200))
    return "Response from {url}"
}

async fn fast_operation() -> String {
    await Task.sleep(Duration.milliseconds(100))
    return "fast result"
}

async fn slow_operation() -> String {
    await Task.sleep(Duration.seconds(5))
    return "slow result"
}
