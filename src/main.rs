use clap::{ArgAction, Parser};
use cmd_lib::{run_cmd, run_fun};
use std::{env, path::Path};

fn main() -> anyhow::Result<()> {
    set_up()?;
    run_args()?;
    Ok(())
}

fn to_dir(dir: &str) -> anyhow::Result<()> {
    env::set_current_dir(Path::new(dir))?;
    Ok(())
}

fn set_up() -> anyhow::Result<()> {
    to_dir(format!("{}/.config", env::var("HOME")?).as_str())?;
    run_fun!(mkdir -p feh-bg-loader/images)?;
    to_dir("feh-bg-loader")?;
    if run_fun!(ls bg_image).is_err() {
        run_fun!(touch bg_image)?;
    }
    Ok(())
}

fn set_image_bg(path: &str) -> anyhow::Result<()> {
    if run_fun!(ls images | grep $path).is_err() {
        return Err(anyhow::anyhow!(format!("Not found images {}", path)));
    }
    run_cmd!(echo $path > ./bg_image)?;
    Ok(())
}

fn load_images() -> anyhow::Result<()> {
    let image_path = run_fun!(cat bg_image)?;
    println!("{}", image_path);
    if image_path.is_empty() {
        return Err(anyhow::anyhow!("file image not found"));
    }
    run_fun!(feh "--bg-scale" images/$image_path)?;
    Ok(())
}

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(short, long, default_value=None)]
    set_image: Option<String>,
    #[arg(short, long, default_value_t = false, action = ArgAction::SetTrue)]
    load: bool,
}

fn run_args() -> anyhow::Result<()> {
    let args = Args::parse();
    match args.set_image {
        Some(v) => {
            if v.trim().is_empty() {
                println!("set_image is empty");
            } else {
                set_image_bg(&v)?;
            }
        }
        None => {}
    }
    match args.load {
        true => load_images()?,
        false => {}
    }
    Ok(())
}
