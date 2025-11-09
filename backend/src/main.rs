use actix_cors::Cors;
use actix_files as fs;
use actix_web::{web, App, HttpResponse, HttpServer, Result};
use serde::{Deserialize, Serialize};
use std::fs as std_fs;
use std::process::Command;
use tempfile::TempDir;

#[derive(Deserialize)]
struct CompileRequest {
    code: String,
}

#[derive(Serialize)]
struct CompileResponse {
    success: bool,
    wasm_base64: Option<String>,
    js_code: Option<String>,
    error: Option<String>,
}

const TEMPLATE_CARGO_TOML: &str = r#"[package]
name = "user-wasm"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
wasm-bindgen = "0.2"

[package.metadata.wasm-pack.profile.release]
wasm-opt = false

[profile.release]
opt-level = "z"
lto = true
"#;

fn create_template_lib_rs(user_code: &str) -> String {
    format!(
        r#"use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn transform(nits: Vec<i32>) -> Vec<i32> {{
    // User code starts here
    {}
    // User code ends here
}}
"#,
        user_code
    )
}

async fn compile_rust_to_wasm(code: String) -> Result<CompileResponse> {
    // Create temporary directory
    let temp_dir = match TempDir::new() {
        Ok(dir) => dir,
        Err(e) => {
            return Ok(CompileResponse {
                success: false,
                wasm_base64: None,
                js_code: None,
                error: Some(format!("Failed to create temp directory: {}", e)),
            });
        }
    };

    let project_path = temp_dir.path();

    // Create Cargo.toml
    let cargo_toml_path = project_path.join("Cargo.toml");
    if let Err(e) = std_fs::write(&cargo_toml_path, TEMPLATE_CARGO_TOML) {
        return Ok(CompileResponse {
            success: false,
            wasm_base64: None,
            js_code: None,
            error: Some(format!("Failed to write Cargo.toml: {}", e)),
        });
    }

    // Create src directory
    let src_dir = project_path.join("src");
    if let Err(e) = std_fs::create_dir(&src_dir) {
        return Ok(CompileResponse {
            success: false,
            wasm_base64: None,
            js_code: None,
            error: Some(format!("Failed to create src directory: {}", e)),
        });
    }

    // Create lib.rs with user code
    let lib_rs_content = create_template_lib_rs(&code);
    let lib_rs_path = src_dir.join("lib.rs");
    if let Err(e) = std_fs::write(&lib_rs_path, lib_rs_content) {
        return Ok(CompileResponse {
            success: false,
            wasm_base64: None,
            js_code: None,
            error: Some(format!("Failed to write lib.rs: {}", e)),
        });
    }

    // Compile with wasm-pack
    println!("Compiling WASM in {:?}", project_path);
    let output = Command::new("wasm-pack")
        .arg("build")
        .arg("--target")
        .arg("web")
        .arg("--release")
        .current_dir(project_path)
        .output();

    let output = match output {
        Ok(out) => out,
        Err(e) => {
            return Ok(CompileResponse {
                success: false,
                wasm_base64: None,
                js_code: None,
                error: Some(format!("Failed to run wasm-pack: {}", e)),
            });
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Ok(CompileResponse {
            success: false,
            wasm_base64: None,
            js_code: None,
            error: Some(format!(
                "Compilation failed:\nSTDOUT:\n{}\nSTDERR:\n{}",
                stdout, stderr
            )),
        });
    }

    // Read the compiled WASM file
    let wasm_path = project_path.join("pkg").join("user_wasm_bg.wasm");
    let wasm_bytes = match std_fs::read(&wasm_path) {
        Ok(bytes) => bytes,
        Err(e) => {
            return Ok(CompileResponse {
                success: false,
                wasm_base64: None,
                js_code: None,
                error: Some(format!("Failed to read compiled WASM: {}", e)),
            });
        }
    };

    // Read the JS glue code
    let js_path = project_path.join("pkg").join("user_wasm.js");
    let js_code = match std_fs::read_to_string(&js_path) {
        Ok(code) => code,
        Err(e) => {
            return Ok(CompileResponse {
                success: false,
                wasm_base64: None,
                js_code: None,
                error: Some(format!("Failed to read JS glue code: {}", e)),
            });
        }
    };

    // Encode WASM as base64
    let wasm_base64 = base64_encode(&wasm_bytes);

    Ok(CompileResponse {
        success: true,
        wasm_base64: Some(wasm_base64),
        js_code: Some(js_code),
        error: None,
    })
}

fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let mut result = String::new();
    let mut i = 0;

    while i + 2 < data.len() {
        let b1 = data[i];
        let b2 = data[i + 1];
        let b3 = data[i + 2];

        result.push(CHARS[(b1 >> 2) as usize] as char);
        result.push(CHARS[(((b1 & 0x03) << 4) | (b2 >> 4)) as usize] as char);
        result.push(CHARS[(((b2 & 0x0f) << 2) | (b3 >> 6)) as usize] as char);
        result.push(CHARS[(b3 & 0x3f) as usize] as char);

        i += 3;
    }

    if i < data.len() {
        let b1 = data[i];
        result.push(CHARS[(b1 >> 2) as usize] as char);

        if i + 1 < data.len() {
            let b2 = data[i + 1];
            result.push(CHARS[(((b1 & 0x03) << 4) | (b2 >> 4)) as usize] as char);
            result.push(CHARS[((b2 & 0x0f) << 2) as usize] as char);
            result.push('=');
        } else {
            result.push(CHARS[((b1 & 0x03) << 4) as usize] as char);
            result.push('=');
            result.push('=');
        }
    }

    result
}

async fn compile_handler(req: web::Json<CompileRequest>) -> Result<HttpResponse> {
    println!("Received compilation request");
    println!("Code:\n{}", req.code);

    let response = compile_rust_to_wasm(req.code.clone()).await?;

    Ok(HttpResponse::Ok().json(response))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Starting WASM Compiler Backend Server...");
    println!("Server will be available at http://localhost:8080");

    HttpServer::new(|| {
        let cors = Cors::permissive();

        App::new()
            .wrap(cors)
            .route("/api/compile", web::post().to(compile_handler))
            .service(fs::Files::new("/", "../frontend").index_file("index.html"))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
