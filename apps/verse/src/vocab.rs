use reader_core::{Book, experience::Exposure, vocabulary::Vocabulary};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    path::Path,
    sync::mpsc::{self, Receiver, SyncSender},
};

struct Worker {
    send: SyncSender<Value>,
    receive: Receiver<(String, Result<Value, String>)>,
}

impl Worker {
    fn new(root: &Path, book: &Book) -> Result<Self, String> {
        let (send, requests) = mpsc::sync_channel::<Value>(8);
        let (replies, receive) = mpsc::channel();
        let root = root.to_owned();
        let book = book.clone();
        std::thread::Builder::new()
            .name("vocabulary".into())
            .spawn(move || {
                let mut worker = None;
                for request in requests {
                    let result = (|| {
                        let service = match &mut worker {
                            Some(service) => service,
                            None => worker.insert(Vocabulary::open(&root, &book)?),
                        };
                        service.request(&request)
                    })();
                    if replies
                        .send((
                            request["action"].as_str().unwrap_or_default().into(),
                            result,
                        ))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { send, receive })
    }
}

#[derive(Default)]
pub struct Words {
    worker: Option<Worker>,
    pub review: Value,
    pub definition: Option<String>,
    pub practice: Option<usize>,
    pub scores: [usize; 3],
    pub flash_until: u64,
    pub busy: usize,
    pub next_review: u64,
    pub exposures: VecDeque<Exposure>,
    pub exposure: Option<(usize, u64)>,
}

impl Words {
    pub fn finish(&mut self, now: u64) {
        if let Some((piece, start)) = self.exposure.take()
            && now > start
        {
            if self.exposures.len() >= 2000 {
                self.exposures.pop_front();
            }
            self.exposures.push_back(Exposure {
                piece,
                start,
                end: now,
            });
        }
    }
    pub fn capture(&self, now: u64, sentences: bool) -> Value {
        json!({"action":"capture","exposures":self.exposures,"now":now,"scope":if sentences{"sentences"}else{"seconds"}})
    }
    pub fn request(&mut self, root: &Path, book: &Book, request: Value) -> Result<(), String> {
        let worker = match &self.worker {
            Some(w) => w,
            None => self.worker.insert(Worker::new(root, book)?),
        };
        worker
            .send
            .try_send(request)
            .map_err(|e| format!("Cannot queue vocabulary request: {e}"))?;
        self.busy += 1;
        Ok(())
    }
    pub fn poll(&mut self, now: u64) -> Result<Option<String>, String> {
        let Some(worker) = &self.worker else {
            return Ok(None);
        };
        let (action, result) = match worker.receive.try_recv() {
            Ok(reply) => reply,
            Err(mpsc::TryRecvError::Empty) => return Ok(None),
            Err(_) => {
                self.worker = None;
                self.busy = 0;
                return Err("Vocabulary worker stopped".into());
            }
        };
        self.busy = self.busy.saturating_sub(1);
        let result = result?;
        match action.as_str() {
            "capture" => Ok(Some("Captured  ·  V to review".into())),
            "definition" => {
                self.definition = Some(definition(&result));
                Ok(Some(String::new()))
            }
            _ => {
                self.review = result;
                self.next_review = now + 1000;
                Ok(Some(String::new()))
            }
        }
    }
    pub fn list(&self, name: &str) -> &[Value] {
        self.review[name].as_array().map_or(&[], Vec::as_slice)
    }
    pub fn card(&mut self, index: usize, now: u64, speed: u32) {
        self.practice = Some(index);
        self.definition = None;
        self.flash_until = now + 60_000 / u64::from(speed.max(1));
    }
}

fn definition(result: &Value) -> String {
    let mut lines = Vec::new();
    if let Some(entries) = result["entries"].as_array() {
        for entry in entries {
            let word = entry["word"].as_str().unwrap_or_default();
            lines.push(format!(
                "{}  ·  {}",
                word,
                entry["pos"].as_str().unwrap_or_default()
            ));
            if let Some(origin) = entry["etymology_text"].as_str() {
                lines.push(origin.to_owned());
            }
            for sense in entry["senses"].as_array().into_iter().flatten() {
                let line = ["tags", "raw_tags", "glosses"]
                    .into_iter()
                    .flat_map(|key| sense[key].as_array().into_iter().flatten())
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" · ");
                if !line.is_empty() {
                    lines.push(line);
                }
            }
            lines.push(format!("https://en.wiktionary.org/wiki/{word}\n"));
        }
    }
    if lines.is_empty() {
        return "No entry in the local dictionary.".into();
    }
    lines.push("Wiktionary contributors · Kaikki / Wiktextract · CC BY-SA 4.0\nhttps://creativecommons.org/licenses/by-sa/4.0/".into());
    lines.join("\n")
}
