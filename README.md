# trait-morph

A lightweight procedural macro to transform `async fn` in traits into `-> impl Future` with explicit bounds.

This crate provides an alternative to `async-trait` that avoids boxing (dynamic dispatch) by leveraging **Return Position Impl Trait In Trait (RPITIT)**. It allows you to specify bounds like `Send`, `Sync`, or no bounds at all for the returned futures.

## Features

- **Zero-Cost Abstractions**: Uses `impl Future` instead of `Box<dyn Future>`, avoiding heap allocations.
- **Flexible Bounds**: Easily specify `Send`, `Sync`, `'static`, or other bounds for the returned future.
- **Simple Usage**: Just add `#[morph]` attribute to your trait.
- **Compatible**: Works with standard async syntax.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
trait-morph = "0.1.0"
```

## Usage

### Basic Usage

By default, applying `#[morph]` without arguments behaves similarly to `async_trait(?Send)`, but without boxing. To require `Send` (common for multi-threaded executors like Tokio), specify it as an argument:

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

## How it Works

The macro transforms an async trait method:

```rust
#[morph(Send)]
trait MyTrait {
    async fn foo(&self) -> i32;
}
```

into an ordinary trait method returning `impl Future`:

```rust
// The macro also adds the bounds to the trait itself (supertraits)
trait MyTrait: Send {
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
