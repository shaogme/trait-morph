use trait_morph::morph;

#[morph(Send)]
trait DefaultService {
    async fn hello(&self) -> String {
        "Hello from default implementation!".to_string()
    }

    async fn custom(&self) -> String;
}

struct MyService;

impl DefaultService for MyService {
    async fn custom(&self) -> String {
        "Hello from custom implementation!".to_string()
    }
}

#[tokio::main]
async fn main() {
    let service = MyService;

    // Test default implementation
    println!("{}", service.hello().await);

    // Test custom implementation
    println!("{}", service.custom().await);
}
