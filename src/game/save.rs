//! Sauvegarde locale de l'équipe, avec un format simple et une version explicite.

use std::fs;
use std::path::Path;

use combat::Character;

const SAVE_FILE: &str = "rpg_combat.sav";
const BACKUP_FILE: &str = "rpg_combat.sav.bak";
const SAVE_VERSION: &str = "RUST_COMBAT_SAVE|1";
const MAX_SAVE_BYTES: u64 = 1_000_000;

// Vérifie si un fichier de sauvegarde est présent.
pub(super) fn exists() -> bool {
    Path::new(SAVE_FILE).is_file() || Path::new(BACKUP_FILE).is_file()
}

// Lit le fichier de sauvegarde et reconstruit la partie.
pub(super) fn load() -> Result<(Character, Vec<Character>), String> {
    match load_file(SAVE_FILE) {
        Ok(party) => Ok(party),
        Err(primary_error) if Path::new(BACKUP_FILE).is_file() => {
            let party = load_file(BACKUP_FILE).map_err(|backup_error| {
                format!(
                    "sauvegarde principale : {primary_error}; copie de secours : {backup_error}"
                )
            })?;
            // Restore the backup so the next normal save can rotate it safely.
            let _ = fs::copy(BACKUP_FILE, SAVE_FILE);
            Ok(party)
        }
        Err(error) => Err(error),
    }
}

// Lit un fichier de sauvegarde et reconstruit les personnages qu’il contient.
fn load_file(path: &str) -> Result<(Character, Vec<Character>), String> {
    let metadata = fs::metadata(path).map_err(|error| error.to_string())?;
    if metadata.len() > MAX_SAVE_BYTES {
        return Err("fichier de sauvegarde trop volumineux".to_owned());
    }
    let contents = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let mut lines = contents.lines();
    if lines.next() != Some(SAVE_VERSION) {
        return Err("version de sauvegarde inconnue".to_owned());
    }
    let member_count: usize = lines
        .next()
        .ok_or_else(|| "nombre de personnages manquant".to_owned())?
        .parse()
        .map_err(|_| "nombre de personnages invalide".to_owned())?;
    if !(1..=4).contains(&member_count) {
        return Err("la sauvegarde doit contenir de 1 à 4 personnages".to_owned());
    }
    let mut members = Vec::with_capacity(member_count);
    for _ in 0..member_count {
        let record = lines
            .next()
            .ok_or_else(|| "fiche de personnage manquante".to_owned())?;
        members.push(Character::from_save_record(record)?);
    }
    if lines.any(|line| !line.trim().is_empty()) {
        return Err("données supplémentaires dans la sauvegarde".to_owned());
    }
    let mut members = members.into_iter();
    let hero = members.next().ok_or_else(|| "héros manquant".to_owned())?;
    Ok((hero, members.collect()))
}

// Sérialise puis écrit l’équipe dans le fichier de sauvegarde.
pub(super) fn save(hero: &Character, companions: &[Character]) -> Result<(), String> {
    if companions.len() > 3 {
        return Err("le groupe dépasse la taille maximale".to_owned());
    }
    let mut contents = format!("{SAVE_VERSION}\n{}\n", companions.len() + 1);
    contents.push_str(&hero.to_save_record());
    contents.push('\n');
    for companion in companions {
        contents.push_str(&companion.to_save_record());
        contents.push('\n');
    }
    if contents.len() as u64 > MAX_SAVE_BYTES {
        return Err("sauvegarde trop volumineuse".to_owned());
    }

    let temp_file = "rpg_combat.sav.tmp";
    let backup_file = BACKUP_FILE;
    fs::write(temp_file, contents).map_err(|error| error.to_string())?;

    if Path::new(SAVE_FILE).exists() {
        if Path::new(backup_file).exists() {
            fs::remove_file(backup_file).map_err(|error| error.to_string())?;
        }
        fs::rename(SAVE_FILE, backup_file).map_err(|error| error.to_string())?;
    }
    if let Err(error) = fs::rename(temp_file, SAVE_FILE) {
        if Path::new(backup_file).exists() {
            let _ = fs::rename(backup_file, SAVE_FILE);
        }
        return Err(error.to_string());
    }
    if Path::new(backup_file).exists() {
        fs::remove_file(backup_file).map_err(|error| error.to_string())?;
    }
    Ok(())
}
