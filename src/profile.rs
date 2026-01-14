use crate::constants;
use std::fs;
use std::fs::File;
use std::io::{Error, ErrorKind, Write};

pub fn get(name: &str) -> Result<String, Error> {
    let dir = dirs::config_dir().expect("Could not get the data directory");
    let dir = dir
        .join(constants::BASE_FOLDER)
        .join(constants::PROFILES_PATH_DATA)
        .join(name.to_owned() + ".txt");
    let text = fs::read_to_string(dir);
    return text;
}

// TODO: split between a new profile and a new empty profile function
pub fn new(name: &str) -> Result<String, Error> {
    let dir = dirs::config_dir().expect("Could not get the data directory");

    let dir = dir
        .join(constants::BASE_FOLDER)
        .join(constants::PROFILES_PATH_DATA)
        .join(name.to_owned() + ".txt");

    if (dir.exists()) {
        return Err(Error::new(
            ErrorKind::AlreadyExists,
            "Profile already exists",
        ));
    }

    // CREATE DIRECTORY
    if let Some(parent) = dir.parent() {
        fs::create_dir_all(parent)?;
    }

    // CREATE ONLY THE FILE
    let mut file = match File::create(dir) {
        Ok(f) => f,
        Err(e) => return Err(Error::new(ErrorKind::Other, e)),
    };

    // TODO: handle it properly
    file.write_all(constants::COMMAND.as_ref())
        .expect("Error writing the file");

    return Ok(constants::COMMAND.parse().unwrap());
}
