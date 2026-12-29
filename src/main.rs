#![cfg_attr(windows, windows_subsystem = "windows")]

use expansion::sim::fit::{Bay, Cooling, Fit, Plating};
use expansion::view::reel::Reel;
use expansion::view::{Options, run};
use mimalloc::MiMalloc;

#[global_allocator]
static MEMORY: MiMalloc = MiMalloc;

fn main() -> bevy::app::AppExit {
    run(parse(std::env::args().skip(1)))
}

fn parse(mut args: impl Iterator<Item = String>) -> Options {
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        let mut number = || {
            args.next()
                .and_then(|value| value.parse().ok())
                .unwrap_or(0)
        };
        match arg.as_str() {
            "--windowed" => options.windowed = true,
            "--at" => {
                let mut pixels = || args.next().and_then(|value| value.parse().ok());
                options.at = pixels().zip(pixels());
            }
            "--demo" => options.demo = true,
            "--roam" => options.roam = true,
            "--tour" => options.tour = true,
            "--pause" => options.pause = true,
            "--keys" => options.keys = true,
            "--chart" => options.chart = true,
            "--board" => options.board = true,
            "--scores" => options.scores = true,
            "--weapon" => options.weapon = number(),
            "--host" => options.host = true,
            "--guests" => options.guests = number(),
            "--seed" => options.seed = Some(number() as u64),
            "--film" => {
                let folder = args.next().unwrap_or_else(|| "film".into());
                let mut second = || args.next().and_then(|value| value.parse().ok());
                let (from, to) = (second().unwrap_or(0.0), second().unwrap_or(3.0));
                options.film = Some(Reel {
                    folder: folder.into(),
                    from,
                    to,
                });
            }
            "--card" => options.card = Some(number().clamp(1, 100) as u8),
            "--meter" => options.meter = true,
            "--join" => options.join = args.next(),
            "--doom" => options.doom = Some(number() as f64),
            "--fit" => options.fit = args.next().and_then(|parts| fit(&parts)),
            "--ship" => options.ship = Some(number()),
            "--preset" => options.preset = number(),
            "--page" => options.page = number(),
            "--slot" => options.slot = number(),
            "--mode" => options.mode = number(),
            "--skill" => options.skill = Some(number() as f64 / 100.0),
            "--place" => options.place = number(),
            "--rate" => options.rate = Some(number() as f64),
            "--distance" => options.distance = Some(number() as f64),
            "--album" => options.album = args.next().map(Into::into),
            "--burst" => options.burst = number() as u32,
            "--shot" => {
                let path = args.next().unwrap_or_else(|| "shot.png".into());
                let after = args.next().and_then(|value| value.parse().ok());
                options.shot = Some((path.into(), after.unwrap_or(5.0)));
            }
            _ => {}
        }
    }
    options
}

/// Six digits, one for each line of the workshop, and one more for the coat of paint: `000211` is spaced armour, armoured
/// radiators and a heat sink.
fn fit(parts: &str) -> Option<Fit> {
    let digits: Vec<usize> = parts
        .chars()
        .map(|digit| digit.to_digit(10).map(|digit| digit as usize))
        .collect::<Option<_>>()?;
    let (parts, paint) = digits.split_at_checked(6)?;
    let [rail, cannon, special, plating, cooling, bay] = *parts else {
        return None;
    };
    let paint = match paint {
        [] => 0,
        [paint] => *paint as u8,
        _ => return None,
    };
    Some(Fit {
        rail: rail as u8,
        cannon: cannon as u8,
        special: special as u8,
        plating: *Plating::ALL.get(plating)?,
        cooling: *Cooling::ALL.get(cooling)?,
        bay: *Bay::ALL.get(bay)?,
        paint,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_are_read_in_any_order() {
        let args = [
            "--preset", "2", "--demo", "--shot", "a.png", "7.5", "--bogus",
        ];
        let options = parse(args.into_iter().map(String::from));
        assert_eq!(options.preset, 2);
        assert!(options.demo && options.ship.is_none());
        assert_eq!(options.shot, Some(("a.png".into(), 7.5)));
    }

    #[test]
    fn a_fit_takes_one_digit_for_each_line() {
        let wanted = Fit {
            cannon: 1,
            plating: Plating::Carbon,
            bay: Bay::Phantoms,
            ..Fit::default()
        };
        assert_eq!(fit("010302"), Some(wanted));
        for wrong in ["", "01030", "01030200", "01030x", "000900"] {
            assert_eq!(fit(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn missing_values_fall_back() {
        let options = parse(["--shot"].into_iter().map(String::from));
        assert_eq!(options.shot, Some(("shot.png".into(), 5.0)));
    }
}
