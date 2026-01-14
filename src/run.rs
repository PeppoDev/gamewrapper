use crate::{constants, profile};
use std::process::Command;

pub fn run(profile_name: Option<String>, external_command: Vec<String>) {
    wet_run(profile_name.unwrap().as_str(), external_command);
    // match profile_name {
    //     Some(profile_name) => wet_run(profile_name.as_str(), external_command),
    //     None => dry_run(external_command),
    // }
}

fn wet_run(profile_name: &str, external_command: Vec<String>) {
    let profile_command = match profile::get(profile_name) {
        Ok(profile) => profile,
        Err(_) => profile::new(profile_name).unwrap(),
    };

    let exec = profile_command.replace(
        constants::COMMAND,
        &*external_command.join((" ").to_owned().as_str()),
    );

    execute_command(exec.as_str());
}

// fn dry_run(external_command: &str) {
//     let profile_command = match profile::get(external_command) {
//         Ok(profile) => profile,
//         Err(_) => profile::new(external_command).unwrap(),
//     };
//
//     let exec = profile_command.replace(constants::COMMAND, external_command);
//     execute_command(exec.as_str());
// }

fn execute_command(exec: &str) {
    println!("Command: {:?}", exec);
    Command::new("sh")
        .arg("-c")
        .arg(exec)
        .output()
        .expect("failed to execute process");
}
