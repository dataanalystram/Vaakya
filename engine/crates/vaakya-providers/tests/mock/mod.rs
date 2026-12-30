//! Tiny local HTTP/1.1 mock server (std only). Records every request and
//! answers from a handler closure. Binds 127.0.0.1:0, never the internet.
#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct Req {
    pub method: String,
    /// Path with query string.
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Req {
    pub fn header(&self, k: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(h, _)| h.eq_ignore_ascii_case(k))
            .map(|(_, v)| v.as_str())
    }
    pub fn body_str(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).expect("request body is JSON")
    }
    /// Value of a multipart text field.
    pub fn form(&self, name: &str) -> Option<String> {
        let b = self.body_str();
        let needle = format!("name=\"{name}\"\r\n\r\n");
        let i = b.find(&needle)? + needle.len();
        let j = b[i..].find("\r\n")?;
        Some(b[i..i + j].to_string())
    }
    pub fn form_all(&self, name: &str) -> Vec<String> {
        let b = self.body_str();
        let needle = format!("name=\"{name}\"\r\n\r\n");
        b.match_indices(&needle)
            .filter_map(|(i, _)| {
                let s = &b[i + needle.len()..];
                s.find("\r\n").map(|j| s[..j].to_string())
            })
            .collect()
    }
}

pub struct Reply {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
}

pub fn json(status: u16, v: serde_json::Value) -> Reply {
    Reply {
        status,
        content_type: "application/json".into(),
        body: serde_json::to_vec(&v).unwrap(),
    }
}

pub fn bytes(ct: &str, b: &[u8]) -> Reply {
    Reply {
        status: 200,
        content_type: ct.into(),
        body: b.to_vec(),
    }
}

type Handler = Arc<dyn Fn(&Req) -> Reply + Send + Sync>;

pub struct Mock {
    pub base: String,
    pub reqs: Arc<Mutex<Vec<Req>>>,
}

impl Mock {
    pub fn start(h: impl Fn(&Req) -> Reply + Send + Sync + 'static) -> Mock {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let reqs: Arc<Mutex<Vec<Req>>> = Arc::default();
        let h: Handler = Arc::new(h);
        let r2 = reqs.clone();
        std::thread::spawn(move || {
            for s in l.incoming() {
                let Ok(s) = s else { continue };
                let (h, r) = (h.clone(), r2.clone());
                std::thread::spawn(move || serve(s, h, r));
            }
        });
        Mock { base, reqs }
    }

    pub fn requests(&self) -> Vec<Req> {
        self.reqs.lock().unwrap().clone()
    }
}

fn serve(mut s: TcpStream, h: Handler, reqs: Arc<Mutex<Vec<Req>>>) {
    let mut buf = vec![];
    let mut tmp = [0u8; 65536];
    let head_end = loop {
        let n = match s.read(&mut tmp) {
            Ok(0) | Err(_) => return,
            Ok(n) => n,
        };
        buf.extend_from_slice(&tmp[..n]);
        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break p + 4;
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let first: Vec<&str> = lines.next().unwrap_or("").split(' ').collect();
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    let len: usize = headers
        .iter()
        .find(|(k, _)| k == "content-length")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);
    let mut body = buf[head_end..].to_vec();
    while body.len() < len {
        let n = match s.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        body.extend_from_slice(&tmp[..n]);
    }
    let req = Req {
        method: first.first().unwrap_or(&"").to_string(),
        path: first.get(1).unwrap_or(&"").to_string(),
        headers,
        body,
    };
    let rep = h(&req);
    reqs.lock().unwrap().push(req);
    let _ = write!(
        s,
        "HTTP/1.1 {} X\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        rep.status,
        rep.content_type,
        rep.body.len()
    );
    let _ = s.write_all(&rep.body);
    let _ = s.flush();
}

/// `secs` of a quiet 220 Hz tone at 16 kHz.
pub fn pcm(secs: f64) -> Vec<f32> {
    (0..(secs * 16000.0) as usize)
        .map(|i| (i as f32 * 220.0 * std::f32::consts::TAU / 16000.0).sin() * 0.1)
        .collect()
}
