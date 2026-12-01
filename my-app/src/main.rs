// use crate::prelude::*;

mod error;
mod prelude;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    println!("Hello, world!");

    Ok(())
}
