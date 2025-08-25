use clap::Parser;
use owo_colors::OwoColorize;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use tabled::{Table, Tabled};
use strum::Display;
use tabled::settings::Style;
use tabled::settings::Color;
use tabled::settings::object::Columns;
use tabled::settings::object::Rows;
use chrono::Utc;    
use chrono::DateTime;
#[derive(Debug, Parser)]
#[command(version, about, long_about = "Sarvil Rathour Cli Project")]
struct Cli {
    path: Option<PathBuf>,
}
#[derive(Debug,Display)]
enum EntryType {
    File,
    Dir,
}
#[derive(Debug,Tabled)]
struct FileEntry {
    #[tabled(rename="Name")]
    name: String,
     #[tabled(rename="Type")]
    e_type: EntryType,
     #[tabled(rename="Size")]
    len_bytes: u64,
     #[tabled(rename="Modified")]
    modified: String,
}
fn main() {
    let cli = Cli::parse();
    let path = cli.path.unwrap_or(PathBuf::from("."));
    if let Ok(exist) = fs::exists(&path) {
        if exist {
            let get_files=get_files(&path);
            let mut tables=Table::new(get_files);
            tables.with(Style::rounded());
            tables.modify(Columns::first(), Color::FG_BRIGHT_CYAN);
            tables.modify(Columns::one(2), Color::FG_BRIGHT_MAGENTA);
            tables.modify(Columns::one(3), Color::FG_BRIGHT_MAGENTA);
            tables.modify(Rows::first(), Color::FG_BRIGHT_GREEN);
            println!("{}",tables);
        } else {
            println!("{}", "Path does not exist".red());
        }
    }
    fn get_files(path: &Path) -> Vec<FileEntry> {
        let mut data = Vec::default();
        if let Ok(read_dir) = fs::read_dir(&path) {
            for entry in read_dir {
                if let Ok(file) = entry {
                    if let Ok(meta) = fs::metadata(&file.path()) {
                        data.push(FileEntry {
                            name: file.file_name().into_string().unwrap(),
                            e_type: if meta.is_dir() {
                                EntryType::Dir
                            } else {
                                EntryType::File
                            },
                            len_bytes: meta.len(),
                            modified: if let Ok(modi)=meta.modified(){
                                let date:DateTime<Utc>=modi.into();
                                format!("{}",date.format("%a %e %b %Y"))
                            }else{
                                String::default()
                            },
                        });
                    }
                }
            }
        }
        data
    }
    // println!("{}",path.display());
}
