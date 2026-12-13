/**
 * FormWindowManager — thin playground wrapper for VB6 form chrome managed by WASM.
 *
 * The WASM renderer (vb6runtime) creates and manages the form window chrome:
 * title bar, close button, dragging, z-index, and positioning.
 *
 * This module handles:
 * - Initializing the global drag handler (once)
 * - Creating containers and calling WASM show_form_with_chrome
 * - Attaching event bindings to controls in the form content area
 * - Dispatching control events to WASM
 * - Cleaning up forms via unload_form
 */

let formManager;

class FormWindowManager {
    constructor() {
        this.windows = new Map();
        this._containerIndex = 0;
    }

    async init() {
        window.init_form_drag();
    }

    async showForm(formBytes, stateHandle = null) {
        const containerId = `vb6-container-${this._containerIndex++}`;

        // Create the container div
        const container = document.createElement('div');
        container.id = containerId;

        // Verify element exists before calling WASM
        if (!document.getElementById(containerId)) {
            document.body.appendChild(container);
        }

        // Call WASM to show form with chrome wrapper
        const handle = await window.show_form_with_chrome(formBytes, containerId);

        const bindings = await window.get_form_procedures(handle);

        const win = new FormWindow(container, bindings, stateHandle, containerId, handle);
        this.windows.set(handle, win);

        this._wireUnload(handle, stateHandle);

        // `Form_Load` ran during `run_project`, before this DOM existed, so
        // its control-property writes are still pending in the interpreter:
        // drain them onto the just-rendered form.
        win.pullControlUpdates();

        return { handle, bindings, containerId };
    }

    _wireUnload(handle, stateHandle) {
        if (stateHandle === null) return;
        // The WASM-rendered chrome wrapper owns the close button, but the
        // interpreter session must run Form_Unload when the form closes.
        // The WASM close handler removes the chrome; our listener runs in
        // the same click dispatch, so the unload event still reaches WASM.
        const chrome = document.getElementById(`vb6-chrome-${handle}`);
        const closeBtn = chrome && chrome.querySelector('.vb6-form-close');
        if (!closeBtn) return;
        closeBtn.addEventListener('click', () => {
            try {
                const result = this.dispatchEvent(stateHandle, 'Form', 'Unload');
                if (window.renderOutput) {
                    window.renderOutput(result);
                }
            } catch (e) {
                console.error('form-windows: Form_Unload dispatch failed:', e);
            }
        });
    }

    unloadForm(handle, containerId) {
        const win = this.windows.get(handle);
        if (win) {
            win.destroy();
            this.windows.delete(handle);
        }
        window.unload_form(handle, containerId);
    }

    dispatchEvent(stateHandle, controlName, eventName) {
        return window.form_event(stateHandle, controlName, eventName);
    }
}

class FormWindow {
    constructor(contentEl, bindings = [], stateHandle = null, containerId = 'vb6-container', formHandle = null) {
        this.bindings = bindings;
        this.stateHandle = stateHandle;
        this.containerId = containerId;
        this.formHandle = formHandle;

        this._attachBindings(contentEl);
    }

    _attachBindings(contentEl) {
        // show_form_with_chrome moves the rendered form DOM into the chrome
        // wrapper (id `vb6-chrome-{formHandle}`) on document.body, leaving the
        // playground container empty. Query the wrapper so the control ids are
        // found; fall back to the container when there is no chrome wrapper.
        const root =
            (this.formHandle !== null &&
                document.getElementById(`vb6-chrome-${this.formHandle}`)) ||
            contentEl;
        this._root = root;

        for (const binding of this.bindings) {
            const control = binding.get('control');
            const event = binding.get('event');
            const el = root.querySelector('[id="' + control + '"]');
            if (!el) continue;

            // A captioned CheckBox/OptionButton renders as
            // <label id="…"><input type="checkbox">…</label>. A click on the
            // caption produces both the bubbling click and a click the browser
            // forwards to the inner input: a listener on the label fires twice
            // per user click. Bind the input instead — every click path lands
            // on it exactly once.
            const toggle =
                el.tagName === 'LABEL'
                    ? el.querySelector('input[type="checkbox"], input[type="radio"]')
                    : null;
            const target = toggle || el;

            const handler = () => {
                if (el.disabled) return;
                if (this.stateHandle === null) return;
                this._syncControlValues();
                try {
                    const result = formManager.dispatchEvent(
                        this.stateHandle,
                        control,
                        event
                    );
                    if (window.renderOutput) {
                        window.renderOutput(result);
                    }
                } catch (e) {
                    console.error('form-windows: error dispatching event:', e);
                    if (window.renderOutput) {
                        window.renderOutput({
                            successful: false,
                            output_text: '',
                            output_lines: [],
                            steps: 0,
                            terminated: false,
                            error: { message: e.message ?? 'Execution failed.' },
                            debug: {
                                current_steps: 0,
                                current_line: 1,
                                current_procedure: null,
                                stack_depth: 0,
                                globals: [],
                                locals: [],
                                cursor: null
                            }
                        });
                    }
                }
                // The event handler may have written control properties
                // (`lblStatus.Caption = ...`): patch the DOM from the
                // interpreter's control snapshot.
                this.pullControlUpdates();
            };

            const eventName = this._toDomEvent(event);
            target.addEventListener(eventName, handler);
        }
    }

    _syncControlValues() {
        // Push current DOM text values into the interpreter's control
        // snapshot so `Text1.Text` sees what the user actually typed.
        if (this.stateHandle === null || typeof window.set_control_value !== 'function') {
            return;
        }
        const root = this._root;
        if (!root) return;
        const inputs = root.querySelectorAll('input[type="text"], input[type="password"], textarea');
        for (const input of inputs) {
            if (!input.id) continue;
            try {
                window.set_control_value(this.stateHandle, input.id, 'Text', input.value);
            } catch (e) {
                console.error('form-windows: control value sync failed:', e);
            }
        }
        // Captioned CheckBox/OptionButton: <label id="…"> wraps the toggle
        // input, whose state is what `chkX.Value` reads in event handlers.
        const toggles = root.querySelectorAll(
            'label[id] input[type="checkbox"], label[id] input[type="radio"]'
        );
        for (const toggle of toggles) {
            const label = toggle.closest('label');
            if (!label || !label.id) continue;
            // CheckBox.Value is 0/1/2 (vbUnchecked/vbChecked/vbGrayed);
            // OptionButton.Value is a Boolean.
            let value = toggle.checked ? 'True' : 'False';
            if (toggle.type === 'checkbox') {
                value = toggle.indeterminate ? '2' : toggle.checked ? '1' : '0';
            }
            try {
                window.set_control_value(this.stateHandle, label.id, 'Value', value);
            } catch (e) {
                console.error('form-windows: control value sync failed:', e);
            }
        }
    }

    pullControlUpdates() {
        if (this.stateHandle === null || typeof window.take_control_updates !== 'function') {
            return;
        }
        const root = this._root;
        if (!root) return;
        let updates;
        try {
            updates = window.take_control_updates(this.stateHandle);
        } catch (e) {
            console.error('form-windows: control update drain failed:', e);
            return;
        }
        if (!updates) return;
        for (const { control, property, value } of updates) {
            const el = this._findById(root, control);
            if (el) this._setDomProperty(el, property, value);
        }
    }

    _findById(root, lowercasedId) {
        const matches = root.matches && root.matches('[id]') ? [root] : [];
        for (const el of root.querySelectorAll('[id]')) matches.push(el);
        return matches.find((el) => el.id.toLowerCase() === lowercasedId) || null;
    }

    _setDomProperty(el, property, value) {
        switch (property) {
            case 'caption':
                if (el.classList && el.classList.contains('vb6-checkbox')) {
                    const caption = el.querySelector('span');
                    if (caption) {
                        caption.textContent = value;
                    } else {
                        el.textContent = value;
                    }
                } else {
                    el.textContent = value;
                }
                break;
            case 'text':
            case 'value':
                // A CheckBox/OptionButton snapshot `Value` (0/1/2 numerics or
                // booleans) lands on the label: reflect it onto the inner
                // toggle input instead of overwriting the caption text.
                if (el.tagName === 'LABEL') {
                    const toggle = el.querySelector('input[type="checkbox"], input[type="radio"]');
                    if (toggle) {
                        const grayed = value === '2' || value === 'Grayed';
                        toggle.indeterminate = grayed;
                        toggle.checked = value === '1' || value === 'True';
                    }
                } else if ('value' in el) {
                    el.value = value;
                } else {
                    el.textContent = value;
                }
                break;
            case 'enabled':
                el.disabled = value === 'False';
                break;
            case 'visible':
                el.style.display = value === 'False' ? 'none' : '';
                break;
            case 'list':
                // `AddItem`/`Clear` re-sends the whole option list of a
                // ComboBox/ListBox, items joined with newlines; an empty
                // value means an empty list.
                if (el.tagName === 'SELECT') {
                    el.innerHTML = '';
                    for (const item of value === '' ? [] : value.split('\n')) {
                        const option = document.createElement('option');
                        option.textContent = item;
                        el.appendChild(option);
                    }
                }
                break;
            default:
                break;
        }
    }

    _toDomEvent(vb6Event) {
        const map = {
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
        };
        return map[vb6Event] || 'click';
    }

    async destroy() {
        // Clean up event listeners by replacing the content element
        const container = document.getElementById(this.containerId);
        if (container && container.parentNode) {
            // Remove the old container entirely (chrome wrapper will also be removed by WASM)
            container.parentNode.removeChild(container);
        }

        // The chrome wrapper (created by WASM) is separate from the container.
        // It's identified by the form handle and will be cleaned up when
        // destroy_form_window is called, but since show_form_with_chrome
        // doesn't use destroy_form_window, we need to clean up the chrome manually.
        //
        // The chrome wrapper has id="vb6-chrome-{handle}".
        const chromeEl = document.getElementById(`vb6-chrome-${this.formHandle}`);
        if (chromeEl && chromeEl.parentNode) {
            chromeEl.parentNode.removeChild(chromeEl);
        }
    }
}

document.addEventListener('DOMContentLoaded', () => {
    window.formManager = new FormWindowManager();
    formManager = window.formManager;
});
