use std::{
    fs,
    io::{self, Read},
    path::{PathBuf, Path},
};
use anyhow::{Ok, Result};

#[derive(Debug)]
struct Node {
    name: String,
    depth: usize
}

impl Node {
    pub fn new(name: impl Into<String>, depth: usize) -> Self {
        Self {
            name: name.into(),
            depth,
        }
    }
}
fn main() -> Result<()> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut buff = PathBuf::from("./");
    for line in input.lines() {
        let ret = parse_line(line)?;
        println!("Got Node {:?}", &ret);
        println!("Got Path {:?} depth: {}", &buff, buff.components().count());
        if ret.depth > buff.components().count() {
            buff.push(&ret.name)
        } else {
            loop {
                buff.pop();
                if ret.depth > buff.components().count() {
                    break
                }
            }
            buff.push(&ret.name)
        }
        println!("Creating path at {:?}", &buff);
        create_from_path(&buff)?;
    }

    Ok(())
}

fn parse_line(line: &str) -> Result<Node> {
    let child_markers = ['├', '│', '└', ' '];

    let mut depth = 1;
    let mut current = line.to_string();

    loop {
        if child_markers.iter().any(|c| current.starts_with(*c)) {
            depth += 1;
            current = current.chars().skip(4).collect::<String>().to_string();
        } else {
            break;
        }
    }

    Ok(Node::new(current, depth))
}

fn create_from_path(path: &Path) -> Result<()> {
    let s = path.to_string_lossy();

    if s.ends_with('/') {
        fs::create_dir_all(path)?;
    } else {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::File::create(path)?;
    }

    Ok(())
}