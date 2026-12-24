use std::io::{self, Write};

mod game;

#[derive(Clone, Copy)]
enum LaunchMode {
    Terminal,
    Desktop,
}

fn main() -> eframe::Result {
    let mode = match std::env::args().nth(1).as_deref() {
        Some("--terminal") => LaunchMode::Terminal,
        Some("--desktop") => LaunchMode::Desktop,
        _ => choose_launch_mode(),
    };

    match mode {
        LaunchMode::Terminal => {
            game::run();
            Ok(())
        }
        LaunchMode::Desktop => game::run_desktop(),
    }
}

// Demande quel mode lancer quand aucune option n’est passée en argument.
fn choose_launch_mode() -> LaunchMode {
    println!("RPG Combat");
    println!("1. Terminal");
    println!("2. Interface graphique (bêta)");

    loop {
        print!("Choix [1/2] : ");
        if io::stdout().flush().is_err() {
            return LaunchMode::Desktop;
        }

        let mut choice = String::new();
        match io::stdin().read_line(&mut choice) {
            Ok(0) | Err(_) => return LaunchMode::Desktop,
            Ok(_) => match choice.trim() {
                "1" => return LaunchMode::Terminal,
                "2" => return LaunchMode::Desktop,
                _ => println!("Choix invalide. Saisis 1 ou 2."),
            },
        }
    }
}
