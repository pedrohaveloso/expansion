#![cfg_attr(windows, windows_subsystem = "windows")]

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
            "--demo" => options.demo = true,
            "--tour" => options.tour = true,
            "--pause" => options.pause = true,
            "--keys" => options.keys = true,
            "--chart" => options.chart = true,
            "--board" => options.board = true,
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
            "--meter" => options.meter = true,
            "--join" => options.join = args.next(),
            "--doom" => options.doom = Some(number() as f64),
            "--ship" => options.ship = Some(number()),
            "--preset" => options.preset = number(),
            "--page" => options.page = number(),
            "--mode" => options.mode = number(),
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
    fn missing_values_fall_back() {
        let options = parse(["--shot"].into_iter().map(String::from));
        assert_eq!(options.shot, Some(("shot.png".into(), 5.0)));
    }
}
