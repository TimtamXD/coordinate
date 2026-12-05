use std::path::PathBuf;

pub const DEFAULT_PORT: u16 = 7420;
const DATA_FOLDER_NAME: &str = ".coordinate";
pub const HELP: &str = "Usage:
  coordinate                 start the dashboard and open it
  coordinate --port 8080     start on another port
  coordinate --no-open       start without opening the browser
  coordinate --tunnel        give web agents like Grok a public address (needs cloudflared)
  coordinate --share         let phones and laptops on your home network open it too
  coordinate --data <folder> keep the household data somewhere else
  coordinate mcp --key <key> talk MCP over standard input (for desktop AI apps)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartOptions {
    pub port: u16,
    pub data_folder: PathBuf,
    pub opens_browser: bool,
    pub is_shared_on_network: bool,
    pub opens_tunnel: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Start(StartOptions),
    Mcp { key: String, data_folder: PathBuf },
    Version,
}

pub fn parse_command(words: &[String], home: PathBuf) -> Result<Command, String> {
    let mut options = StartOptions {
        port: DEFAULT_PORT,
        data_folder: home.join(DATA_FOLDER_NAME),
        opens_browser: true,
        is_shared_on_network: false,
        opens_tunnel: false,
    };
    let mut key: Option<String> = None;
    let mut wants_mcp = false;
    let mut remaining = words.iter();
    while let Some(word) = remaining.next() {
        match word.as_str() {
            "start" => {}
            "mcp" => wants_mcp = true,
            "--version" => return Ok(Command::Version),
            "--no-open" => options.opens_browser = false,
            "--share" => options.is_shared_on_network = true,
            "--tunnel" => options.opens_tunnel = true,
            "--port" => {
                options.port = value_after(word, remaining.next())?
                    .parse()
                    .map_err(|_| format!("The port must be a number.\n\n{HELP}"))?
            }
            "--data" => options.data_folder = PathBuf::from(value_after(word, remaining.next())?),
            "--key" => key = Some(value_after(word, remaining.next())?.to_string()),
            unknown => return Err(format!("coordinate doesn't know \"{unknown}\".\n\n{HELP}")),
        }
    }
    if !wants_mcp {
        return Ok(Command::Start(options));
    }
    let key = key.ok_or_else(|| {
        format!("coordinate mcp needs your key: coordinate mcp --key <key>\n\n{HELP}")
    })?;
    Ok(Command::Mcp {
        key,
        data_folder: options.data_folder,
    })
}

fn value_after<'word>(flag: &str, value: Option<&'word String>) -> Result<&'word str, String> {
    value
        .map(String::as_str)
        .ok_or_else(|| format!("{flag} needs a value.\n\n{HELP}"))
}
