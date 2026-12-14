use serde::{Deserialize, Serialize};
use serde::de::DeserializeOwned;
use serde_json::error::Category;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};

#[derive(Debug)]
pub enum Error {
    CreateFile,
    ReadFile,
    SerdeIo,
    SerdeSyntax,
    SerdeData,
    SerdeEof,
    Writeln,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
