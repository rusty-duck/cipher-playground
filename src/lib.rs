use wasm_bindgen::prelude::*;

pub mod ciphers;
pub mod utils;

pub use crate::ciphers::caesar::handle_caesar;
pub use crate::ciphers::vignere::handle_vignere;
pub use crate::ciphers::atbash::handle_atbash;
pub use crate::ciphers::aes::handle_aes;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub mod wasm_io {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
        const isWorker = typeof WorkerGlobalScope !== 'undefined' && self instanceof WorkerGlobalScope;

        function glueUrl() {
            return new URL('../../cipher_playground.js', import.meta.url).href;
        }

        function ensureHost() {
            let host = document.getElementById('terminal');
            if (!host) {
                host = document.createElement('div');
                host.id = 'terminal';
                document.body.appendChild(host);
            }
            host.style.margin = '1rem';
            host.style.height = '75vh';
            host.style.padding = '0.5rem';
            host.style.background = '#1e1e1e';
            host.style.borderRadius = '6px';
            host.style.boxSizing = 'border-box';
            return host;
        }

        function writeSab(sab, text) {
            const i32 = new Int32Array(sab);
            const u8 = new Uint8Array(sab);
            const bytes = new TextEncoder().encode(text);
            const n = Math.min(bytes.length, sab.byteLength - 8);
            u8.set(bytes.subarray(0, n), 8);
            Atomics.store(i32, 1, n);
            Atomics.store(i32, 0, 2);
            Atomics.notify(i32, 0);
        }

        function bootstrapMain() {
            if (isWorker || globalThis.__cipherBootstrapped) return;
            globalThis.__cipherBootstrapped = true;

            const host = ensureHost();
            if (typeof Terminal === 'undefined') {
                host.textContent = 'xterm.js failed to load';
                return;
            }

            const term = new Terminal({
                cursorBlink: true,
                convertEol: true,
                fontFamily: "'Courier New', Courier, monospace",
                fontSize: 15,
                theme: { background: '#1e1e1e', foreground: '#d4d4d4', cursor: '#d4d4d4' },
            });
            term.open(host);
            term.focus();
            host.addEventListener('click', () => term.focus());
            globalThis.__cipherTerm = term;

            if (typeof SharedArrayBuffer === 'undefined') {
                term.writeln('SharedArrayBuffer is unavailable, so the program cannot block on terminal input.');
                term.writeln('Serve this page with these headers:');
                term.writeln('  Cross-Origin-Opener-Policy: same-origin');
                term.writeln('  Cross-Origin-Embedder-Policy: require-corp');
                return;
            }

            const sab = new SharedArrayBuffer(65536);
            const pending = [];
            let waiting = false;
            let line = '';

            function sendLine(text) {
                if (waiting) {
                    waiting = false;
                    writeSab(sab, text);
                } else {
                    pending.push(text);
                }
            }

            term.onData((data) => {
                for (let i = 0; i < data.length; i++) {
                    const c = data[i];
                    if (c === '\x1b') {
                        i++;
                        if (i < data.length && data[i] === '[') {
                            i++;
                            while (i < data.length && !/[A-Za-z~]/.test(data[i])) i++;
                        }
                        continue;
                    }
                    if (c === '\r' || c === '\n') {
                        term.write('\r\n');
                        const out = line;
                        line = '';
                        sendLine(out);
                        continue;
                    }
                    if (c === '\x7f' || c === '\b') {
                        if (line.length > 0) {
                            line = line.slice(0, -1);
                            term.write('\b \b');
                        }
                        continue;
                    }
                    if (c === '\x03') {
                        term.write('^C\r\n');
                        line = '';
                        continue;
                    }
                    if (c === '\x15') {
                        while (line.length > 0) {
                            line = line.slice(0, -1);
                            term.write('\b \b');
                        }
                        continue;
                    }
                    if (c >= ' ' || c === '\t') {
                        line += c;
                        term.write(c);
                    }
                }
            });

            const src = 'import init from ' + JSON.stringify(glueUrl()) + ';\n'
                + 'self.onmessage = async (e) => {\n'
                + '  if (e.data && e.data.type === "boot") {\n'
                + '    globalThis.__SAB = e.data.sab;\n'
                + '    await init();\n'
                + '  }\n'
                + '};\n';
            const worker = new Worker(
                URL.createObjectURL(new Blob([src], { type: 'text/javascript' })),
                { type: 'module' }
            );
            globalThis.__cipherWorker = worker;
            worker.onmessage = (e) => {
                const msg = e.data || {};
                if (msg.type === 'write') {
                    term.write(msg.data);
                } else if (msg.type === 'read') {
                    if (pending.length > 0) writeSab(sab, pending.shift());
                    else waiting = true;
                }
            };
            worker.onerror = (e) => {
                term.writeln('Worker error: ' + (e.message || String(e)));
            };
            worker.postMessage({ type: 'boot', sab: sab });
        }

        if (!isWorker) {
            if (typeof document !== 'undefined' && document.readyState === 'loading') {
                document.addEventListener('DOMContentLoaded', bootstrapMain);
            } else if (typeof document !== 'undefined') {
                bootstrapMain();
            }
        }

        export function wasm_write(s) {
            if (isWorker) {
                self.postMessage({ type: 'write', data: s });
                return;
            }
            const term = globalThis.__cipherTerm;
            if (term) term.write(s);
        }

        export function wasm_prompt(s) {
            wasm_write(s);
            if (!isWorker) {
                const v = typeof prompt === 'function' ? prompt(s) : '';
                wasm_write((v == null ? '' : v) + '\n');
                return v;
            }
            const sab = globalThis.__SAB;
            if (!sab) return '';
            const i32 = new Int32Array(sab);
            Atomics.store(i32, 0, 1);
            self.postMessage({ type: 'read' });
            Atomics.wait(i32, 0, 1);
            const len = Atomics.load(i32, 1);
            return new TextDecoder().decode(new Uint8Array(sab, 8, len).slice());
        }

        export function wasm_is_worker() {
            return isWorker;
        }
    "#)]
    extern "C" {
        fn wasm_write(s: &str);
        fn wasm_prompt(s: &str) -> Option<String>;
        fn wasm_is_worker() -> bool;
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console)]
        fn log(s: &str);

        #[wasm_bindgen(js_namespace = console, js_name = error)]
        fn error(s: &str);
    }

    pub fn is_worker() -> bool {
        wasm_is_worker()
    }

    pub fn write(s: &str) {
        wasm_write(s);
    }

    pub fn log_line(s: &str) {
        log(s);
        wasm_write(s);
        wasm_write("\n");
    }

    pub fn error_line(s: &str) {
        error(s);
        wasm_write(s);
        wasm_write("\n");
    }

    pub fn prompt_user(message: &str) -> String {
        wasm_prompt(message).unwrap_or_default()
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[allow(unused_macros)]
macro_rules! println {
    () => {
        $crate::wasm_io::log_line("")
    };
    ($($arg:tt)*) => {
        $crate::wasm_io::log_line(&format!($($arg)*))
    };
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[allow(unused_macros)]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::wasm_io::write(&format!($($arg)*))
    };
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[allow(unused_macros)]
macro_rules! eprintln {
    () => {
        $crate::wasm_io::error_line("")
    };
    ($($arg:tt)*) => {
        $crate::wasm_io::error_line(&format!($($arg)*))
    };
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn run_wasm() -> Result<(), JsValue> {
    use crate::utils::io_utils;

    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        // Main thread only boots xterm + the worker; the CLI runs in the worker
        // so prompt_user can block on Atomics.wait.
        if !wasm_io::is_worker() {
            return Ok(());
        }
    }

    let mut plat = String::new();
    #[cfg(all(target_arch = "wasm32", any(target_os = "wasi", target_env = "p1", target_env = "p2")))]
    {
        // WASI (wasm32-wasip1, wasm32-wasip2, old wasm32-wasi, etc.)
        plat = String::from("wasi");
    }
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        // Classic browser / wasm-bindgen target
        plat = String::from("web-wasm");
    }

    println!("{} {}", "cipher-playground v0.1.0", plat); // Version and program name :)
    println!("Select cipher/encryption: \n1: Caesar\n2: Vignère\n3: Atbash\n4: AES-128 (Advanced) (CBC only)"); //Cipher selection
    let cph_select: String = io_utils::prompt_user("Select: ");
    match cph_select.as_str() { // Calls function to handle each cipher
        "1" => { /* Caesar */ ciphers::caesar::handle_caesar(); }
        "2" => { /* Vigenère */ ciphers::vignere::handle_vignere(); }
        "3" => { /* Atbash */ ciphers::atbash::handle_atbash(); }
        "4" => { /* AES */ ciphers::aes::handle_aes(); }
        _ => {eprintln!("Unknown selection: {cph_select}"); std::process::exit(1)},
    }
    Ok(())
}
