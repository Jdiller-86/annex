//! Line transactions carry only the prior orders. Streets, development,
//! treasury settlements and the current time are never rolled back.
use super::{Level, Line, MAX_LINES, Path};
use crate::{game::Game, tools::Edit};

#[derive(Debug, PartialEq, Eq)]
pub struct Quote {
    pub monthly: i64,
    pub launch: i64,
}

impl Game {
    pub fn line_quote(
        &self,
        id: Option<usize>,
        line: &Line,
        path: &Result<Path, &'static str>,
    ) -> Result<Quote, &'static str> {
        line.validate(&self.city)?;
        let mut old_cost = 0;
        let mut interrupted = false;
        if let Some(i) = id {
            let old = self
                .city
                .transit_lines
                .get(i)
                .ok_or("Line no longer exists")?;
            old_cost = self.simulation.network.lines.runs[i].cost;
            // A cut line may still be renamed, recoloured or suspended.
            interrupted = line.mode == old.mode
                && line.stops == old.stops
                && (line.level == old.level || line.level == Level::Paused);
        } else if self.city.transit_lines.len() >= MAX_LINES {
            return Err("32 lines in service. Remove a line first");
        }
        let monthly = match path {
            Ok(p) => line.operating_cost(p),
            Err(_) if interrupted => 0,
            Err(reason) => return Err(reason),
        };
        // Launching additional service costs one month of the increase.
        // Downgrades and cancellations are available even in debt.
        Ok(Quote {
            monthly,
            launch: (monthly - old_cost).max(0),
        })
    }

    pub fn save_line(&mut self, id: Option<usize>, mut line: Line) -> Result<usize, &'static str> {
        line.name = line.name.trim().to_owned();
        let net = &self.simulation.network;
        let quote = if let Some(i) = id
            && let Some(old) = self.city.transit_lines.get(i)
            && old.mode == line.mode
            && old.stops == line.stops
        {
            self.line_quote(id, &line, &net.lines.runs[i].path)?
        } else {
            self.line_quote(id, &line, &net.line_path(&self.city, &line))?
        };
        if quote.launch > self.city.cash.max(0) {
            return Err("Insufficient funds to launch this service");
        }
        let old = self.city.transit_lines.clone();
        let index = if let Some(i) = id {
            if old[i] == line {
                return Ok(i);
            }
            self.city.transit_lines[i] = line;
            i
        } else {
            self.city.transit_lines.push(line);
            old.len()
        };
        self.city.cash -= quote.launch;
        self.refresh_lines(&old);
        self.tools.remember(Edit::Lines {
            old,
            cost: quote.launch,
        });
        Ok(index)
    }

    pub fn remove_line(&mut self, index: usize) -> Result<(), &'static str> {
        if index >= self.city.transit_lines.len() {
            return Err("Line no longer exists");
        }
        let old = self.city.transit_lines.clone();
        self.city.transit_lines.remove(index);
        self.refresh_lines(&old);
        self.tools.remember(Edit::Lines { old, cost: 0 });
        Ok(())
    }

    pub(crate) fn refresh_lines(&mut self, old: &[Line]) {
        self.tools.cancel();
        self.tools.problem = None;
        self.simulation.change_lines(&self.city, old);
        self.traffic.refresh_edit(&self.city, &self.simulation);
        self.uploaded = None;
    }
}
