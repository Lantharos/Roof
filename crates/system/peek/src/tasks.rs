use std::future::Future;

use async_executor::{Executor, Task};

static TASKS: Executor<'static> = Executor::new();

pub(crate) fn spawn<T: Send + 'static>(
    future: impl Future<Output = T> + Send + 'static,
) -> Task<T> {
    TASKS.spawn(future)
}

pub(crate) async fn run<T>(future: impl Future<Output = T>) -> T {
    TASKS.run(future).await
}
