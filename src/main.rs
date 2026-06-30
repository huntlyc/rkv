/// in memory key value db
use anyhow::{Error, anyhow};
use regex::*;
use std::collections::HashMap;
use std::io::{Write, stdin, stdout};

enum Cmd {
    Set(String, String),
    Get(String),
}

struct KVStore {
    data: HashMap<String, String>,
}

impl KVStore {
    fn new() -> KVStore {
        KVStore {
            data: HashMap::new(),
        }
    }

    fn set(&mut self, k: &str, v: &str) {
        self.data.insert(k.to_string(), v.to_string());
    }

    fn get(&self, k: &str) -> Option<&String> {
        self.data.get(k)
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
    let re =
        Regex::new(r"(?<command>(set|get))\s(?<key>(.*?))(\s*?\=\s*(?<value>(.*?)))?$").unwrap();
    let caps = re
        .captures(input)
        .ok_or_else(|| anyhow!("Invalid command"))?;

    let command = caps.name("command").map(|s| s.as_str());
    let key = caps.name("key").map(|s| s.as_str());
    let value = caps.name("value").map(|s| s.as_str());

    match (command, key, value) {
        (Some("get"), Some(k), None) => Ok(Cmd::Get(k.to_string())),
        (Some("set"), Some(k), Some(v)) => Ok(Cmd::Set(k.to_string(), v.to_string())),
        _ => Err(anyhow!("Invalid Command")),
    }
}

fn main() {
    let mut kv_store = KVStore::new();
    loop {
        // prompt
        print_propmt();
        // get input
        if let Some(input) = get_input() {
            // run cmd
            match parse_cmd(&input) {
                Ok(cmd) => match cmd {
                    Cmd::Get(k) => {
                        if let Some(v) = kv_store.get(&k) {
                            println!("{}", v.to_string());
                        } else {
                            println!("key '{}' doesn't exist", k);
                        }
                    }
                    Cmd::Set(k, v) => {
                        kv_store.set(&k, &v);
                        println!("Set {} = {}", &k, &v);
                    }
                },
                Err(e) => println!("{}", e),
            }
        }
    }
}
