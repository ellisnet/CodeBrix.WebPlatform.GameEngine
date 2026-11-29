//! Small helpers on the browser (Rust only, through web-sys and js-sys): the clock, timers and animation frames to
//! wait on, the page's address, the console, the title, and blob addresses for composed pictures.

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

/// The page's window.
pub fn window() -> web_sys::Window {
    web_sys::window().expect("the frontend runs in a page")
}

/// performance.now(), in milliseconds.
pub fn now_ms() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

/// Waits for the next animation frame. While the page is hidden the browser draws no frames, so this waits until it
/// is visible again.
pub async fn next_frame() {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let _ = window().request_animation_frame(&resolve);
    });
    let _ = JsFuture::from(promise).await;
}

/// Waits `milliseconds` (a timer; it runs while the page is hidden, at the browser's slower pace).
pub async fn sleep_ms(milliseconds: f64) {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, milliseconds.max(0.0) as i32);
    });
    let _ = JsFuture::from(promise).await;
}

thread_local! {
    static START_QUERY: std::cell::OnceCell<String> = const { std::cell::OnceCell::new() };
}

/// Keeps the page's query string as it was when the application started (call it first thing in main: the router
/// rewrites the address to its route, which drops the query string).
pub fn keep_start_query() {
    START_QUERY.with(|q| {
        q.get_or_init(|| window().location().search().unwrap_or_default());
    });
}

/// The value of `name` in the page's query string at start-up ("" for a name given without a value); None when it
/// is absent.
pub fn query_value(name: &str) -> Option<String> {
    keep_start_query();
    let search = START_QUERY.with(|q| q.get().cloned().unwrap_or_default());
    search.trim_start_matches('?').split('&').find_map(|pair| {
        let mut parts = pair.splitn(2, '=');
        (parts.next() == Some(name)).then(|| parts.next().unwrap_or("").to_string())
    })
}

/// True when the query string names `name`.
pub fn query_flag(name: &str) -> bool {
    query_value(name).is_some()
}

/// Writes a line to the browser's console.
pub fn console_log(text: &str) {
    web_sys::console::log_1(&JsValue::from_str(text));
}

/// Sets the page's title (the browser's debugging endpoint reports it).
pub fn set_title(text: &str) {
    if let Some(document) = window().document() {
        document.set_title(text);
    }
}

/// The element of an id, once it is in the page.
pub fn element(id: &str) -> Option<web_sys::Element> {
    window().document()?.get_element_by_id(id)
}

/// A same-origin `blob:` address of SVG text (the cropped chrome pictures; the backend's CSP allows `blob:` images).
pub fn svg_blob_url(svg: &str) -> Option<String> {
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(svg));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("image/svg+xml");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
    web_sys::Url::create_object_url_with_blob(&blob).ok()
}

/// Reloads the page at an address of the same site (the self-test's second part).
pub fn reload_with_query(query: &str) {
    let location = window().location();
    let path = location.pathname().unwrap_or_else(|_| "/".to_string());
    let _ = location.assign(&format!("{path}{query}"));
}
