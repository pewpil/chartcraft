//! Local JSON control channel (`--control <port>`).
//!
//! Connect with a TCP client, send one JSON object per line:
//! `{"command":"shape.add","args":{"kind":"rectangle","text":"Start"}}`
//! and read back `{"ok":true,"result":{...}}`.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::mpsc::{channel, Receiver, Sender};

use serde_json::{json, Value};

pub struct ControlJob {
    pub request: Value,
    pub reply: Sender<Value>,
}

pub fn start(port: u16) -> Result<Receiver<ControlJob>, String> {
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("could not listen on 127.0.0.1:{port}: {e}"))?;
    let (tx, rx) = channel::<ControlJob>();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let tx = tx.clone();
            std::thread::spawn(move || {
                let reader = BufReader::new(stream.try_clone().expect("tcp clone"));
                let mut writer = stream;
                for line in reader.lines() {
                    let Ok(line) = line else { break };
                    let line = line.trim();
                    if line.is_empty() {
                        continue;
                    }
                    let request: Value = match serde_json::from_str(line) {
                        Ok(v) => v,
                        Err(e) => {
                            let _ = writeln!(
                                writer,
                                "{}",
                                json!({"ok": false, "error": format!("invalid JSON: {e}")})
                            );
                            let _ = writer.flush();
                            continue;
                        }
                    };
                    let (reply_tx, reply_rx) = channel();
                    if tx.send(ControlJob { request, reply: reply_tx }).is_err() {
                        break;
                    }
                    match reply_rx.recv() {
                        Ok(response) => {
                            let _ = writeln!(writer, "{response}");
                            let _ = writer.flush();
                        }
                        Err(_) => break,
                    }
                }
            });
        }
    });
    Ok(rx)
}
