//! A day behind the counter, without waiting for it to pass.

use std::io::{self, BufWriter, Write};

use chrono::{NaiveDate, TimeDelta};

use super::{Cafe, metrics, rng::Rng};
use crate::config::{Generate, Options};
use crate::menu::MENU;
use crate::state::Order;

pub fn generate(options: Options, args: Generate) -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());

    // The calendar drives the thermometers. Moving the history to yesterday
    // must not change the weather, even across seasons or time zones.
    let opening = NaiveDate::from_ymd_opt(2025, 6, 1)
        .and_then(|date| date.and_hms_opt(8, 0, 0))
        .expect("fixed café opening");
    let mut cafe = Cafe::open_at(options.features, options.metrics, opening);

    // Adding a thermometer must not change who comes through the door.
    let mut customers = Rng::seeded(args.seed);
    let mut weather = Rng::seeded(!args.seed);
    let start = args.start.timestamp_millis();

    for elapsed in 0..args.duration {
        if elapsed > 0 {
            if elapsed.is_multiple_of(60) {
                let now = opening + TimeDelta::seconds(i64::from(elapsed));
                cafe.tick_thermometers(&mut weather, now);
            }

            // On average one order every 45 seconds. A refused order prompts
            // a delivery for the next customer, not a sale for this one.
            if customers.below(45) == 0 {
                let drink = customers.below(MENU.len() as u64) as usize;
                if let Order::OutOf(ingredient) = cafe.brew_and_count(drink)
                    && let Some(shelf) = &mut cafe.inventory
                {
                    shelf.take_delivery(ingredient);
                }
            }
        }

        if elapsed.is_multiple_of(args.scrape_interval) {
            let timestamp = start + i64::from(elapsed) * 1000;
            let scrape = metrics::exposition(&cafe.measurements());
            for sample in scrape.lines().filter(|line| !line.starts_with('#')) {
                writeln!(out, "{sample} {timestamp}")?;
            }
        }
    }

    out.flush()
}
