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

pub struct JsonlFile {
    path: String,
}

impl JsonlFile {

    pub fn new(p: &str) -> Self {
        Self {
            path: p.to_string(),
        }
    }

    pub fn add<T: Serialize>(&self, items: Vec<T>) -> Result<(), Error> {
        let file = match OpenOptions::new().create(true).append(true).open(&self.path) {
            Err(why) => return Err(Error::ReadFile),
            Ok(file) => file,
        };

        let mut writer = BufWriter::new(file);

        for item in items {
            if let Err(e) = serde_json::to_writer(&mut writer, &item) {
                match e.classify() {
                    Category::Io       => return Err(Error::SerdeIo),
                    Category::Syntax   => return Err(Error::SerdeSyntax),
                    Category::Data     => return Err(Error::SerdeData),
                    Category::Eof      => return Err(Error::SerdeEof),
                }
            };
            if let Err(e) = writeln!(writer) {
                return Err(Error::Writeln)
            };
        }
        Ok(())
    }

    pub fn write<T: Serialize>(&self, items: Vec<T>) -> Result<(), Error> {
        let file = match File::create(&self.path) {
            Err(why) => return Err(Error::CreateFile),
            Ok(file) => file,
        };

        let mut writer = BufWriter::new(file);

        for item in items {
            if let Err(e) = serde_json::to_writer(&mut writer, &item) {
                match e.classify() {
                    Category::Io       => return Err(Error::SerdeIo),
                    Category::Syntax   => return Err(Error::SerdeSyntax),
                    Category::Data     => return Err(Error::SerdeData),
                    Category::Eof      => return Err(Error::SerdeEof),
                }
            };
            if let Err(e) = writeln!(writer) {
                return Err(Error::Writeln)
            };
        }
        Ok(())
    }

    pub fn get<T: DeserializeOwned>(&self) -> Result<Vec<T>, Error> {
        let file = match File::open(&self.path) {
            Err(e) => return Err(Error::ReadFile),
            Ok(file) => file,
        };

        let reader = BufReader::new(file);

        let mut items: Vec<T> = Vec::new();

        for line in reader.lines() {
            let line = match line {
                Ok(l) => l,
                Err(e) => return Err(Error::ReadFile),
            };

            if line.trim().is_empty() { continue; }

            let item = match serde_json::from_str(&line) {
                Ok(i) => i,
                Err(e) => match e.classify() {
                    Category::Io       => return Err(Error::SerdeIo),
                    Category::Syntax   => return Err(Error::SerdeSyntax),
                    Category::Data     => return Err(Error::SerdeData),
                    Category::Eof      => return Err(Error::SerdeEof),
                }
            };
            items.push(item);
        }

        Ok(items)
    }

}


#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize, Deserialize, Debug)]
    struct Test {
        name: String,
        age: u32,
    }

    #[test]
    fn it_works() {
        let mut data: Vec<Test> = Vec::new();
        data.push(Test {
            name: "john".to_string(),
            age: 54,
        });
        data.push(Test {
            name: "john".to_string(),
            age: 32,
        });
        data.push(Test {
            name: "hanako".to_string(),
            age: 18,
        });

        let fileA: JsonlFile = JsonlFile::new("./testA.jsonl");

        fileA.write(data);


        let mut data: Vec<Test> = Vec::new();
        data.push(Test {
            name: "john_add".to_string(),
            age: 54,
        });
        data.push(Test {
            name: "john_add".to_string(),
            age: 32,
        });
        data.push(Test {
            name: "hanako_add".to_string(),
            age: 18,
        });

        fileA.add(data);

        let d: Vec<Test> = fileA.get().unwrap();

        let fileB: JsonlFile = JsonlFile::new("./testB.jsonl");

        fileB.write(d);


        // let result = add(2, 2);
        // assert_eq!(result, 4);
    }
}
