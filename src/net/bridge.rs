use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use crate::support::error::{AppError, AppResult};

pub struct Bridge {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Bridge {
    pub fn start() -> AppResult<Self> {
        let mut child = Command::new("python3")
            .arg("tools/http_bridge.py")
            .current_dir(std::env::current_dir().map_err(|e| AppError::storage(e.to_string()))?)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| AppError::storage(format!("curl_cffi bridge could not start: {}", e)))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| AppError::storage("bridge stdin missing"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| AppError::storage("bridge stdout missing"))?;
        Ok(Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
        })
    }

    pub fn call(&mut self, request: serde_json::Value) -> AppResult<serde_json::Value> {
        let line = serde_json::to_string(&request)
            .map_err(|e| AppError::protocol(format!("bridge request could not encode: {}", e)))?;
        self.stdin
            .write_all(line.as_bytes())
            .and_then(|_| self.stdin.write_all(b"\n"))
            .and_then(|_| self.stdin.flush())
            .map_err(|e| {
                AppError::storage(format!("bridge request could not be written: {}", e))
            })?;
        let mut response = String::new();
        self.stdout
            .read_line(&mut response)
            .map_err(|e| AppError::storage(format!("bridge reply could not be read: {}", e)))?;
        let value: serde_json::Value = serde_json::from_str(response.trim())
            .map_err(|e| AppError::protocol(format!("bridge reply was invalid: {}", e)))?;
        if value.get("ok").and_then(|v| v.as_bool()) != Some(true) {
            let reason = value
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("bridge reported an unknown failure");
            return Err(AppError::protocol(reason.to_string()));
        }
        Ok(value)
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = serde_json::to_writer(&mut self.stdin, &serde_json::json!({"op": "exit"}));
        let _ = self.stdin.write_all(b"\n");
        let _ = self.stdin.flush();
        let _ = self.child.kill();
    }
}
