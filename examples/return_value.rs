use trait_morph::morph;

#[morph(Send)]
pub trait DataProvider {
    async fn fetch_data(&self, id: u32) -> Result<String, String>;
}

struct MyProvider;

impl DataProvider for MyProvider {
    async fn fetch_data(&self, id: u32) -> Result<String, String> {
        Ok(format!("Data for {}", id))
    }
}

// Function to verify Send bound is satisfied on the Future
fn require_send_fut<T: Send>(_: &T) {}

#[tokio::main]
async fn main() {
    let provider = MyProvider;
    let fut = provider.fetch_data(123);

    // Check that the returned future is Send
    require_send_fut(&fut);

    match fut.await {
        Ok(data) => println!("{}", data),
        Err(e) => println!("Error: {}", e),
    }
}
