use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use crate::support::error::{AppError, AppResult};

pub struct Bridge {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Bridge {
    pub fn start(proxy: Option<&str>) -> AppResult<Self> {
        let candidates = if cfg!(windows) {
            vec!["py", "python", "python3"]
        } else {
            vec!["python", "python3"]
        };
        let mut spawned = None;
        let mut last_error = String::new();
        for name in candidates {
            match Command::new(name)
                .arg("tools/http_bridge.py")
                .current_dir(std::env::current_dir().map_err(|e| AppError::storage(e.to_string()))?)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
            {
                Ok(child) => {
                    spawned = Some(child);
                    break;
                }
                Err(err) => {
                    last_error = err.to_string();
                }
            }
        }
        let mut child = spawned.ok_or_else(|| {
            AppError::storage(format!(
                "Python was not found on this system {}",
                last_error
            ))
        })?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| AppError::storage("bridge stdin missing"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| AppError::storage("bridge stdout missing"))?;
        let mut bridge = Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
        };
        bridge.call(serde_json::json!({"op": "new", "proxy": proxy}))?;
        Ok(bridge)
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
