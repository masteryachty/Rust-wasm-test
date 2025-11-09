# Rust WASM On-the-Fly Compiler Demo

A demonstration project that compiles Rust code to WebAssembly dynamically in the browser. Write Rust code in a text area, compile it on-the-fly, and see the results instantly!

## Features

- **Dynamic Compilation**: Write Rust code and compile it to WASM in real-time
- **Interactive UI**: Simple, beautiful interface to write and test Rust code
- **Vector Transformation**: Transform arrays of integers using custom Rust functions
- **Live Results**: See input vs output side-by-side
- **Example Code**: Pre-loaded examples to get started quickly

## Architecture

```
┌─────────────────┐
│   Frontend      │
│  (HTML/JS)      │
│                 │
│ [Textarea]      │
│ [Run Button]    │
│ [Results]       │
└────────┬────────┘
         │ HTTP POST
         ↓
┌─────────────────┐
│   Backend       │
│  (Actix-web)    │
│                 │
│ 1. Wrap code    │
│ 2. Compile WASM │
│ 3. Return .wasm │
└────────┬────────┘
         │
         ↓
┌─────────────────┐
│  WASM Module    │
│  Loads in       │
│  Browser        │
│  transform()    │
└─────────────────┘
```

## Prerequisites

- Rust (1.70+)
- wasm-pack (`cargo install wasm-pack`)
- Node.js (optional, for development)

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd Rust-wasm-test
```

2. Install wasm-pack if you haven't already:
```bash
cargo install wasm-pack
```

## Running the Demo

1. Navigate to the backend directory:
```bash
cd backend
```

2. Run the server:
```bash
cargo run --release
```

3. Open your browser and navigate to:
```
http://localhost:8080
```

## How It Works

1. **Write Code**: Enter Rust code in the textarea that transforms the `nits` vector
2. **Compile**: Click "Compile & Run" to send your code to the backend
3. **Backend Processing**:
   - Receives your code
   - Wraps it in a WASM template with wasm-bindgen
   - Compiles using `wasm-pack build --target web`
   - Returns compiled WASM binary (base64 encoded) and JS glue code
4. **Execute**: Frontend loads the WASM module and executes your function
5. **Display**: Results are shown with input vs output comparison

## Code Template

Your code is wrapped in this template:

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn transform(nits: Vec<i32>) -> Vec<i32> {
    // YOUR CODE GOES HERE
}
```

## Examples

### Double all values
```rust
nits.iter().map(|x| x * 2).collect()
```

### Filter even numbers
```rust
nits.iter().filter(|x| *x % 2 == 0).copied().collect()
```

### Square all values
```rust
nits.iter().map(|x| x * x).collect()
```

### More complex transformations
```rust
nits.iter()
    .filter(|x| *x > 3)
    .map(|x| x * 2 + 1)
    .collect()
```

## Project Structure

```
Rust-wasm-test/
├── backend/
│   ├── Cargo.toml          # Backend dependencies
│   └── src/
│       └── main.rs         # Actix-web server + compilation logic
├── frontend/
│   ├── index.html          # Main UI
│   ├── style.css           # Styling
│   └── app.js              # WASM loading and execution
├── .gitignore
└── README.md
```

## API Endpoints

### POST `/api/compile`

Compiles Rust code to WASM.

**Request:**
```json
{
  "code": "nits.iter().map(|x| x * 2).collect()"
}
```

**Response (Success):**
```json
{
  "success": true,
  "wasm_base64": "AGFzbQEAAAAB...",
  "js_code": "// Generated JS glue code...",
  "error": null
}
```

**Response (Error):**
```json
{
  "success": false,
  "wasm_base64": null,
  "js_code": null,
  "error": "Compilation error details..."
}
```

## Technical Details

- **Backend**: Rust with Actix-web framework
- **Compilation**: Uses wasm-pack to compile Rust to WASM
- **Frontend**: Vanilla JavaScript (no frameworks)
- **WASM Loading**: Dynamic module loading with ES6 imports
- **Data Transfer**: Base64 encoding for WASM binary transfer

## Limitations

- Compilation happens server-side (requires Rust toolchain on server)
- Limited to vector transformations in this demo (can be extended)
- No syntax highlighting in textarea (can be added with CodeMirror/Monaco)
- Compilation time depends on code complexity (typically 1-5 seconds)

## Future Enhancements

- [ ] Syntax highlighting in code editor
- [ ] Error line highlighting
- [ ] More complex data types support
- [ ] Save/load code snippets
- [ ] Share code via URL
- [ ] Performance metrics display
- [ ] Multiple input vectors
- [ ] WebAssembly module caching

## Troubleshooting

### wasm-pack not found
```bash
cargo install wasm-pack
```

### Port 8080 already in use
Edit `backend/src/main.rs` and change the port in the `bind()` call.

### Compilation fails
Make sure your Rust code is valid and returns a `Vec<i32>`. Check the error message in the UI for details.

## License

MIT

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
