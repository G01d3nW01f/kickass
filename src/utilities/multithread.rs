use futures::{stream, StreamExt};
use std::sync::Arc;
use tokio::sync::Semaphore;

pub async fn for_each_bounded<T, F, Fut>(items: Vec<T>, limit: usize, f: F)
where T: Send + 'static, F: Fn(T) -> Fut + Send + Sync + 'static,
      Fut: std::future::Future<Output=()> + Send + 'static {
    let f = Arc::new(f);
    let permits = Arc::new(Semaphore::new(limit.max(1)));
    stream::iter(items).for_each_concurrent(limit.max(1), move |item| {
        let f = f.clone(); let permits = permits.clone();
        async move {
            let _permit = permits.acquire_owned().await.ok();
            f(item).await;
        }
    }).await;
}
