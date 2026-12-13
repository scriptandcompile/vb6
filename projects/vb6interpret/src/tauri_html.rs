//! Embedded HTML content for the Tauri webview.
//!
//! This module builds the full HTML page served to the Tauri webview when
//! running a VB6 form application. The page is served over a registered
//! custom URI scheme protocol (see `main.rs::launch_tauri`), which lets the
//! webview load a real document instead of an `about:blank` shell:
//!
//! - The page gets a proper origin (e.g. `vb6://localhost`), so Tauri
//!   classifies it as a local origin and injects its IPC init scripts.
//! - The VB6 form HTML is present in the document before any script runs, so
//!   the window is never blank.
//! - IPC uses `window.__TAURI_INTERNALS__.invoke`, which is injected into
//!   every webview unconditionally (it does not depend on `withGlobalTauri`).

#[cfg(feature = "tauri")]
/// Build the complete HTML page shown in the Tauri webview for a form project.
///
/// `form_html` is the rendered VB6 control markup (injected directly into
/// `<body>` so the form is visible before any script runs), `css` is the bare
/// VB6 stylesheet, `form_name`/`form_caption`/`engine_handle`/`form_handle`
/// are exposed to the inline script so it can auto-attach event bindings and
/// dispatch events over IPC. The form handle is used to look up the form's
/// natural dimensions for sizing the body.
pub fn build_page(
    form_html: &str,
    css: &str,
    form_name: &str,
    form_caption: &str,
    engine_handle: u32,
    form_handle: u32,
) -> String {
    let form_name_json = serde_json::to_string(form_name).unwrap_or_else(|_| "\"\"".into());
    let engine_handle = engine_handle.to_string();

    let title = if form_caption.is_empty() {
        "VB6Interpret".to_string()
    } else {
        form_caption.to_string()
    };

    format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>{title}</title>
    <style>
{css}
    </style>
</head>
<body>{form_html}</body>
    <script>
    (function () {{
        'use strict';

        var invoke = function (cmd, args) {{
            var internals = window.__TAURI_INTERNALS__;
            return internals ? internals.invoke(cmd, args || {{}}) : Promise.reject('__TAURI_INTERNALS__ missing');
        }};

        window.__vb6FormName__ = {form_name_json};
        window.__vb6EngineHandle__ = {engine_handle};
        window.__vb6FormHandle__ = {form_handle};

        // updateForm: re-render a form by handle.
        window.updateForm = function (handle) {{
            // A re-render replaces the page: keep the focused control (and
            // its caret, for a TextBox) or typing through a `Change` event
            // that re-renders would blur the box.
            var active = document.activeElement;
            var focusId = active && active.id ? active.id : null;
            var caret = null;
            if (focusId) {{
                try {{
                    caret = [active.selectionStart, active.selectionEnd];
                }} catch (e) {{
                    caret = null;
                }}
            }}
            return invoke('update_form', {{ handle: handle }})
                .then(function (html) {{
                    document.body.innerHTML = html;
                    var attached = window._vb6AutoAttach();
                    if (focusId) {{
                        var again = document.getElementById(focusId);
                        if (again) {{
                            again.focus();
                            if (caret && again.setSelectionRange) {{
                                try {{
                                    again.setSelectionRange(caret[0], caret[1]);
                                }} catch (e) {{}}
                            }}
                        }}
                    }}
                    return attached;
                }})
                .catch(function (e) {{
                    console.error('Update error:', e);
                }});
        }};

        // attachFormEvents: attach DOM event listeners to rendered controls.
        window.attachFormEvents = function (engineHandle, formHandle, bindings) {{
            if (!bindings || bindings.length === 0) return;
            bindings.forEach(function (binding) {{
                var el = document.getElementById(binding.control);
                if (!el) return;
                // Re-attaching (e.g. after a re-render) must not stack duplicate
                // listeners on the same element.
                var key = '__vb6Handler_' + binding.procedure;
                if (el[key]) {{
                    el.removeEventListener(window._vb6ToDomEvent(binding.event), el[key]);
                    delete el[key];
                }}
                el[key] = function () {{
                    if (el.disabled) return;
                    // Push user-edited values into the interpreter before
                    // the event runs: the handler body reads `Text1.Text`,
                    // `chkX.Value`, etc. Captioned checkboxes/radios render
                    // as <label id="…"> with the toggle input inside, so the
                    // control name is the label's id.
                    var syncs = [];
                    document.querySelectorAll(
                        'input[type="text"], input[type="password"], textarea'
                    ).forEach(function (inp) {{
                        if (!inp.id) return;
                        syncs.push(invoke('set_control_value', {{
                            engineHandle: engineHandle,
                            control: inp.id,
                            property: 'Text',
                            value: inp.value
                        }}));
                    }});
                    document.querySelectorAll(
                        'label[id] input[type="checkbox"], label[id] input[type="radio"]'
                    ).forEach(function (inp) {{
                        var label = inp.closest('label');
                        if (!label || !label.id) return;
                        // CheckBox.Value is 0/1/2 (vbUnchecked/vbChecked/vbGrayed);
                        // OptionButton.Value is a Boolean.
                        var value = inp.checked ? 'True' : 'False';
                        if (inp.type === 'checkbox') {{
                            value = inp.indeterminate ? '2' : inp.checked ? '1' : '0';
                        }}
                        syncs.push(invoke('set_control_value', {{
                            engineHandle: engineHandle,
                            control: label.id,
                            property: 'Value',
                            value: value
                        }}));
                    }});
                    Promise.all(syncs).then(function () {{
                        return invoke('form_event', {{
                            engineHandle: engineHandle,
                            control: binding.control,
                            event: binding.event
                        }});
                    }})
                        .then(function (result) {{
                            if (result.status !== 'Handled') console.log('Program terminated');
                            // The handler may have written control properties
                            // (lblStatus.Caption = ...): replay them onto the
                            // layout model, then re-render the visible form.
                            return invoke('flush_control_updates', {{
                                engineHandle: engineHandle,
                                formHandle: formHandle
                            }});
                        }})
                        .then(function (changed) {{
                            if (changed) return window.updateForm(formHandle);
                        }})
                        .catch(function (err) {{
                            console.error('Event error:', err);
                        }});
                }};
                // A captioned CheckBox/OptionButton renders as
                // <label id="…"><input type="checkbox">…</label>: a click on the
                // caption fires both the bubbling click and one the browser
                // forwards to the inner input, so a listener on the label runs
                // twice per click. Bind the input — every click path lands on
                // it exactly once.
                var clickTarget = el;
                if (el.tagName === 'LABEL') {{
                    var toggle = el.querySelector('input[type="checkbox"], input[type="radio"]');
                    if (toggle) clickTarget = toggle;
                }}
                clickTarget.addEventListener(window._vb6ToDomEvent(binding.event), el[key]);
            }});
        }};

        // Map VB6 event names to DOM event names.
        window._vb6ToDomEvent = function (vb6Event) {{
            var map = {{
                'Click': 'click',
                'DblClick': 'dblclick',
                'MouseDown': 'mousedown',
                'MouseMove': 'mousemove',
                'MouseUp': 'mouseup',
                'Change': 'input',
                'GotFocus': 'focus',
                'LostFocus': 'blur',
                'KeyPress': 'keypress',
                'KeyDown': 'keydown',
                'KeyUp': 'keyup',
                'DragDrop': 'drop',
                'DragOver': 'dragover',
                'Paint': 'paint',
            }};
            return map[vb6Event] || 'click';
        }};

        // Auto-attach event bindings once form and engine are set.
        window._vb6AutoAttach = function () {{
            if (window.__vb6FormHandle__ === undefined) return;
            return invoke('form_event_bindings', {{
                formHandle: window.__vb6FormHandle__
            }})
                .then(function (bindings) {{
                    return window.attachFormEvents(
                        window.__vb6EngineHandle__,
                        window.__vb6FormHandle__,
                        bindings
                    );
                }})
                .catch(function (err) {{
                    console.error('Event attach error:', err);
                }});
        }};

        // Start the project (merges procedures and fires Form_Load), then wire
        // up control event bindings. run_project resolves only after startup
        // completes, so handlers exist before any user interaction.
        window._vb6StartProject = function () {{
            return invoke('run_project', {{ engineHandle: window.__vb6EngineHandle__ }})
                .then(function (res) {{
                    if (!res) throw new Error('engine not found');
                    if (!res.started) throw new Error(res.error || 'project failed to start');
                }})
                .catch(function (err) {{
                    console.error('Startup error:', err);
                }})
                .then(function () {{
                    // `Form_Load` may have written control properties: replay
                    // them onto the layout model and re-render before the form
                    // becomes interactive, so the visible form matches.
                    return invoke('flush_control_updates', {{
                        engineHandle: window.__vb6EngineHandle__,
                        formHandle: window.__vb6FormHandle__
                    }});
                }})
                .then(function () {{
                    return window.updateForm(window.__vb6FormHandle__);
                }})
                .then(function () {{
                    return window._vb6AutoAttach();
                }});
        }};

        window._vb6StartProject();

        // Wire up Enter key to trigger default button, Escape to trigger cancel button.
        document.addEventListener('keydown', function (e) {{
            if (e.key === 'Enter') {{
                var defaultBtn = document.querySelector('[autofocus], [data-default="true"]');
                if (defaultBtn && !defaultBtn.disabled) {{
                    defaultBtn.click();
                    e.preventDefault();
                }}
            }}
            if (e.key === 'Escape') {{
                var cancelBtn = document.querySelector('[data-cancel="true"]');
                if (cancelBtn && !cancelBtn.disabled) {{
                    cancelBtn.click();
                    e.preventDefault();
                }}
    }})();
    </script>
</body>
</html>"#
    )
}
