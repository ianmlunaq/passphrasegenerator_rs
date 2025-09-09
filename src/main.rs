use std::error::Error;

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let ui = IanWin::new()?;

    ui.on_generate_passphrase({
        let ui_weak = ui.as_weak();
        move || {
            let ui = ui_weak.unwrap();
        }
    });

    ui.run()?;
    Ok(())
}
