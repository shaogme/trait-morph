use trait_morph::morph;

#[morph(Send + Sync)]
trait Worker {
    async fn do_work(&self);
}

struct MyWorker;

impl Worker for MyWorker {
    async fn do_work(&self) {
        println!("Working...");
    }
}

fn require_sync<T: Sync>(_: &T) {}
fn require_send<T: Send>(_: &T) {}

#[tokio::main]
async fn main() {
    let worker = MyWorker;
    let fut = worker.do_work();

    // Check that the future is Send (from morph)
    require_send(&fut);

    // Check that the future is Sync (from morph)
    require_sync(&fut);

    fut.await;
    println!("Work done.");
}
