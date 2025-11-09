// DOM Elements
const codeEditor = document.getElementById('code-editor');
const compileBtn = document.getElementById('compile-btn');
const statusDiv = document.getElementById('status');
const inputDisplay = document.getElementById('input-display');
const outputDisplay = document.getElementById('output-display');

// Example buttons
const example1Btn = document.getElementById('example-1');
const example2Btn = document.getElementById('example-2');
const example3Btn = document.getElementById('example-3');

// Input data
const inputNits = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

// Examples
const examples = {
    double: 'nits.iter().map(|x| x * 2).collect()',
    filter: 'nits.iter().filter(|x| *x % 2 == 0).copied().collect()',
    squares: 'nits.iter().map(|x| x * x).collect()',
};

// Set example code
example1Btn.addEventListener('click', () => {
    codeEditor.value = examples.double;
});

example2Btn.addEventListener('click', () => {
    codeEditor.value = examples.filter;
});

example3Btn.addEventListener('click', () => {
    codeEditor.value = examples.squares;
});

// Update status message
function updateStatus(message, type = 'info') {
    statusDiv.textContent = message;
    statusDiv.className = `status ${type}`;
}

// Clear status
function clearStatus() {
    statusDiv.className = 'status';
    statusDiv.textContent = '';
}

// Base64 to Uint8Array
function base64ToUint8Array(base64) {
    const binaryString = atob(base64);
    const bytes = new Uint8Array(binaryString.length);
    for (let i = 0; i < binaryString.length; i++) {
        bytes[i] = binaryString.charCodeAt(i);
    }
    return bytes;
}

// Compile and run the code
async function compileAndRun() {
    const code = codeEditor.value.trim();

    if (!code) {
        updateStatus('Please enter some Rust code', 'error');
        return;
    }

    // Disable button and update UI
    compileBtn.disabled = true;
    compileBtn.querySelector('.btn-text').textContent = 'Compiling...';
    updateStatus('Sending code to backend for compilation...', 'info');
    outputDisplay.textContent = 'Compiling...';

    try {
        // Send code to backend
        const response = await fetch('/api/compile', {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ code }),
        });

        if (!response.ok) {
            throw new Error(`HTTP error! status: ${response.status}`);
        }

        const result = await response.json();

        if (!result.success) {
            updateStatus(`Compilation failed:\n${result.error}`, 'error');
            outputDisplay.textContent = 'Compilation failed';
            return;
        }

        updateStatus('Compilation successful! Loading WASM module...', 'success');

        // Decode the WASM binary
        const wasmBytes = base64ToUint8Array(result.wasm_base64);

        // Load the WASM module
        updateStatus('Initializing WASM module...', 'info');

        // We need to create a modified version of the JS glue code
        // that works with our base64-decoded WASM
        const wasmModule = await WebAssembly.instantiate(wasmBytes, {});
        const { transform } = wasmModule.instance.exports;

        // Call the transform function
        updateStatus('Executing transform function...', 'info');

        // Create a typed array for the input
        const inputPtr = wasmModule.instance.exports.__wbindgen_malloc(inputNits.length * 4);
        const memoryView = new Int32Array(wasmModule.instance.exports.memory.buffer);

        // Copy input data to WASM memory
        for (let i = 0; i < inputNits.length; i++) {
            memoryView[inputPtr / 4 + i] = inputNits[i];
        }

        // Call transform with proper wasm-bindgen protocol
        // Note: This is a simplified approach. For proper wasm-bindgen support,
        // we should use the generated JS glue code, but for this demo we'll
        // use a more direct approach with a wrapper

        // Actually, let's use a different approach - load the JS glue code dynamically
        await loadAndExecuteWasm(result.js_code, result.wasm_base64);

    } catch (error) {
        updateStatus(`Error: ${error.message}`, 'error');
        outputDisplay.textContent = 'Error occurred';
        console.error('Compilation error:', error);
    } finally {
        compileBtn.disabled = false;
        compileBtn.querySelector('.btn-text').textContent = 'Compile & Run';
    }
}

// Load and execute WASM using the generated JS glue code
async function loadAndExecuteWasm(jsCode, wasmBase64) {
    try {
        // Create a modified version of the JS code that works with base64 WASM
        const modifiedJsCode = jsCode.replace(
            /async function __wbg_init\(.*?\) \{[\s\S]*?\}/,
            `async function __wbg_init(input) {
                if (typeof input === 'undefined') {
                    input = new URL('user_wasm_bg.wasm', import.meta.url);
                }
                const imports = __wbg_get_imports();

                if (typeof input === 'string' || (typeof Request === 'function' && input instanceof Request) || (typeof URL === 'function' && input instanceof URL)) {
                    input = fetch(input);
                }

                const { instance, module } = await __wbg_load(await input, imports);

                return __wbg_finalize_init(instance, module);
            }`
        ).replace(
            'export { initSync }',
            'export { initSync };'
        );

        // Convert base64 to bytes
        const wasmBytes = base64ToUint8Array(wasmBase64);

        // Create a blob URL for the WASM
        const wasmBlob = new Blob([wasmBytes], { type: 'application/wasm' });
        const wasmUrl = URL.createObjectURL(wasmBlob);

        // Create a module script
        const scriptContent = `
            ${modifiedJsCode}

            window.__wasmModule__ = {
                init: __wbg_init,
                transform: transform
            };
        `;

        // Load as ES module
        const blob = new Blob([scriptContent], { type: 'application/javascript' });
        const url = URL.createObjectURL(blob);

        // Remove old script if exists
        const oldScript = document.getElementById('wasm-module');
        if (oldScript) {
            oldScript.remove();
        }

        // Load the module
        const script = document.createElement('script');
        script.type = 'module';
        script.id = 'wasm-module';
        script.textContent = `
            import init, { transform } from '${url}';

            async function run() {
                const wasmBytes = Uint8Array.from(atob('${wasmBase64}'), c => c.charCodeAt(0));
                await init(wasmBytes);

                const input = [${inputNits.join(', ')}];
                const output = transform(input);

                window.postMessage({ type: 'WASM_RESULT', output }, '*');
            }

            run().catch(err => {
                window.postMessage({ type: 'WASM_ERROR', error: err.message }, '*');
            });
        `;

        // Listen for results
        window.addEventListener('message', function handler(event) {
            if (event.data.type === 'WASM_RESULT') {
                outputDisplay.textContent = `[${event.data.output.join(', ')}]`;
                updateStatus('Execution successful!', 'success');
                window.removeEventListener('message', handler);
            } else if (event.data.type === 'WASM_ERROR') {
                outputDisplay.textContent = 'Execution failed';
                updateStatus(`Execution error: ${event.data.error}`, 'error');
                window.removeEventListener('message', handler);
            }
        });

        document.head.appendChild(script);

    } catch (error) {
        updateStatus(`WASM loading error: ${error.message}`, 'error');
        outputDisplay.textContent = 'Failed to load WASM';
        console.error('WASM loading error:', error);
    }
}

// Event listener for compile button
compileBtn.addEventListener('click', compileAndRun);

// Allow Ctrl+Enter to compile
codeEditor.addEventListener('keydown', (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
        e.preventDefault();
        compileAndRun();
    }
});

// Initialize display
inputDisplay.textContent = `[${inputNits.join(', ')}]`;
