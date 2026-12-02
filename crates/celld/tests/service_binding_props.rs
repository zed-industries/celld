// Copyright 2026 Zed Industries, Inc. Apache-2.0 license.

// A black-box runner: it boots the binary and polls TCP with wall-clock
// deadlines, outside the node's injected clock and filesystem.
#![allow(clippy::disallowed_methods)]

//! A service binding's `props` reach the target as `ctx.props`, as on
//! Cloudflare, whether the binding names an entrypoint or the default export.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Node(Child);

impl Drop for Node {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn get(port: u16, path: &str) -> std::io::Result<String> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    Ok(response)
}

#[test]
fn service_binding_props_reach_the_target() {
    let project = tempfile::tempdir().expect("project dir");
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/service-props");
    for file in ["wrangler.jsonc", "index.js"] {
        std::fs::copy(fixture.join(file), project.path().join(file)).expect("copy fixture");
    }
    let port = TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .expect("free port")
        .port();
    let _node = Node(
        Command::new(env!("CARGO_BIN_EXE_celld"))
            .arg("dev")
            .arg(project.path())
            .args(["--host", "127.0.0.1", "--port", &port.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start celld dev"),
    );

    let deadline = Instant::now() + Duration::from_secs(60);
    let response = loop {
        match get(port, "/") {
            Ok(response) if response.starts_with("HTTP/1.1 200") => break response,
            other if Instant::now() > deadline => panic!("celld dev never answered: {other:?}"),
            _ => std::thread::sleep(Duration::from_millis(200)),
        }
    };
    let body = response.split_once("\r\n\r\n").expect("response body").1;
    let props: serde_json::Value = serde_json::from_str(body.trim()).expect("JSON body");
    assert_eq!(
        props,
        serde_json::json!({
            "DEFAULT_WITH_PROPS": { "caller": "default" },
            "NAMED_WITH_PROPS": { "caller": "named" },
            "WITHOUT_PROPS": {},
        })
    );
}
