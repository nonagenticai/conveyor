import init from "/pkg/conveyor-web.js";
// cargo-leptos names the binary `conveyor-web.wasm`; wasm-bindgen's default URL guesses
// `conveyor-web_bg.wasm`. Pass the real path explicitly.
init({ module_or_path: "/pkg/conveyor-web.wasm" });
