use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};
#[test]
fn stdio_session() {
    let home = std::env::temp_dir().join(format!("hv-mcp-{}", std::process::id()));
    let mut server = Command::new(env!("CARGO_BIN_EXE_hinglishvoice-mcp"))
        .env("HINGLISHVOICE_HOME", &home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = server.stdin.take().unwrap();
    let calls = vec![
        json!({"method":"initialize","id":0,"params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}),
        json!({"method":"notifications/initialized"}),
        json!({"method":"tools/list","id":1}),
        json!({"method":"tools/call","id":"a","params":{"name":"preview_hinglish","arguments":{"text":"Aaj hum food science."}}}),
        json!({"method":"tools/call","id":3,"params":{"name":"voice_doctor"}}),
        json!({"method":"tools/call","id":4,"params":{"name":"render_narration","arguments":{"voice":"../../escape","text":"Hello"}}}),
        json!({"method":"tools/call","id":5,"params":{"name":"narration_status","arguments":{"job_id":"other"}}}),
        json!({"method":"tools/call","id":6,"params":{"name":"preview_hinglish","arguments":{"text":"Hello","path":"a"}}}),
        json!({"method":"bad","id":7}),
        json!({"method":"ping","id":8}),
    ];
    for mut msg in calls {
        msg["jsonrpc"] = json!("2.0");
        writeln!(pipe, "{msg}").unwrap();
    }
    drop(pipe);
    let res = server.wait_with_output().unwrap();
    assert!(res.status.success());
    let lines: Vec<Value> = std::str::from_utf8(&res.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 9);
    assert_eq!(lines[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(lines[1]["result"]["tools"].as_array().unwrap().len(), 6);
    assert_eq!(lines[2]["id"], "a");
    assert!(lines[2].to_string().contains("आज हम फ़ूड साइंस"));
    assert!(lines[3].to_string().contains("missing_model_files"));
    for r in &lines[4..7] {
        assert_eq!(r["result"]["isError"], true);
    }
    assert_eq!(lines[7]["error"]["code"], -32601);
    assert_eq!(lines[8]["result"], json!({}));
    assert!(!home.exists());
}
