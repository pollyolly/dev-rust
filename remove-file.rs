use std::fs;
use std::io;

fn main()->io::Result<()> {
    let path = "./file-delete.txt";

    match fs::remove_file(path) {
        Ok(_) =>println!("File removed successfully"),
        Err(e)=>eprintln!("Error delteing file: {}", e)
    }
    Ok(())
}
