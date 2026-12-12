//! Form chrome — title bar, close button, and dragging for VB6 forms.
//!
//! This module creates the window-like chrome around VB6 form content:
//! a title bar with caption and close button, plus dragging support.
//!
//! # Architecture
//!
//! The chrome wraps the vb6runtime-rendered form DOM in a fixed-position
//! container that mimics a VB6 form window. It handles:
//! - Title bar rendering with form caption
//! - Close button that triggers WASM cleanup
//! - Mouse drag via mousedown/mousemove/mouseup on the title bar
//! - Z-index management for window focus
//!
//! # WASM Feature Gate
//!
//! This module is only compiled when the `wasm` feature is enabled.
//! It uses `web_sys` types that are only available on the `wasm32` target.

use std::cell::RefCell;
use std::collections::HashMap;

use wasm_bindgen::prelude::*;
use web_sys::{Element, HtmlElement, window};

thread_local! {
    static ACTIVE_DRAG: RefCell<Option<(u32, i32, i32, i32, i32)>> = RefCell::new(None);
}

thread_local! {
    static CHROME_ELEMENTS: RefCell<HashMap<u32, HtmlElement>> = RefCell::new(HashMap::new());
}

thread_local! {
    static Z_INDEX_COUNTER: RefCell<u32> = RefCell::new(101);
}

/// Create the form chrome wrapper element and attach it to the document body.
///
/// The wrapper contains:
/// - A title bar (`vb6-form-titlebar`) with caption text and close button
/// - A content area (`vb6-form-content`) that holds the rendered form DOM
///
/// # Arguments
///
/// * `caption` — The form caption to display in the title bar.
/// * `form_element` — The vb6runtime-rendered form DOM element.
/// * `wrapper_id` — The `id` attribute for the wrapper element.
/// * `left` — Initial left position in pixels.
/// * `top` — Initial top position in pixels.
/// * `width` — Form content area width in pixels.
/// * `height` — Form content area height in pixels.
///
/// # Returns
///
/// The chrome wrapper `HtmlElement` on success.
#[cfg(any(target_arch = "wasm32", feature = "wasm"))]
pub fn create_form_chrome(
    caption: &str,
    form_element: &Element,
    wrapper_id: &str,
    left: i32,
    top: i32,
    width: f32,
    height: f32,
) -> Result<HtmlElement, JsValue> {
    let doc = window()
        .ok_or_else(|| JsValue::from_str("no window"))?
        .document()
        .ok_or_else(|| JsValue::from_str("no document"))?;

    // Get next z-index and bring to front
    let z_index = Z_INDEX_COUNTER.with(|z| {
        let mut z = z.borrow_mut();
        *z += 1;
        *z
    });

    // Create the wrapper div
    let wrapper: HtmlElement = doc
        .create_element("div")
        .map_err(|e| JsValue::from(format!("create div: {:?}", e)))?
        .dyn_into::<HtmlElement>()
        .map_err(|_| JsValue::from_str("expected div"))?;
    wrapper.set_id(wrapper_id);
    wrapper.set_class_name("vb6-form-window");
    wrapper
        .set_attribute(
            "style",
            &format!(
                "left:{left}px;top:{top}px;width:{width}px;height:{height}px;z-index:{z_index};"
            ),
        )
        .map_err(|e| JsValue::from(format!("set style: {:?}", e)))?;

    // Create title bar
    let titlebar: HtmlElement = doc
        .create_element("div")
        .map_err(|e| JsValue::from(format!("create titlebar: {:?}", e)))?
        .dyn_into::<HtmlElement>()
        .map_err(|_| JsValue::from_str("expected div"))?;
    titlebar.set_class_name("vb6-form-titlebar");

    // Create title text
    let title_text: HtmlElement = doc
        .create_element("span")
        .map_err(|e| JsValue::from(format!("create title: {:?}", e)))?
        .dyn_into::<HtmlElement>()
        .map_err(|_| JsValue::from_str("expected span"))?;
    title_text.set_class_name("vb6-form-title");
    title_text.set_text_content(Some(caption));

    // Create close button
    let close_btn: HtmlElement = doc
        .create_element("button")
        .map_err(|e| JsValue::from(format!("create close btn: {:?}", e)))?
        .dyn_into::<HtmlElement>()
        .map_err(|_| JsValue::from_str("expected button"))?;
    close_btn.set_class_name("vb6-form-close");
    close_btn.set_text_content(Some("\u{2715}"));
    close_btn.set_attribute("title", "Close").ok();

    titlebar.append_child(&title_text).ok();
    titlebar.append_child(&close_btn).ok();

    // Create content area and move form element into it
    let content: HtmlElement = doc
        .create_element("div")
        .map_err(|e| JsValue::from(format!("create content: {:?}", e)))?
        .dyn_into::<HtmlElement>()
        .map_err(|_| JsValue::from_str("expected div"))?;
    content.set_class_name("vb6-form-content");
    content.append_child(form_element).ok();

    // Assemble the wrapper
    wrapper.append_child(&titlebar).ok();
    wrapper.append_child(&content).ok();

    // Ensure the wrapper is in the document body
    if let Some(body) = doc.body() {
        if wrapper.parent_node().is_none() {
            let _ = body.append_child(&wrapper);
        }
    }

    Ok(wrapper)
}

/// Attach event listeners to the title bar for dragging and the close button.
///
/// # Arguments
///
/// * `wrapper` — The chrome wrapper element (returned by [`create_form_chrome`]).
/// * `form_handle` — The VB6 form handle, used to identify the wrapper in drag handlers.
/// * `on_close_js` — A `JsValue` containing a JS function to call when close is clicked.
///
/// # Returns
///
/// The wrapper element's `id` attribute.
#[cfg(any(target_arch = "wasm32", feature = "wasm"))]
pub fn setup_chrome_events(
    wrapper: &HtmlElement,
    form_handle: u32,
    on_close_js: &JsValue,
) -> Result<String, JsValue> {
    let titlebar = wrapper
        .query_selector(".vb6-form-titlebar")
        .map_err(|e| JsValue::from(format!("query titlebar: {:?}", e)))?
        .ok_or_else(|| JsValue::from_str("titlebar not found"))?;

    let close_btn = wrapper
        .query_selector(".vb6-form-close")
        .map_err(|e| JsValue::from(format!("query close btn: {:?}", e)))?
        .ok_or_else(|| JsValue::from_str("close button not found"))?;

    // Store wrapper for drag handlers
    CHROME_ELEMENTS.with(|elements| {
        elements.borrow_mut().insert(form_handle, wrapper.clone());
    });

    // Close button handler — cast JsValue to Function for call0
    {
        use wasm_bindgen::JsCast;
        let on_close_fn = on_close_js
            .dyn_ref::<js_sys::Function>()
            .ok_or_else(|| JsValue::from_str("on_close is not a function"))?
            .clone();
        let wrapper = wrapper.clone();
        let clos = Closure::wrap(Box::new(move |_: web_sys::MouseEvent| {
            let _ = on_close_fn.call0(&JsValue::NULL);
            if let Some(parent) = wrapper.parent_node() {
                let _ = parent.remove_child(&wrapper);
            }
        }) as Box<dyn FnMut(web_sys::MouseEvent)>);
        close_btn
            .add_event_listener_with_callback("click", clos.as_ref().unchecked_ref())
            .map_err(|e| JsValue::from(format!("add close listener: {:?}", e)))?;
        clos.forget();
    }

    // Title bar mousedown → start drag
    {
        let wrapper = wrapper.clone();
        let handle = form_handle;
        let clos = Closure::wrap(Box::new(move |e: web_sys::MouseEvent| {
            // Skip if clicking close button
            if let Some(target) = e.target() {
                if let Some(el) = target.dyn_ref::<Element>() {
                    if el.class_name().contains("vb6-form-close") {
                        return;
                    }
                }
            }

            e.stop_propagation();

            let existing_style = wrapper.get_attribute("style").unwrap_or_default();
            let parts: Vec<(&str, &str)> = existing_style
                .split(';')
                .filter(|s| !s.trim().is_empty())
                .filter_map(|part| {
                    let mut iter = part.splitn(2, ':');
                    let key = iter.next()?.trim();
                    let val = iter.next()?;
                    if key.is_empty() {
                        None
                    } else {
                        Some((key, val))
                    }
                })
                .collect();

            // Parse numeric values by stripping 'px' suffix
            let orig_left = parts
                .iter()
                .find(|(k, _)| *k == "left")
                .map(|(_, v)| v.trim_end_matches("px").parse::<i32>().unwrap_or(0))
                .unwrap_or(0);
            let orig_top = parts
                .iter()
                .find(|(k, _)| *k == "top")
                .map(|(_, v)| v.trim_end_matches("px").parse::<i32>().unwrap_or(0))
                .unwrap_or(0);

            ACTIVE_DRAG.with(|state| {
                *state.borrow_mut() =
                    Some((handle, e.client_x(), e.client_y(), orig_left, orig_top));
            });

            // Bring to front — rebuild style with new z-index, skipping old one
            let z = Z_INDEX_COUNTER.with(|z| {
                let mut z = z.borrow_mut();
                *z += 1;
                *z
            });

            let mut new_parts: Vec<String> = Vec::new();
            for (k, v) in &parts {
                if *k != "z-index" {
                    new_parts.push(format!("{k}:{v}"));
                }
            }
            new_parts.push(format!("z-index:{z}"));
            let _ = wrapper.set_attribute("style", &new_parts.join(";"));
        }) as Box<dyn FnMut(web_sys::MouseEvent)>);
        titlebar
            .add_event_listener_with_callback("mousedown", clos.as_ref().unchecked_ref())
            .map_err(|e| JsValue::from(format!("add mousedown listener: {:?}", e)))?;
        clos.forget();
    }

    Ok(wrapper.id())
}

/// Register global document-level handlers for drag move and drag end.
///
/// Must be called once during initialization. After setup, drag events
/// on any form chrome title bar will be handled by these document-level
/// listeners via the active drag state.
#[cfg(any(target_arch = "wasm32", feature = "wasm"))]
pub fn register_global_drag_handler() {
    let doc = match window().and_then(|w| w.document()) {
        Some(d) => d,
        None => return,
    };

    // Mouse move → update drag position
    {
        let clos = Closure::wrap(Box::new(move |e: web_sys::MouseEvent| {
            ACTIVE_DRAG.with(|state| {
                if let Some((handle, start_x, start_y, orig_left, orig_top)) =
                    state.borrow().clone()
                {
                    CHROME_ELEMENTS.with(|elements| {
                        if let Some(wrapper) = elements.borrow().get(&handle) {
                            let dx = e.client_x() - start_x;
                            let dy = e.client_y() - start_y;
                            let new_left = orig_left + dx;
                            let new_top = orig_top + dy;

                            // Parse existing style into key-value pairs, update only left/top
                            let existing = wrapper.get_attribute("style").unwrap_or_default();
                            let mut pairs: Vec<(String, String)> = existing
                                .split(';')
                                .filter(|s| !s.trim().is_empty())
                                .filter_map(|part| {
                                    let mut iter = part.splitn(2, ':');
                                    let key = iter.next()?.trim();
                                    let val = iter.next()?;
                                    if key.is_empty() {
                                        None
                                    } else {
                                        Some((key.to_string(), val.to_string()))
                                    }
                                })
                                .collect();

                            // Remove old left/top
                            pairs.retain(|(k, _)| k != "left" && k != "top");
                            // Insert new left/top at the beginning
                            pairs.insert(0, ("left".to_string(), format!("{new_left}px")));
                            pairs.insert(1, ("top".to_string(), format!("{new_top}px")));

                            let new_style = pairs
                                .iter()
                                .map(|(k, v)| format!("{k}:{v}"))
                                .collect::<Vec<_>>()
                                .join(";");

                            let _ = wrapper.set_attribute("style", &new_style);
                        }
                    });
                }
            });
        }) as Box<dyn FnMut(web_sys::MouseEvent)>);
        let _ = doc
            .add_event_listener_with_callback_and_bool(
                "mousemove",
                clos.as_ref().unchecked_ref(),
                true,
            )
            .map_err(|e| JsValue::from(format!("add mousemove listener: {:?}", e)));
        clos.forget();
    }

    // Mouse up → end drag
    {
        let clos = Closure::wrap(Box::new(move |_e: web_sys::MouseEvent| {
            ACTIVE_DRAG.with(|state| {
                state.borrow_mut().take();
            });
        }) as Box<dyn FnMut(web_sys::MouseEvent)>);
        let _ = doc
            .add_event_listener_with_callback_and_bool(
                "mouseup",
                clos.as_ref().unchecked_ref(),
                true,
            )
            .map_err(|e| JsValue::from(format!("add mouseup listener: {:?}", e)));
        clos.forget();
    }
}

/// Remove a form chrome wrapper from the DOM and clean up references.
#[cfg(any(target_arch = "wasm32", feature = "wasm"))]
pub fn remove_chrome_element(form_handle: u32) {
    CHROME_ELEMENTS.with(|elements| {
        if let Some(wrapper) = elements.borrow_mut().remove(&form_handle) {
            if let Some(parent) = wrapper.parent_node() {
                let _ = parent.remove_child(&wrapper);
            }
        }
    });
}

/// Set the caption of a form chrome window.
#[cfg(any(target_arch = "wasm32", feature = "wasm"))]
pub fn set_chrome_caption(form_handle: u32, new_caption: &str) {
    CHROME_ELEMENTS.with(|elements| {
        if let Some(wrapper) = elements.borrow().get(&form_handle) {
            if let Ok(Some(title)) = wrapper.query_selector(".vb6-form-title") {
                let _ = title.set_text_content(Some(new_caption));
            }
        }
    });
}
