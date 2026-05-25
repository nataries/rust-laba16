// Задание 1
//use wasm_bindgen::prelude::*;

// #[wasm_bindgen]
// pub fn sum(a: i32, b: i32) -> i32 {
//     a + b
// }

//Задание 3
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().expect("window не найден");
    let document = window.document().expect("document не найден");
    let body = document.body().expect("body не найден");

    let paragraph = document.create_element("p")?;
    paragraph.set_text_content(Some("Код был выполнен из Rust/WebAssembly"));

    body.append_child(&paragraph)?;

    Ok(())
}