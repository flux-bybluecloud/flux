/// Concurrency — demonstrates threads, mutexes, channels, and parallel iterators.

use flux.concurrent.{Mutex, Arc, Channel, Barrier}
use flux.parallel
use flux.time.{Duration, Instant}

fn main() {
    demo_shared_state()
    demo_producer_consumer()
    demo_parallel_computation()
    demo_barrier_synchronization()
}


fn demo_shared_state() {
    print("=== Shared State with Mutex ===")

    let counter = Arc.new(Mutex.new(0))
    let num_threads = 10
    let increments_per_thread = 1000

    let handles = (0..num_threads).map(fn(thread_id) {
        let counter = counter.clone()
        return spawn async {
            for _ in 0..increments_per_thread {
                mut lock = counter.lock()
                *lock += 1
            }
        }
    })

    for handle in handles {
        await handle
    }

    let final_count = *counter.lock()
    print("  Final count: {final_count}")
    print("  Expected: {num_threads * increments_per_thread}")
    assert(final_count == num_threads * increments_per_thread)
}


async fn demo_producer_consumer() {
    print("\n=== Producer-Consumer with Channels ===")

    let (tx, rx) = Channel<String>.bounded(5)
    let num_producers = 3
    let items_per_producer = 5

    // Spawn producers
    for p in 0..num_producers {
        let tx = tx.clone()
        spawn async {
            for i in 0..items_per_producer {
                let msg = "Producer {p} — Item {i}"
                await tx.send(msg)
                await Task.sleep(Duration.milliseconds(10))
            }
        }
    }

    // Close the original sender (clones keep it alive)
    tx.close()

    // Consumer
    mut received = 0
    while let Some(msg) = await rx.receive() {
        print("  Received: {msg}")
        received += 1
    }

    print("  Total received: {received}")
    assert(received == num_producers * items_per_producer)
}


fn demo_parallel_computation() {
    print("\n=== Parallel Computation ===")

    let data = (0..1_000_000).collect()

    // Sequential
    let start = Instant.now()
    let seq_sum: Int = data.iter().map(fn(x) { x * x }).sum()
    let seq_time = start.elapsed()
    print("  Sequential sum of squares: {seq_sum} ({seq_time})")

    // Parallel
    let start = Instant.now()
    let par_sum: Int = data.par_iter().map(fn(x) { x * x }).sum()
    let par_time = start.elapsed()
    print("  Parallel sum of squares: {par_sum} ({par_time})")

    assert(seq_sum == par_sum)
    print("  Speedup: {seq_time / par_time:.1}x")

    // Parallel filter + map
    let evens_doubled = data.par_iter()
        .filter(fn(x) { x % 2 == 0 })
        .map(fn(x) { x * 2 })
        .collect()

    print("  Even numbers doubled: {evens_doubled.length} items")
}


async fn demo_barrier_synchronization() {
    print("\n=== Barrier Synchronization ===")

    let num_workers = 4
    let barrier = Arc.new(Barrier.new(num_workers))

    let handles = (0..num_workers).map(fn(id) {
        let barrier = barrier.clone()
        return spawn async {
            // Phase 1
            print("  Worker {id}: starting phase 1")
            await Task.sleep(Duration.milliseconds(id * 100))
            print("  Worker {id}: finished phase 1")

            // Wait for all workers
            await barrier.wait()

            // Phase 2 — all workers proceed together
            print("  Worker {id}: starting phase 2")
            await Task.sleep(Duration.milliseconds(50))
            print("  Worker {id}: finished phase 2")
        }
    })

    for handle in handles {
        await handle
    }

    print("  All workers completed!")
}
