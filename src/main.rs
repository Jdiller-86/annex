#![cfg_attr(all(windows, feature = "windowed"), windows_subsystem = "windows")]
mod architecture;
mod benchmark;
mod brand;
mod camera;
mod career;
mod city;
mod climate;
mod construction;
mod council;
mod desktop;
mod district;
mod foliage;
mod gallery;
mod game;
mod hud;
#[cfg(test)]
mod interaction_tests;
mod jobs;
mod land;
#[cfg(feature = "households")]
mod life;
mod material;
mod mesh;
mod overlay;
mod play;
mod region;
mod render;
mod road;
mod save;
mod scenarios;
mod scene;
mod settings;
mod simulation;
mod sound;
mod spatial;
mod tools;
#[cfg(feature = "tour")]
mod tour;
mod traffic;
mod transit;
mod tutorial;
mod verify;

use game::{Game, Options};
use render::Renderer;

const EDITION: &str = if cfg!(feature = "households") {
    "households"
} else {
    "city"
};

fn main() {
    if std::env::args_os().any(|a| a == "--version" || a == "-V") {
        println!("Annex {} ({EDITION})", env!("CARGO_PKG_VERSION"));
        return;
    }
    if std::env::args_os().any(|a| a == "--help" || a == "-h") {
        println!(
            "Annex   ·   Build a river town\n\
             Usage   annex [options]\n\n\
             City and view\n  \
             --terrain basin|sound|highlands|delta   --seed NUMBER\n  \
             --town | --stress | --spread | --metropolis | --alder | --crossroads    Open a sample city\n  \
             --districts    Add a demonstration district plan\n  \
             --load   --save-path PATH\n  \
             --camera start|street|sidewalk|junction|skyline|river|bridge|overview|suburb|meadow|bank|shore\n  \
                      |quay|arc|terrace|bend|layout|crescent|flyover|market|approach|causeway\n  \
             --view X,Z,DISTANCE,PITCH,YAW (metres, degrees)   or --load --view F6|F7|F8\n  \
             --distance METRES   --hour HOUR   --minimap   --layer NAME\n  \
             --panel city|budget|trends|data|districts|region|climate|transit|help|terrain\n  \
             \u{20}       |milestones|problem|advisor|demand|taxes|departments|policies|loans\n  \
             \u{20}       |roads|blocks|zones|shops|civic|utilities|stops|bulldoze\n  \
             \u{20}       |title|pause|load|settings   --career   --clean\n\n\
             Climate   (K in game)\n  \
             --season auto|spring|summer|autumn|winter\n  \
             --weather auto|clear|cloudy|fog|rain|storm|snow\n  \
             Play follows the calendar and forecast. Captures and benchmarks default to summer and clear.\n\n\
             Display and evidence\n  \
             --size WIDTHxHEIGHT   --fullscreen   --vsync | --fps RATE | --uncapped\n  \
             --capture IMAGE.png   Render one offscreen view and exit\n  \
             --benchmark [--present] [--camera street|overview|orbit|construction|zoom|river|all|growth|play|planning|neighbourhood|woodland|meadow|home]\n  \
             --warmup COUNT   --frames COUNT   --trace   --report FILE.json\n  \
             --playtest | --verify-play | --verify-gallery | --verify-steady | --verify-water | --verify-expansion | --verify-council   --evidence DIRECTORY\n  \
             --verify-package city|households SCRATCH_DIRECTORY    Test an extracted desktop build\n\
             --record-tour NAME.mp4 [--postcard|--rooftops] [--draft]   Requires the tour build feature and FFmpeg"
        );
        #[cfg(feature = "households")]
        println!(
            "\nHouseholds\n  --household [--home house|shared|flat|LOT] [--perspective]   --benchmark --camera home|studio|shop|handoff\n  --practice   Isolated playtest home. F12 resets, Shift+F12 prepares an active order.\n  --verify-households | --verify-people | --verify-actions [--evidence DIRECTORY] [--record-motion]"
        );
        return;
    }
    if let Some(folder) = std::env::args_os()
        .skip_while(|a| a != "--export-icons")
        .nth(1)
    {
        brand::export(std::path::Path::new(&folder)).expect("generate desktop icons");
        return;
    }
    let options = Options::parse();
    let mut args = std::env::args_os().skip_while(|a| a != "--verify-package");
    if args.next().is_some() {
        let (Some(wanted), Some(folder)) = (args.next(), args.next()) else {
            eprintln!("Specify an edition and scratch directory");
            std::process::exit(2);
        };
        if wanted != EDITION {
            eprintln!("Wrong edition. Running {EDITION}, expected {wanted:?}");
            std::process::exit(2);
        }
        if let Err(problem) = verify::package::run(options, std::path::Path::new(&folder)) {
            eprintln!("{problem}");
            std::process::exit(1);
        }
        return;
    }
    #[cfg(not(feature = "households"))]
    if std::env::args_os().any(|a| a == "--household" || a == "--home" || a == "--practice") {
        eprintln!("Open Annex City & Households to play a family.");
        std::process::exit(2);
    }
    if let Some(path) = std::env::args_os()
        .skip_while(|v| v != "--record-tour")
        .nth(1)
    {
        #[cfg(feature = "tour")]
        if let Err(error) = tour::record(options, path.into()) {
            eprintln!("Walkthrough: {error}");
            std::process::exit(1);
        } else {
            return;
        }
        #[cfg(not(feature = "tour"))]
        {
            let _ = path;
            eprintln!("Use cargo run --release --features tour -- --record-tour PATH.mp4");
            std::process::exit(2);
        }
    }
    if std::env::args().any(|s| s == "--verify-water") {
        gallery::water::run(options);
        return;
    }
    if std::env::args().any(|s| s == "--verify-steady") {
        gallery::steady::run(options);
        return;
    }
    if std::env::args().any(|s| s == "--verify-gallery") {
        gallery::run(options);
        return;
    }
    if std::env::args().any(|s| s == "--verify-council") {
        verify::council::run(options);
        return;
    }
    if std::env::args().any(|s| s == "--verify-expansion") {
        verify::expansion::run(options);
        return;
    }
    if std::env::args().any(|s| {
        matches!(
            s.as_str(),
            "--verify-households" | "--verify-people" | "--verify-actions"
        )
    }) {
        #[cfg(feature = "households")]
        return life::replay::run(options);
        #[cfg(not(feature = "households"))]
        {
            eprintln!("Households are available in the expanded build.");
            std::process::exit(2);
        }
    }
    if std::env::args().any(|s| s == "--verify-play") {
        verify::run(options);
        return;
    }
    if std::env::args().any(|s| s == "--playtest") {
        let land = land::Land::generate(options.seed);
        if let Err(err) = play::metropolis(&land, true) {
            eprintln!("{err}");
            std::process::exit(1);
        }
        return;
    }
    #[cfg(feature = "households")]
    let practice = std::env::args_os().any(|a| a == "--practice");
    #[cfg(feature = "households")]
    let options = if practice {
        life::practice::options(options).unwrap_or_else(|reason| {
            eprintln!("{reason}");
            std::process::exit(2);
        })
    } else {
        options
    };
    let mut game = Game::new(&options);
    #[cfg(feature = "households")]
    if practice {
        game.begin_practice();
    }
    // The player should have time to examine the same starting accounts
    // and bottlenecks whether a sample opens from the picker or the CLI.
    if options.preset != play::Start::Empty && !options.benchmark && !options.load {
        game.set_speed(0);
    }
    if options.load {
        if let Err(e) = game.restore(false) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        game.climate = options.climate.apply(game.climate.settings);
        // Installing a save restores the player's view and clears modal
        // state. Explicit capture controls belong to the restored city.
        if std::env::args().any(|a| a == "--layer") {
            game.overlay = options.layer;
        }
        if options.pane != tools::Pane::None {
            game.toggle_pane(options.pane);
        }
        game.open_requested_controls(&options);
    }
    if let Some(value) = &options.framing {
        if options.benchmark {
            eprintln!("Benchmarks use repeatable camera paths. Choose one with --camera.");
            std::process::exit(2);
        }
        game.frame_argument(value).unwrap_or_else(|err| {
            eprintln!("{err}");
            std::process::exit(2)
        });
    }
    game.aim(&options);
    if options.benchmark && !options.present {
        benchmark::offscreen(game, &options);
    } else if let Some(path) = &options.capture {
        let mut renderer = pollster::block_on(Renderer::new(None, options.size, &game.land, false));
        let ctx = egui::Context::default();
        for _ in 0..15 {
            game.draw(&mut renderer, &ctx, egui::RawInput::default(), None);
        }
        game.draw(&mut renderer, &ctx, egui::RawInput::default(), Some(path));
        println!(
            "Saved {} at {:?}: {:?}",
            path.display(),
            renderer.size,
            game.counts
        );
    } else {
        desktop::run(game, options);
    }
}
