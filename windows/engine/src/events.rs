// SPDX-License-Identifier: GPL-3.0-only
//! The events the engine writes for the window: one JSON object per line on
//! the standard output, always in UTF-8, whatever the code page of Windows.
//!
//! ```text
//! {"event":"log","text":"21:04:12  ▶ Voice separation…"}
//! {"event":"progress","fraction":0.42,"message":"Voice separation: 42 %…"}
//! {"event":"question","text":"No graphics card…"}   → answer "yes" or "no" on stdin
//! {"event":"preview","original":"…wav","processed":"…wav"}
//! {"event":"done","output":"…mkv"}
//! {"event":"error","message":"…"}
//! ```

use crate::pipeline::Progress;
use anyhow::Result;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

/// Writes one event (one line) and flushes it at once.
pub fn emit(event: Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{event}");
    let _ = out.flush();
}

/// Set when the standard input is closed: nobody can answer any more.
static INPUT_CLOSED: AtomicBool = AtomicBool::new(false);

/// Reads the answers of the window on the standard input: `yes` / `no` for a
/// question, `cancel` to stop the task. Once the input is closed (the window
/// has gone), a question is answered "no".
pub fn listen_for_answers(progress: &Progress) {
    let p = progress.clone();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            match line.trim() {
                "yes" => p.state.lock().unwrap().answer = Some(true),
                "no" => p.state.lock().unwrap().answer = Some(false),
                "cancel" => p.cancel.store(true, Ordering::Relaxed),
                _ => {}
            }
        }
        INPUT_CLOSED.store(true, Ordering::Relaxed);
    });
}

/// Reports the progress of `worker` until it ends, and returns its result.
pub fn pump(progress: &Progress, worker: JoinHandle<Result<Value>>) -> Result<Value> {
    let mut last = (f64::NAN, String::new());
    let mut asked = false;
    loop {
        let finished = worker.is_finished();
        let (lines, now, question) = {
            let mut s = progress.state.lock().unwrap();
            (
                std::mem::take(&mut s.log),
                (s.fraction, s.message.clone()),
                s.question.clone(),
            )
        };
        for text in lines {
            emit(json!({"event": "log", "text": text}));
        }
        if now.0 != last.0 || now.1 != last.1 {
            emit(json!({"event": "progress", "fraction": now.0, "message": now.1}));
            last = now;
        }
        match question {
            Some(q) if !asked => {
                emit(json!({"event": "question", "text": q}));
                asked = true;
            }
            // Nobody left to answer: the question gets "no".
            Some(_) if INPUT_CLOSED.load(Ordering::Relaxed) => {
                progress.state.lock().unwrap().answer = Some(false);
            }
            None => asked = false,
            _ => {}
        }
        if progress.state.lock().unwrap().answer.is_some() || progress.cancelled() {
            // The worker takes the answer; the next question is a new one.
            progress.state.lock().unwrap().question = None;
        }
        if finished {
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    worker.join().unwrap_or_else(|panic| {
        // A bug: report it with its message rather than stopping silently.
        let what = panic
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default();
        Err(anyhow::anyhow!(crate::i18n::tf(
            "internal error: {err}",
            &[("err", &what)]
        )))
    })
}
