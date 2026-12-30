//! A small round trip using the shipped binary, no window or player slots.
//! The packager runs City, Households, then City again in one scratch
//! directory to prove the editions agree on what can safely be opened.
use super::{Game, Options, Path, play::Start};
#[cfg(not(feature = "households"))]
use std::fs;

pub fn run(mut options: Options, work: &Path) -> Result<(), String> {
    let city = work.join("bundle-city.annex");
    let home = work.join("bundle-household.annex");
    options.setup = false;
    options.preset = if city.exists() {
        Start::Empty
    } else {
        Start::Town
    };
    options.save_path = Some(if cfg!(feature = "households") {
        home.clone()
    } else {
        city.clone()
    });
    let mut g = Game::new(&options);
    #[cfg(feature = "households")]
    {
        if home.exists() {
            return Err("Use an empty test folder for household saves".into());
        }
        if city.exists() {
            g.import_city(&city);
        }
        let index = g
            .city
            .lots
            .iter()
            .enumerate()
            .filter(|(_, lot)| lot.stage == 1 && crate::life::Address::units(lot) > 0)
            .max_by_key(|(_, lot)| lot.occupied)
            .ok_or("No playable home after city import")?
            .0;
        let pop = g.simulation.stats.population();
        g.enter_home(index, 0)?;
        let f = g.life.family().ok_or("Did not enter the selected home")?;
        let id = f.id;
        let snapshot = serde_json::to_value(f).map_err(|e| e.to_string())?;
        g.save();
        g.leave_home();
        if g.life.family().is_some() {
            return Err("City mode retained the active household".into());
        }
        g.visit_family(id)?;
        g.leave_home();
        g.restore(false)?;
        let restored = g
            .life
            .family()
            .ok_or("The save did not return to household mode")?;
        if serde_json::to_value(restored).map_err(|e| e.to_string())? != snapshot
            || g.simulation.stats.population() != pop
        {
            return Err("The household or city population changed on reload".into());
        }
        println!(
            "Restored {} residents in a town of {pop}",
            restored.members.len()
        );
    }
    #[cfg(not(feature = "households"))]
    {
        if !city.exists() {
            g.save();
        }
        g.restore(false)?;
        if g.simulation.stats.population() == 0 {
            return Err("The sample city did not survive reload".into());
        }
        if home.exists() {
            let original = fs::read(&home).map_err(|e| e.to_string())?;
            g.slots = crate::save::Slots::new(Some(home.clone()));
            match g.restore(false) {
                Err(reason) if reason.contains("includes households") => {}
                result => {
                    return Err(format!(
                        "Expected a protected household save, got {result:?}"
                    ));
                }
            }
            if fs::read(home).map_err(|e| e.to_string())? != original {
                return Err("Household save changed in the city edition".into());
            }
        }
    }
    println!(
        "Annex {} package verified ({})",
        env!("CARGO_PKG_VERSION"),
        crate::EDITION
    );
    Ok(())
}
