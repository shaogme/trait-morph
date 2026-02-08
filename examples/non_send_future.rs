use std::rc::Rc;
use trait_morph::morph;

// By omitting any bounds in the attribute (e.g. no `Send`),
// the returned future is not required to be `Send`.
// This corresponds to `#[async_trait(?Send)]`.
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
        // We can use !Send types freely here
        println!("Working with !Send data (Rc): {}", self.data);
    }
}


#[tokio::main(flavor = "current_thread")]
async fn main() {
    let worker = MyLocalWorker { data: Rc::new(123) };

    let future = worker.work();

    // Uncommenting the next line would cause a compile error:
    // "future cannot be sent between threads safely"
    // assert_send(&future);

    future.await;
    println!("Done working locally!");
}
