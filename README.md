# trait-morph

A lightweight procedural macro to transform `async fn` in traits into `-> impl Future` with explicit bounds.

This crate provides an alternative to `async-trait` that avoids boxing (dynamic dispatch) by leveraging **Return Position Impl Trait In Trait (RPITIT)**. It allows you to specify bounds like `Send`, `Sync`, or no bounds at all for the returned futures.

## Features

- **Zero-Cost Abstractions**: Uses `impl Future` instead of `Box<dyn Future>`, avoiding heap allocations for futures.
- **Explicit Bounds**: Easily specify `Send`, `Sync`, `'static`, or other bounds for the returned future.
- **Static Dispatch**: ideal for high-performance generic code where dynamic dispatch is not required.
- **Simple Usage**: Just add the `#[morph]` attribute to your trait.
- **Standard Compatible**: Works with standard async syntax and requires Rust 1.75+.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
trait-morph = "0.1.0"
```

## Usage

### Basic Usage (Send)

To require `Send` (common for multi-threaded executors like Tokio), specify it as an argument:

```rust
use trait_morph::morph;

#[morph(Send)]
pub trait GreetingService {
    async fn greet(&self, name: String) -> String;
}

struct MyGreeter;

impl GreetingService for MyGreeter {
    async fn greet(&self, name: String) -> String {
        format!("Hello, {}!", name)
    }
}
```

This expands roughly to:

```rust
pub trait GreetingService {
    fn greet(&self, name: String) -> impl std::future::Future<Output = String> + Send;
}
```

### Multiple Bounds

You can specify multiple bounds using the `+` syntax:

```rust
use trait_morph::morph;

#[morph(Send + Sync)]
trait Worker {
    async fn do_work(&self);
}
```

### No Bounds (Local Futures)

If your future is not `Send` (e.g., uses `Rc`), simply omit the arguments. This is equivalent to returning an `impl Future` without extra bounds.

```rust
use std::rc::Rc;
use trait_morph::morph;

#[morph]
trait LocalWorker {
    async fn work(&self);
}

struct MyLocalWorker {
    // Rc<T> is !Send
    data: Rc<i32>,
}

impl LocalWorker for MyLocalWorker {
    async fn work(&self) {
        println!("Working with !Send data (Rc): {}", self.data);
    }
}
```

## Comparison with `async-trait`

| Feature | `async-trait` | `trait-morph` |
| :--- | :--- | :--- |
| **Return Type** | `Box<dyn Future<Output = T> + Send>` | `impl Future<Output = T> + Bounds` |
| **Allocation** | Heap allocation (Box) | Zero allocation (Stack/Inline state machine) |
| **Dispatch** | Dynamic (allows `dyn Trait`) | Static (generics only, `NOT` object safe) |
| **Performance** | Slower (allocation + vtable) | Faster (monomorphized) |
| **Flexibility** | flexible bounds configuration | Explicit bounds via macro args |

**When to use `trait-morph`:**
- You care about performance and want to avoid boxing.
- You use the trait with generics (e.g., `fn run<S: Service>(s: S)`).
- You are on Rust 1.75+ (stable RPITIT).

**When to use `async-trait`:**
- You need to use the trait as a trait object (e.g., `Box<dyn Service>`).
- You are on an older Rust version.

## How it Works

The macro transforms an async trait method:

```rust
#[morph(Send)]
trait MyTrait {
    async fn foo(&self) -> i32;
}
```

into an ordinary trait method returning `impl Future`. It also handles default implementations by wrapping the body in an `async move` block:

```rust
trait MyTrait {
    // The macro desugars the return type and bounds
    fn foo(&self) -> impl std::future::Future<Output = i32> + Send;
}
```

This allows the compiler to statically dispatch the future without boxing, while still enforcing that the future satisfies the required bounds (e.g., `Send` for multi-threaded use).

## License

Licensed under either of

 * Apache License, Version 2.0
   ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license
   ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
