# Flux Standard Library — API Reference

**Version:** 0.1.0-draft

This document provides a comprehensive overview of every module in the Flux standard library. Each module lists its purpose, key types, and primary functions.

---

## Core Modules

### `flux.io`

Input/output operations for console, streams, and buffered I/O.

| Item | Signature | Description |
|------|-----------|-------------|
| `print(args...)` | `fn print(args: any...)` | Print to stdout with newline |
| `eprint(args...)` | `fn eprint(args: any...)` | Print to stderr with newline |
| `read_line(prompt?)` | `fn read_line(prompt: String = "") -> String` | Read line from stdin |
| `Stdin` | `struct Stdin` | Standard input stream |
| `Stdout` | `struct Stdout` | Standard output stream |
| `Stderr` | `struct Stderr` | Standard error stream |
| `BufReader<R>` | `struct BufReader<R: Read>` | Buffered reader wrapper |
| `BufWriter<W>` | `struct BufWriter<W: Write>` | Buffered writer wrapper |

**Traits:**

| Trait | Methods | Description |
|-------|---------|-------------|
| `Read` | `read(buf: &mut [Byte]) -> Result<Int, IoError>` | Read bytes |
| `Write` | `write(buf: &[Byte]) -> Result<Int, IoError>` | Write bytes |
| `Seek` | `seek(pos: SeekPos) -> Result<Int, IoError>` | Seek to position |
| `BufRead` | `read_line() -> Result<String, IoError>` | Read a line |

---

### `flux.filesystem`

File and directory operations.

| Item | Signature | Description |
|------|-----------|-------------|
| `File.open(path)` | `fn open(path: String) -> Result<File, IoError>` | Open a file for reading |
| `File.create(path)` | `fn create(path: String) -> Result<File, IoError>` | Create/truncate a file |
| `File.read(path)` | `fn read(path: String) -> Result<String, IoError>` | Read entire file to string |
| `File.read_bytes(path)` | `fn read_bytes(path: String) -> Result<Bytes, IoError>` | Read entire file to bytes |
| `File.write(path, data)` | `fn write(path: String, data: String) -> Result<Void, IoError>` | Write string to file |
| `File.append(path, data)` | `fn append(path: String, data: String) -> Result<Void, IoError>` | Append to file |
| `File.exists(path)` | `fn exists(path: String) -> Bool` | Check if file exists |
| `File.delete(path)` | `fn delete(path: String) -> Result<Void, IoError>` | Delete a file |
| `Dir.create(path)` | `fn create(path: String) -> Result<Void, IoError>` | Create directory |
| `Dir.create_all(path)` | `fn create_all(path: String) -> Result<Void, IoError>` | Create directory tree |
| `Dir.list(path)` | `fn list(path: String) -> Result<List<DirEntry>, IoError>` | List directory entries |
| `Dir.remove(path)` | `fn remove(path: String) -> Result<Void, IoError>` | Remove empty directory |
| `Dir.remove_all(path)` | `fn remove_all(path: String) -> Result<Void, IoError>` | Remove directory tree |
| `Path.join(parts...)` | `fn join(parts: String...) -> String` | Join path components |
| `Path.extension(path)` | `fn extension(path: String) -> Option<String>` | Get file extension |
| `Path.parent(path)` | `fn parent(path: String) -> Option<String>` | Get parent directory |
| `Path.filename(path)` | `fn filename(path: String) -> String` | Get filename component |
| `Path.absolute(path)` | `fn absolute(path: String) -> Result<String, IoError>` | Resolve to absolute path |

---

### `flux.collections`

Data structures beyond built-in arrays and maps.

| Type | Description |
|------|-------------|
| `List<T>` | Growable dynamic array |
| `HashMap<K, V>` | Hash-based key-value map |
| `HashSet<T>` | Hash-based unique value set |
| `TreeMap<K, V>` | Sorted key-value map (B-tree) |
| `TreeSet<T>` | Sorted unique value set |
| `LinkedList<T>` | Doubly-linked list |
| `Deque<T>` | Double-ended queue |
| `PriorityQueue<T>` | Min/max heap |
| `RingBuffer<T>` | Fixed-size circular buffer |
| `BitSet` | Efficient bit vector |

**`List<T>` Methods:**

| Method | Description |
|--------|-------------|
| `new() -> List<T>` | Create empty list |
| `with_capacity(n) -> List<T>` | Pre-allocate capacity |
| `append(item: T)` | Add to end |
| `insert(index, item)` | Insert at index |
| `remove(index) -> T` | Remove at index |
| `pop() -> Option<T>` | Remove and return last |
| `get(index) -> Option<&T>` | Get by index |
| `length -> Int` | Element count |
| `is_empty() -> Bool` | Check if empty |
| `contains(item) -> Bool` | Check containment |
| `sort()` | Sort in place |
| `reverse()` | Reverse in place |
| `filter(fn) -> List<T>` | Filter elements |
| `map(fn) -> List<U>` | Transform elements |
| `flat_map(fn) -> List<U>` | Map and flatten |
| `reduce(fn) -> Option<T>` | Reduce to single value |
| `iter() -> Iterator<T>` | Get iterator |
| `enumerate() -> Iterator<(Int, T)>` | Index-value pairs |
| `zip(other) -> Iterator<(T, U)>` | Combine two lists |
| `chunks(size) -> Iterator<List<T>>` | Split into chunks |
| `join(sep) -> String` | Join to string |

---

### `flux.math`

Mathematical functions and constants.

| Item | Description |
|------|-------------|
| `PI` | π (3.14159265358979...) |
| `E` | Euler's number (2.71828...) |
| `TAU` | 2π |
| `INFINITY` | Positive infinity |
| `NAN` | Not a Number |
| `abs(x)` | Absolute value |
| `min(a, b)` | Minimum |
| `max(a, b)` | Maximum |
| `clamp(x, min, max)` | Clamp to range |
| `sqrt(x)` | Square root |
| `cbrt(x)` | Cube root |
| `pow(base, exp)` | Power |
| `log(x)` | Natural logarithm |
| `log2(x)` | Base-2 logarithm |
| `log10(x)` | Base-10 logarithm |
| `sin(x)`, `cos(x)`, `tan(x)` | Trigonometric functions |
| `asin(x)`, `acos(x)`, `atan(x)` | Inverse trig |
| `atan2(y, x)` | Two-argument arctangent |
| `floor(x)`, `ceil(x)`, `round(x)` | Rounding |
| `gcd(a, b)` | Greatest common divisor |
| `lcm(a, b)` | Least common multiple |

---

### `flux.time`

Date, time, duration, and timer utilities.

| Type/Function | Description |
|---------------|-------------|
| `DateTime` | Date and time with timezone |
| `Date` | Calendar date |
| `Time` | Time of day |
| `Duration` | Time span |
| `Instant` | Monotonic timestamp (for measuring) |
| `DateTime.now()` | Current date/time |
| `Instant.now()` | Current monotonic time |
| `Duration.seconds(n)` | Create duration |
| `Duration.milliseconds(n)` | Create duration |
| `DateTime.parse(s, format)` | Parse from string |
| `DateTime.format(format)` | Format to string |
| `sleep(duration)` | Block current thread |

---

### `flux.string`

String utilities (extension methods on `String`).

| Method | Description |
|--------|-------------|
| `length -> Int` | Character count |
| `byte_length -> Int` | Byte count (UTF-8) |
| `is_empty() -> Bool` | Check if empty |
| `contains(sub) -> Bool` | Check for substring |
| `starts_with(s) -> Bool` | Prefix check |
| `ends_with(s) -> Bool` | Suffix check |
| `to_upper() -> String` | Uppercase |
| `to_lower() -> String` | Lowercase |
| `trim() -> String` | Strip whitespace |
| `split(sep) -> List<String>` | Split by separator |
| `replace(old, new) -> String` | Replace occurrences |
| `chars() -> Iterator<Char>` | Character iterator |
| `bytes() -> Iterator<Byte>` | Byte iterator |
| `repeat(n) -> String` | Repeat n times |
| `pad_left(width, char)` | Left-pad |
| `pad_right(width, char)` | Right-pad |
| `parse_int() -> Result<Int, ParseError>` | Parse integer |
| `parse_float() -> Result<Float64, ParseError>` | Parse float |

---

## Networking Modules

### `flux.net`

Low-level networking: TCP, UDP, DNS.

| Type | Description |
|------|-------------|
| `TcpListener` | TCP server socket |
| `TcpStream` | TCP client connection |
| `UdpSocket` | UDP socket |
| `IpAddr` | IP address (v4/v6) |
| `SocketAddr` | IP + port |
| `dns.lookup(host)` | DNS resolution |

### `flux.http`

HTTP client and server.

| Type | Description |
|------|-------------|
| `Client` | HTTP client |
| `Server` | HTTP server |
| `Request` | HTTP request |
| `Response` | HTTP response |
| `Status` | HTTP status codes |
| `Headers` | Header map |

```flux
// Client
let response = await http.get("https://api.example.com/data")
let data: MyType = response.json()?

// POST
let response = await http.post("https://api.example.com/data")
    .header("Content-Type", "application/json")
    .json({"key": "value"})
    .send()?
```

### `flux.networking`

High-level networking utilities.

| Function | Description |
|----------|-------------|
| `download(url, path)` | Download file |
| `upload(path, url)` | Upload file |
| `ping(host)` | ICMP ping |
| `port_scan(host, ports)` | Check open ports |

---

## Serialization Modules

### `flux.json`

JSON parsing and generation.

| Function | Description |
|----------|-------------|
| `parse<T>(s) -> Result<T, JsonError>` | Parse JSON string |
| `stringify(value) -> String` | Serialize to JSON |
| `stringify_pretty(value) -> String` | Pretty-printed JSON |
| `JsonValue` | Dynamic JSON value type |

### `flux.xml`

XML parsing and generation.

### `flux.yaml`

YAML parsing and generation.

---

## Security Modules

### `flux.crypto`

Cryptographic operations.

| Function | Description |
|----------|-------------|
| `sha256(data) -> Hash` | SHA-256 hash |
| `sha512(data) -> Hash` | SHA-512 hash |
| `md5(data) -> Hash` | MD5 hash (legacy) |
| `hmac_sha256(key, data)` | HMAC-SHA256 |
| `aes_encrypt(key, data)` | AES-256-GCM encrypt |
| `aes_decrypt(key, data)` | AES-256-GCM decrypt |
| `rsa_generate_keypair()` | Generate RSA key pair |
| `random_bytes(n) -> Bytes` | Cryptographic random bytes |
| `bcrypt_hash(password)` | Bcrypt password hash |
| `bcrypt_verify(password, hash)` | Verify bcrypt hash |
| `jwt.encode(claims, key)` | Create JWT |
| `jwt.decode(token, key)` | Verify and decode JWT |

### `flux.security`

Security utilities.

| Function | Description |
|----------|-------------|
| `sanitize_html(s)` | Remove dangerous HTML |
| `escape_sql(s)` | Escape SQL injection |
| `csrf_token()` | Generate CSRF token |
| `rate_limiter(config)` | Rate limiting |

---

## System Modules

### `flux.os`

Operating system interface.

| Function | Description |
|----------|-------------|
| `env(name) -> Option<String>` | Get environment variable |
| `set_env(name, value)` | Set environment variable |
| `args() -> List<String>` | Command-line arguments |
| `exit(code)` | Exit process |
| `pid() -> Int` | Current process ID |
| `cwd() -> String` | Current working directory |
| `home_dir() -> String` | User home directory |

### `flux.system`

System information.

| Function | Description |
|----------|-------------|
| `cpu_count() -> Int` | Number of CPU cores |
| `total_memory() -> Int` | Total RAM in bytes |
| `available_memory() -> Int` | Available RAM |
| `os_name() -> String` | OS name |
| `os_version() -> String` | OS version |
| `hostname() -> String` | Machine hostname |
| `arch() -> String` | CPU architecture |

### `flux.cli`

Command-line argument parsing and terminal utilities.

| Type | Description |
|------|-------------|
| `ArgParser` | Argument parser builder |
| `Command` | Subcommand definition |
| `Flag` | Boolean flag |
| `Option` | Named option with value |
| `Arg` | Positional argument |
| `Terminal` | Terminal manipulation (colors, cursor) |
| `ProgressBar` | Progress bar widget |
| `Table` | Table formatter |
| `Spinner` | Loading spinner |

---

## Concurrency Modules

### `flux.async`

Async runtime and utilities.

| Type | Description |
|------|-------------|
| `Future<T>` | Asynchronous computation |
| `Task` | Spawned async task handle |
| `TaskGroup<T>` | Group of concurrent tasks |
| `Runtime` | Async runtime |
| `Timer` | Async timer |
| `Interval` | Recurring timer |

### `flux.concurrent`

Synchronization primitives.

| Type | Description |
|------|-------------|
| `Mutex<T>` | Mutual exclusion lock |
| `RwLock<T>` | Reader-writer lock |
| `Semaphore` | Counting semaphore |
| `Barrier` | Thread barrier |
| `Channel<T>` | MPMC channel |
| `AtomicInt` | Atomic integer |
| `AtomicBool` | Atomic boolean |
| `OnceCell<T>` | Lazy initialization |

### `flux.parallel`

Parallel computation.

| Function | Description |
|----------|-------------|
| `par_iter(items)` | Parallel iterator |
| `par_map(items, fn)` | Parallel map |
| `par_filter(items, fn)` | Parallel filter |
| `par_reduce(items, fn)` | Parallel reduce |
| `par_sort(items)` | Parallel sort |

---

## Data Modules

### `flux.database`

Database access.

| Type | Description |
|------|-------------|
| `Connection` | Database connection |
| `Pool` | Connection pool |
| `Query` | SQL query builder |
| `Row` | Query result row |
| `Transaction` | Database transaction |

Supported databases: PostgreSQL, MySQL, SQLite, SQL Server.

### `flux.cloud`

Cloud service integrations.

| Module | Description |
|--------|-------------|
| `cloud.aws` | AWS SDK (S3, DynamoDB, Lambda, etc.) |
| `cloud.gcp` | Google Cloud SDK |
| `cloud.azure` | Azure SDK |
| `cloud.storage` | Unified cloud storage interface |

---

## Testing Module

### `flux.testing`

| Function | Description |
|----------|-------------|
| `assert(condition, message?)` | Assert truthfulness |
| `assert_eq(a, b, message?)` | Assert equality |
| `assert_ne(a, b, message?)` | Assert inequality |
| `assert_throws(fn, error_type?)` | Assert function panics |
| `assert_approx(a, b, epsilon)` | Assert approximate equality |
| `mock<T>() -> Mock<T>` | Create a mock |
| `spy(fn) -> Spy` | Create a spy |
| `fixture(name, setup, teardown)` | Test fixture |
| `benchmark(name, fn)` | Benchmark function |

---

## Media Modules

### `flux.graphics`

2D graphics, image manipulation.

### `flux.audio`

Audio playback, recording, processing.

### `flux.video`

Video playback, encoding, streaming.

---

## Domain Modules

### `flux.ai` / `flux.ml`

See [AI Framework](../frameworks/ai-framework.md).

### `flux.ui`

See [GUI Framework](../frameworks/gui-framework.md).

### `flux.web`

See [Web Framework](../frameworks/web-framework.md).

### `flux.game` / `flux.physics`

See [Game Engine](../frameworks/game-engine.md).
