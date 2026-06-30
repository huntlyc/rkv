/// in memory key value db
use anyhow::{Error, anyhow};
use regex::*;
use std::collections::HashMap;
use std::io::{Write, stdin, stdout};
use std::sync::{Arc, LazyLock, Mutex};
use std::thread;
use std::time::{Duration, Instant};

enum Cmd {
    Set(String, String, Instant),
    Get(String),
}

struct KVItem {
    data: String,
    ttl: Instant,
}
impl KVItem {
    fn new() -> KVItem {
        KVItem {
            data: String::new(),
            ttl: Instant::now(),
        }
    }
}

struct KVStore {
    data: HashMap<String, KVItem>,
}

impl KVStore {
    fn new() -> KVStore {
        KVStore {
            data: HashMap::new(),
        }
    }

    fn set(&mut self, k: &str, v: &str, ttl: Instant) {
        let mut new_item = KVItem::new();
        new_item.data = v.to_string();
        new_item.ttl = ttl;

        self.data.insert(k.to_string(), new_item);
    }

    fn get(&self, k: &str) -> Option<&String> {
        if let Some(res) = self.data.get(k) {
            return Some(&res.data);
        }
        None
    }
}

fn print_propmt() {
    print!(">");
    stdout().flush().unwrap();
}

fn get_input() -> Option<String> {
    let mut buf = String::new();
    let res = stdin().read_line(&mut buf);

    match res {
        Ok(_) => Some(String::from(buf.trim())),
        Err(_) => None,
    }
}

fn parse_cmd(input: &str) -> Result<Cmd, Error> {
    //apparently regex is pretty heavy going, compile the regex once
    let re = LazyLock::new(|| {
        Regex::new(r"(?<command>(set|get))\s(?<key>(.*?))(\s*?\=\s*(?<value>(.*?)))?$").unwrap()
    });
    let caps = re
        .captures(input)
        .ok_or_else(|| anyhow!("Invalid command"))?;

    let command = caps.name("command").map(|s| s.as_str());
    let key = caps.name("key").map(|s| s.as_str());
    let value = caps.name("value").map(|s| s.as_str());

    match (command, key, value) {
        (Some("get"), Some(k), None) => Ok(Cmd::Get(k.to_string())),
        (Some("set"), Some(k), Some(v)) => {
            let ttl = Instant::now().checked_add(Duration::from_secs(60));
            Ok(Cmd::Set(k.to_string(), v.to_string(), ttl.unwrap()))
        }
        _ => Err(anyhow!("Invalid Command")),
    }
}

fn main() {
    let kv_store = Arc::new(Mutex::new(KVStore::new()));
    let kv_ptr = Arc::clone(&kv_store);

    // periodically clean out values who have elapsed their ttl
    thread::spawn(move || {
        loop {
            // if we scope thread lock access inside {},
            // the lock doesn't hold while the sleep() below it happens
            {
                if let Ok(mut kv_inst) = kv_ptr.lock() {
                    kv_inst.data.retain(|_, v| v.ttl > Instant::now());
                }
            }

            thread::sleep(Duration::from_millis(500));
        }
    });

    loop {
        // prompt
        print_propmt();
        // get input
        if let Some(input) = get_input() {
            // run cmd
            match parse_cmd(&input) {
                Ok(cmd) => match cmd {
                    Cmd::Get(k) => {
                        let kv_inst = kv_store.lock();
                        match kv_inst {
                            Ok(kv_inst) => {
                                if let Some(v) = kv_inst.get(&k) {
                                    println!("{}", v.to_string());
                                } else {
                                    println!("key '{}' doesn't exist", k);
                                }
                            }
                            Err(e) => println!("{}", e),
                        }
                    }
                    Cmd::Set(k, v, ttl) => {
                        let kv_inst = kv_store.lock();
                        match kv_inst {
                            Ok(mut kvs) => {
                                kvs.set(&k, &v, ttl);
                                println!("Set {} = {}", &k, &v);
                            }
                            Err(e) => println!("{}", e),
                        }
                    }
                },
                Err(e) => println!("{}", e),
            }
        }
    }
}
