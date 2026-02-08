use trait_morph::morph;

#[morph(Send)]
trait GreetingService {
    async fn greet(&self, name: String) -> String;
}

struct MyGreeter;

impl GreetingService for MyGreeter {
    async fn greet(&self, name: String) -> String {
        format!("Hello, {}!", name)
    }
}

// Function to verify Send bound is satisfied
fn require_send<T: Send>(_: &T) {}

#[tokio::main]
async fn main() {
    let greeter = MyGreeter;

    // Test direct call
    let response = greeter.greet("World".to_string()).await;
    println!("{}", response);

    // Test that the returned future is Send
    let future = greeter.greet("Rust".to_string());
    require_send(&future);
    println!("Future is Send!");

    let _ = future.await;
}
