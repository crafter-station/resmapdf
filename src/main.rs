mod error;
mod font_opt;
mod img_decode;
mod inspect;
mod io_safe;
mod mrc;
mod ops;
mod opt_v2;
mod pdf;
mod pdf_apply;
mod rdo;
mod setup;
mod skills;
mod struct_opt;

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

use crate::error::{EXIT_OK, ResmaError, ResmaResult};
use crate::inspect::run_inspect;
use crate::io_safe::{parse_byte_size, write_atomic};
use crate::ops::{
    VerifyOptions, run_img2pdf, run_merge, run_pages, run_sheet, run_strip, run_verify,
};
use crate::opt_v2::{OptOptions, run_opt};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CompressPreset {
    Lossless,
    High,
    Balanced,
    Small,
}

#[derive(Parser)]
#[command(
    name = "resma",
    version,
    about = "ResmaPDF CLI: local-first, agent-native PDF toolkit with deterministic transforms and visual proof"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Setup {
        #[arg(long)]
        force: bool,
    },
    Inspect {
        input: PathBuf,
        #[arg(long)]
        json: bool,
    },
    #[command(alias = "opt")]
    Compress {
        input: PathBuf,
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[arg(long)]
        target: Option<String>,
        #[arg(long, value_enum, default_value_t = CompressPreset::Balanced)]
        preset: CompressPreset,
        #[arg(long)]
        min_ssimulacra2: Option<f64>,
        #[arg(long)]
        no_mrc: bool,
        #[arg(long)]
        no_fonts: bool,
        #[arg(long)]
        strip: bool,
        #[arg(long)]
        in_place: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        break_signatures: bool,
        #[arg(long)]
        verify_all: bool,
        #[arg(long)]
        receipt: Option<PathBuf>,
    },
    Merge {
        inputs: Vec<PathBuf>,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long)]
        break_signatures: bool,
    },
    Pages {
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long)]
        select: Option<String>,
        #[arg(long)]
        rotate: Option<i32>,
        #[arg(long)]
        in_place: bool,
        #[arg(long)]
        break_signatures: bool,
    },
    Strip {
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long)]
        in_place: bool,
        #[arg(long)]
        break_signatures: bool,
    },
    Img2pdf {
        inputs: Vec<PathBuf>,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long, default_value_t = 82)]
        quality: u8,
    },
    Sheet {
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long)]
        select: Option<String>,
        #[arg(long, default_value_t = 4)]
        cols: usize,
        #[arg(long, default_value_t = 320)]
        cell_width: u32,
    },
    #[command(alias = "diff")]
    Verify {
        input: PathBuf,
        #[arg(long)]
        max_size: Option<String>,
        #[arg(long)]
        pages: Option<usize>,
        #[arg(long)]
        against: Option<PathBuf>,
        #[arg(long, default_value_t = 0.90)]
        min_ssim: f64,
        #[arg(long)]
        text_present: Vec<String>,
        #[arg(long)]
        text_absent: Vec<String>,
    },
    Skills {
        #[command(subcommand)]
        action: SkillsAction,
    },
}

#[derive(Subcommand)]
enum SkillsAction {
    List,
    Get {
        #[arg(default_value = "core")]
        name: String,
    },
    Install {
        #[arg(long)]
        dir: Option<PathBuf>,
    },
}

fn main() {
    let cli = Cli::parse();
    match dispatch(cli.command) {
        Ok(out) => {
            println!("{out}");
            std::process::exit(EXIT_OK);
        }
        Err(err) => {
            let payload = serde_json::to_string_pretty(&err.payload())
                .unwrap_or_else(|_| format!("{{\"ok\":false,\"message\":\"{}\"}}", err.message));
            eprintln!("{payload}");
            std::process::exit(err.exit_code);
        }
    }
}

fn dispatch(cmd: Command) -> ResmaResult<String> {
    match cmd {
        Command::Setup { force } => {
            let path = setup::run_setup(force)
                .map_err(|e| ResmaError::bad_input(format!("setup failed: {e}")))?;
            to_pretty(&serde_json::json!({ "ok": true, "pdfium_lib": path.display().to_string() }))
        }
        Command::Inspect { input, .. } => to_pretty(&run_inspect(&input)?),
        Command::Compress {
            input,
            output,
            target,
            preset,
            min_ssimulacra2,
            no_mrc,
            no_fonts,
            strip,
            in_place,
            dry_run,
            break_signatures,
            verify_all,
            receipt,
        } => {
            let target_bytes = match target {
                Some(ref t) => Some(parse_byte_size(t)?),
                None => None,
            };
            let (default_floor, lossless_only) = match preset {
                CompressPreset::Lossless => (99.5, true),
                CompressPreset::High => (75.0, false),
                CompressPreset::Balanced => (62.0, false),
                CompressPreset::Small => (50.0, false),
            };
            let floor = min_ssimulacra2.unwrap_or(default_floor);
            let res = run_opt(OptOptions {
                input: &input,
                output: output.as_deref(),
                target_bytes,
                min_ssimulacra2: floor,
                lossless_only,
                allow_mrc: !no_mrc,
                allow_fonts: !no_fonts,
                strip_metadata: strip,
                in_place,
                dry_run,
                break_signatures,
                verify_all,
            })?;
            let json = to_pretty(&res)?;
            if let Some(rpath) = receipt {
                write_atomic(&rpath, json.as_bytes())?;
            }
            Ok(json)
        }
        Command::Merge {
            inputs,
            output,
            break_signatures,
        } => to_pretty(&run_merge(&inputs, &output, break_signatures)?),
        Command::Pages {
            input,
            output,
            select,
            rotate,
            in_place,
            break_signatures,
        } => to_pretty(&run_pages(
            &input,
            &output,
            select.as_deref(),
            rotate,
            in_place,
            break_signatures,
        )?),
        Command::Strip {
            input,
            output,
            in_place,
            break_signatures,
        } => to_pretty(&run_strip(&input, &output, in_place, break_signatures)?),
        Command::Img2pdf {
            inputs,
            output,
            quality,
        } => to_pretty(&run_img2pdf(&inputs, &output, quality)?),
        Command::Sheet {
            input,
            output,
            select,
            cols,
            cell_width,
        } => to_pretty(&run_sheet(
            &input,
            &output,
            select.as_deref(),
            cols,
            cell_width,
        )?),
        Command::Verify {
            input,
            max_size,
            pages,
            against,
            min_ssim,
            text_present,
            text_absent,
        } => {
            let max_bytes = match max_size {
                Some(ref s) => Some(parse_byte_size(s)?),
                None => None,
            };
            to_pretty(&run_verify(VerifyOptions {
                path: &input,
                max_size: max_bytes,
                expected_pages: pages,
                against: against.as_deref(),
                min_ssim,
                text_present: &text_present,
                text_absent: &text_absent,
            })?)
        }
        Command::Skills { action } => match action {
            SkillsAction::List => to_pretty(&skills::list_skills()),
            SkillsAction::Get { name } => skills::get_skill(&name),
            SkillsAction::Install { dir } => to_pretty(&skills::install_skills(dir)?),
        },
    }
}

fn to_pretty<T: serde::Serialize>(val: &T) -> ResmaResult<String> {
    serde_json::to_string_pretty(val)
        .map_err(|e| ResmaError::bad_input(format!("json serialization failed: {e}")))
}
