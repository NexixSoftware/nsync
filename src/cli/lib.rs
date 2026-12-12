use clap::{Arg, ArgAction, Command, value_parser};

use crate::VERSION;

// TODO: create watch command
pub fn cli() -> Command {
    Command::new("nsync")
        .about("encrypted file sync to infrastructure you own")
        .version(VERSION)
        .subcommand_required(false)
        .arg_required_else_help(true)
        .arg(
            Arg::new("init")
                .short('I')
                .long("init")
                .help("first time run to write a blank config")
                .action(ArgAction::SetTrue)
                .num_args(0),
        )
        .subcommand(
            Command::new("sync")
                .short_flag('S')
                .long_flag("sync")
                .about("Sync to your chosen provider")
                .arg_required_else_help(true)
                .arg(
                    Arg::new("file")
                        .short('f')
                        .long("file")
                        .conflicts_with("directory")
                        .help("sync a file ")
                        .action(ArgAction::Set)
                        .num_args(1..)
                        .value_parser(value_parser!(String)),
                )
                .arg(
                    Arg::new("directory")
                        .short('d')
                        .long("directory")
                        .conflicts_with("file")
                        .help("sync a directory")
                        .action(ArgAction::Set)
                        .num_args(1..),
                )
                .arg(
                    Arg::new("recursive")
                        .short('r')
                        .long("recursive")
                        .conflicts_with("file")
                        .help("sync a directory recursively")
                        .action(ArgAction::SetTrue)
                        .num_args(0)
                        .default_missing_value("true")
                        .requires("directory"),
                ),
        )
}
