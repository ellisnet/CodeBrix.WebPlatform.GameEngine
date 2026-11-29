//! Assets in the browser: [`BrowserImageDecoder`] (the engine's image seam over the canvas
//! crate's PNG / JPEG decoders) and [`load_assets`], the asynchronous loading helper: it runs an
//! [`AssetLoader`] to the end with the GAME's fetch closure (its generated client calls - the
//! engine never fetches), several downloads at once, and reports progress for a loading screen.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use super::audio::LocalFuture;
use crate::assets::{AssetLoader, AssetRequest, DecodedPixels, ImageDecoder, LoadProgress};
use crate::error::EngineError;

/// The engine's [`ImageDecoder`] over `codebrix_webgpu::decode_image` (PNG and JPEG, told apart
/// by their first bytes; the pixel contract out).
#[derive(Clone, Copy, Debug, Default)]
pub struct BrowserImageDecoder;

impl ImageDecoder for BrowserImageDecoder {
    fn decode(&mut self, bytes: &[u8]) -> Result<DecodedPixels, EngineError> {
        let image = codebrix_webgpu::decode_image(bytes).map_err(|e| EngineError::format("image", e))?;
        DecodedPixels::new(image.width, image.height, image.rgba)
    }
}

/// The game's fetch of one asset (its generated client call), by the loader's request.
pub type AssetFetch = Rc<dyn Fn(AssetRequest) -> LocalFuture<Result<Vec<u8>, String>>>;

/// Wraps a plain async closure as an [`AssetFetch`].
pub fn asset_fetch<F, R>(fetch: F) -> AssetFetch
where
    F: Fn(AssetRequest) -> R + 'static,
    R: Future<Output = Result<Vec<u8>, String>> + 'static,
{
    Rc::new(move |r| Box::pin(fetch(r)))
}

#[derive(Default)]
struct SignalState {
    count: u64,
    waker: Option<Waker>,
}

/// Counts finished downloads and wakes the loading loop.
#[derive(Clone, Default)]
struct Signal(Rc<RefCell<SignalState>>);

impl Signal {
    fn raise(&self) {
        let mut s = self.0.borrow_mut();
        s.count += 1;
        if let Some(w) = s.waker.take() {
            w.wake();
        }
    }

    fn wait_past(&self, seen: u64) -> WaitPast {
        WaitPast { signal: self.clone(), seen }
    }

    fn count(&self) -> u64 {
        self.0.borrow().count
    }
}

struct WaitPast {
    signal: Signal,
    seen: u64,
}

impl Future for WaitPast {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut s = self.signal.0.borrow_mut();
        if s.count > self.seen {
            Poll::Ready(())
        } else {
            s.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

/// Runs the loader to the end: every queued entry is fetched with `fetch` (as many at once as
/// the loader allows), its bytes provided or its failure recorded, and `on_progress` told after
/// each one finishes (and once at the start). The bytes stay in the loader
/// (`take_bytes(key)`); the final progress is returned.
pub async fn load_assets(loader: Rc<RefCell<AssetLoader>>, fetch: AssetFetch, mut on_progress: impl FnMut(LoadProgress)) -> LoadProgress {
    let signal = Signal::default();
    let mut in_flight = 0usize;
    // The borrow ends before `on_progress` runs: a loading screen may take bytes from the loader
    // (or retry, or read its events) in it.
    let progress = loader.borrow().progress();
    on_progress(progress);
    loop {
        let requests = loader.borrow_mut().next_requests();
        for request in requests {
            in_flight += 1;
            let (loader, fetch, signal) = (loader.clone(), fetch.clone(), signal.clone());
            wasm_bindgen_futures::spawn_local(async move {
                let key = request.key.clone();
                let result = fetch(request).await;
                {
                    let mut l = loader.borrow_mut();
                    let _ = match result {
                        Ok(bytes) => l.provide(&key, bytes),
                        Err(message) => l.fail(&key, &message),
                    };
                }
                signal.raise();
            });
        }
        if in_flight == 0 || loader.borrow().is_complete() {
            break;
        }
        let seen = signal.count();
        signal.wait_past(seen).await;
        let finished = (signal.count() - seen) as usize;
        in_flight = in_flight.saturating_sub(finished);
        let progress = loader.borrow().progress();
        on_progress(progress);
    }
    let progress = loader.borrow().progress();
    on_progress(progress);
    progress
}
