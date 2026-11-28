use clap::{Args, Command, CommandFactory, Parser, Subcommand, ValueEnum};

use crate::exquis::midi::DeviceSelection;
use crate::exquis::proto::{Color, ColorCorrection, NamedZone};

/// Default `--output` MIDI port names, resolved at dispatch time per
/// backend (see `main.rs`). On Windows we connect to an existing virtual
/// cable (loopMIDI); on Linux/macOS xentool creates its own subscribable
/// port via ALSA seq / CoreMIDI, so the default is a backend-specific
/// name other apps (MOD pedalboard, Pianoteq, SuperCollider) will see.
/// On Android/Termux there are no MIDI ports at all, so both backends
/// default to OSC straight into sclang (see `midi_out::OscMidiOut`).
#[cfg(all(unix, not(target_os = "android")))]
pub const DEFAULT_OUTPUT_WOOTING: &str = "Xentool Wooting";
#[cfg(all(unix, not(target_os = "android")))]
pub const DEFAULT_OUTPUT_EXQUIS: &str = "Xentool Exquis MPE";
#[cfg(all(unix, not(target_os = "android")))]
pub const DEFAULT_OUTPUT_OPENXEN: &str = "Xentool openxen";
#[cfg(target_os = "android")]
pub const DEFAULT_OUTPUT_WOOTING: &str = "osc://127.0.0.1:57120";
#[cfg(target_os = "android")]
pub const DEFAULT_OUTPUT_EXQUIS: &str = "osc://127.0.0.1:57120";
#[cfg(not(unix))]
pub const DEFAULT_OUTPUT_WOOTING: &str = "loopMIDI Port";
#[cfg(not(unix))]
pub const DEFAULT_OUTPUT_EXQUIS: &str = "loopMIDI Port";
#[cfg(not(unix))]
pub const DEFAULT_OUTPUT_OPENXEN: &str = "loopMIDI Port";

/// Shared color-correction options for commands that send colors to the Exquis.
#[derive(Debug, Clone, Args)]
pub struct ColorCorrectionArgs {
    /// Gamma exponent applied to each channel (1.0 = identity; 2.2 darkens mids).
    #[arg(long, default_value_t = 1.0)]
    pub gamma: f32,
    /// Saturation multiplier (2.0 = default, compensates for Exquis LED desaturation).
    #[arg(long, default_value_t = 2.0)]
    pub saturation: f32,
    /// Per-channel brightness multiplier `r,g,b` (e.g. `1,1,0.5` to dim blue).
    #[arg(long, default_value = "1,1,1")]
    pub rgb_gain: String,
}

impl ColorCorrectionArgs {
    pub fn to_correction(&self) -> anyhow::Result<ColorCorrection> {
        let (r, g, b) = ColorCorrection::parse_rgb_gain(&self.rgb_gain)?;
        Ok(ColorCorrection {
            saturation: self.saturation,
            gamma: self.gamma,
            r_gain: r,
            g_gain: g,
            b_gain: b,
        })
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "xentool",
    version,
    about = "CLI for Intuitive Instruments Exquis MPE controllers and Wooting analog keyboards",
    arg_required_else_help = true,
    disable_help_subcommand = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Explain commands and usage.
    Help { command: Option<String> },
    /// (internal) Print the USB device behind `TERMUX_USB_FD`; used by the
    /// Android bootstrap to find the Exquis among `termux-usb -l` devices.
    #[command(hide = true, name = "usb-probe")]
    UsbProbe,
    /// List detected Exquis MIDI devices.
    List,
    /// Monitor incoming MIDI/MPE data.
    Midi(MidiArgs),
    /// Toggle current developer mode zones.
    Dev {
        #[arg(value_enum)]
        action: DevAction,
        #[arg(long = "zone", value_enum, num_args = 0.., value_delimiter = ',')]
        zones: Vec<NamedZone>,
    },
    /// Set all pads at once.
    Pads(PadsArgs),
    /// Set an individual pad color (uses MPE-safe snapshot by default).
    Pad {
        pad: u8,
        color: Color,
        #[arg(long)]
        device: Option<DeviceSelection>,
        /// Use legacy dev-mode takeover instead of MPE-safe snapshot.
        #[arg(long)]
        legacy: bool,
    },
    /// Load .xtn layout, set colors, retune via pitch bend, and monitor.
    Serve {
        /// Path to the .xtn or .wtn layout file. If omitted, the last used layout
        /// (from settings.json `last_wtn`/`last_xtn`) is resumed if present.
        file: Option<std::path::PathBuf>,
        /// Pitch bend range in semitones (must match synth setting). Default: 16.
        /// Set the synth's per-note PB range to ±1600 cents to match.
        #[arg(long, default_value_t = 16.0)]
        pb_range: f64,
        /// Gain applied to the player's X-axis pitch-bend portion before
        /// recombining with the tuning offset. The Exquis caps physical X
        /// output at ~±170 LSBs of the 14-bit range (~2 %), so amplification
        /// is needed to make X audible. Default: 15 (full slide ≈ ±a perfect
        /// fourth — sized for Indian meend / Arabic ornament work). Tuning
        /// offset is never scaled — only player expression.
        #[arg(long, default_value_t = 15.0)]
        x_gain: f64,
        /// Output MIDI port name. On Windows: existing virtual cable to
        /// connect to (default "loopMIDI Port"). On Linux/macOS: name of
        /// the virtual ALSA seq / CoreMIDI port xentool creates (default
        /// "Xentool Wooting" or "Xentool Exquis MPE", resolved per
        /// backend at dispatch time). Pass `Option::None` (i.e. don't
        /// pass `--output`) to use the per-backend default.
        #[arg(long)]
        output: Option<String>,
        /// Use MTS-ESP tuning instead of pitch bend retuning.
        #[arg(long)]
        mts_esp: bool,
        /// Start the Live HUD on a local web server. Off by default.
        #[arg(long)]
        hud: bool,
        /// Port for the Live HUD HTTP server. Default: 9099. Bound to
        /// `0.0.0.0` so phones / tablets on the LAN can connect.
        #[arg(long, default_value_t = 9099)]
        hud_port: u16,
        /// URL for the optional `xenharm_service` sidecar. The HUD probes
        /// `<URL>/health` at startup; if it answers, microtonal note glyphs
        /// (Bravura SMuFL) are fetched from `<URL>/v1/note-names`. Otherwise
        /// the HUD falls back to numeric labels.
        #[arg(long, default_value = crate::hud::xenharm::DEFAULT_URL)]
        xenharm_url: String,
        /// UDP port for OSC ingestion. The HUD listens for messages like
        /// `/xentool/param/<group>/<name> <value> [<unit>]` and
        /// `/xentool/event <text>` and renders them alongside the played
        /// notes. Pass `0` to disable. Default: 9000.
        #[arg(long, default_value_t = 9000)]
        osc_port: u16,
        /// Periodically broadcast the active tuning (`/xentool/tuning <edo>
        /// <pitch_offset> <layout_id>`) over UDP to a downstream OSC
        /// listener — typically SuperCollider on `127.0.0.1:57120`. Sent
        /// once at startup, on every layout cycle, and re-emitted every
        /// 3 s so a late-starting listener catches up. Off by default;
        /// the bundled `scripts\run-all-wooting.bat` enables it because
        /// the Wooting backend uses MTS-ESP and SC has no native MTS-ESP
        /// client.
        #[arg(long)]
        tune_supercollider: bool,
        /// Linux/Wooting only: also mirror the outgoing MIDI stream to a JACK
        /// MIDI output port (named `Xentool Wooting`) so JACK hosts like MODEP
        /// can subscribe directly. The normal virtual ALSA/CoreMIDI/loopMIDI
        /// output remains active.
        #[arg(long)]
        jack_midi_mirror: bool,
        /// Do not register as MTS-ESP master; only send MIDI. For a second xentool next to
        /// one that already owns the tuning (e.g. a Wooting next to an openxen module, both
        /// on the same loopMIDI port). Both layouts must use the same EDO and pitch offset.
        #[arg(long)]
        no_mts: bool,
        /// Start the local control API (key events, LED overlay, demonstration notes) for a
        /// program on this machine, e.g. the openxen tutor. Bound to 127.0.0.1. Same
        /// endpoints for every backend (openxen, Wooting, Exquis).
        #[arg(long)]
        api: bool,
        /// Port of the local control API. Default: 9098.
        #[arg(long, default_value_t = 9098)]
        api_port: u16,
        /// Run without the terminal UI (plain log, Ctrl-C to quit). Saves a
        /// lot of CPU on small hosts such as Android/Termux. Exquis only.
        #[arg(long)]
        no_tui: bool,
        #[command(flatten)]
        color: ColorCorrectionArgs,
    },
    /// Create a new empty layout file (.xtn / .wtn / .otn) for a given EDO and board count
    /// (all pads black/0/0), or with --from convert a layout for the same keyboard.
    New {
        /// Output layout path (must not exist).
        file: std::path::PathBuf,
        /// EDO tuning (steps per octave).
        #[arg(long)]
        edo: i32,
        /// Number of boards. Default 4.
        #[arg(long, default_value_t = 4)]
        boards: u8,
        /// Pitch offset. Default 0.
        #[arg(long, default_value_t = 0)]
        pitch_offset: i32,
        /// Overwrite if the file already exists.
        #[arg(long)]
        force: bool,
        /// Take the keys over from this layout file for the same keyboard, key by key
        /// (e.g. a Lumatone .ltn into an .otn). Edo is --edo; PitchOffset is --pitch-offset
        /// if given, else the file's.
        #[arg(long, value_name = "FILE")]
        from: Option<std::path::PathBuf>,
    },
    /// Load an .xtn layout file and apply colors to connected boards.
    Load {
        /// Path to the .xtn layout file.
        file: std::path::PathBuf,
        #[command(flatten)]
        color: ColorCorrectionArgs,
    },
    /// Check and change the order of the keyboard's boards (openxen modules).
    ///
    /// Lists the connected boards from left to right (position, colour, serial number,
    /// pinned in the settings or assigned automatically), lights each board in the colour
    /// of its position (1 red, 2 orange, 3 green, 4 blue, 5 white) and asks whether that is
    /// what you see. Answer n (or type the colours as you see them, left to right) to put
    /// them in order: the new order is pinned in settings.json (`openxen.boards`, serial →
    /// board; a backup copy is kept), applied at once, lit again and asked again.
    ///
    /// When you confirm (y or Enter), quit, do not answer in time or press Ctrl+C, the
    /// identification colours go away at once: with a `xentool serve` running the layout
    /// colours return, otherwise the LEDs go off.
    ///
    /// Works through a running `xentool serve --api` (the order changes while it plays), or
    /// on the modules directly when nothing is serving.
    Boards(BoardsArgs),
    /// List known hex-grid geometries (Exquis, Lumatone, Wooting).
    Geometries,
    /// Visualize one geometry as an SVG diagram of dots + neighbor connections.
    Geometry {
        /// Geometry name: `exquis`, `lumatone` (or `ltn`), `wooting` (or `wtn`).
        name: String,
        /// Number of Exquis boards to render (only used for `exquis`). Default 4.
        #[arg(long, default_value_t = 4)]
        boards: u8,
        /// Output SVG path. Default: a temp file that gets opened in the browser.
        #[arg(long)]
        out: Option<std::path::PathBuf>,
        /// Do not auto-open the SVG in the browser.
        #[arg(long)]
        no_open: bool,
    },
    /// Open a web-based visual editor for a layout file (.xtn, .wtn, .otn / .ltn).
    Edit {
        /// Path to the layout file; one that does not exist yet starts blank.
        file: std::path::PathBuf,
        /// HTTP port for the editor.
        #[arg(long, default_value_t = 8088)]
        port: u16,
        /// Auto-open the editor URL in the default browser after the server starts.
        #[arg(long)]
        open: bool,
        /// URL of the optional `xenharm_service` sidecar, which gives the note names
        /// the editor can show on the keys ("Names"). Without it that view shows numbers.
        #[arg(long, default_value = crate::hud::xenharm::DEFAULT_URL)]
        xenharm_url: String,
    },
    /// Set the color of a non-pad control (encoder, button, slider).
    Control {
        /// Control name or ID (e.g. "settings", "encoder-1", "110").
        control: String,
        /// Color to set.
        color: Color,
        #[arg(long, default_value = "all")]
        device: DeviceSelection,
    },
    /// Highlight MIDI notes on pads via channel 1 (works without dev mode).
    Highlight {
        /// MIDI note number to highlight (e.g. 60 for middle C)
        note: u8,
        /// Velocity (1-127 to turn on, 0 to turn off)
        #[arg(default_value_t = 127)]
        velocity: u8,
        #[arg(long, default_value = "all")]
        device: DeviceSelection,
    },
}

#[derive(Debug, Clone, Args)]
pub struct BoardsArgs {
    #[command(subcommand)]
    pub command: Option<BoardsCommand>,
    /// Longest time the boards stay lit while a question waits for its answer; then the
    /// lighting is put back and the command ends. With --yes or without a terminal: how
    /// long the colours are shown. 0 = list only, no lights, no question.
    #[arg(long, default_value_t = 60, global = true, value_name = "SECONDS")]
    pub seconds: u64,
    /// Do not ask whether the order is correct: show the colours for --seconds, then put
    /// the lighting back. (Also what happens when the input is not a terminal.)
    #[arg(long, short = 'y', global = true)]
    pub yes: bool,
    /// Port of the local API of a running `xentool serve --api`.
    #[arg(long, default_value_t = 9098, global = true)]
    pub api_port: u16,
}

#[derive(Debug, Clone, Subcommand)]
pub enum BoardsCommand {
    /// Put the boards in order: state the colours (or positions) as you SEE them from left
    /// to right, e.g. `xentool boards order orange red green blue white` or `... 2 1 3 4 5`.
    ///
    /// The new serial → board pinning is shown (before / after), written to settings.json
    /// for all connected modules (pins of modules that are not connected stay, unless a
    /// connected module now has their position: those are removed and named), applied at
    /// once and lit again for you to confirm.
    Order {
        /// Colour names (red, orange, green, blue, white; a beginning is enough) or
        /// positions (1..5), each connected board exactly once.
        #[arg(required = true, value_name = "COLOUR|POSITION")]
        seen: Vec<String>,
        /// Show the listing and the before / after; write and change nothing, no lights.
        #[arg(long)]
        dry_run: bool,
    },
    /// Pin every connected module to the position it has now (no reordering).
    Pin {
        /// Show what would be pinned; write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Remove a pin (the module then takes the lowest free position when it connects).
    Unpin {
        /// Serial number (or a beginning or end of it that fits one pinned module).
        serial: Option<String>,
        /// Remove every pin.
        #[arg(long)]
        all: bool,
        /// Show what would be removed; write nothing.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum DevAction {
    On,
    Off,
}

#[derive(Debug, Clone, Args)]
pub struct MidiArgs {
    #[arg(long)]
    pub device: Option<DeviceSelection>,
    #[arg(long, value_enum, default_value_t = MidiMode::Hybrid)]
    pub mode: MidiMode,
    #[arg(long, help = "Show only note and X/Y/Z MPE events")]
    pub mpe_only: bool,
    #[arg(long)]
    pub no_log: bool,
    #[arg(long)]
    pub log_raw: bool,
    #[arg(long)]
    pub log_file: Option<std::path::PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum MidiMode {
    Hybrid,
    Stream,
    Dashboard,
    Raw,
}

#[derive(Debug, Clone, Args)]
pub struct PadsArgs {
    #[command(subcommand)]
    pub command: PadsCommands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum PadsCommands {
    /// Set all pads black.
    Clear {
        #[arg(long, default_value = "all")]
        device: DeviceSelection,
        /// Use legacy dev-mode takeover instead of MPE-safe snapshot.
        #[arg(long)]
        legacy: bool,
    },
    /// Fill all pads with one color.
    Fill {
        color: Color,
        #[arg(long, default_value = "all")]
        device: DeviceSelection,
        /// Use legacy dev-mode takeover instead of MPE-safe snapshot.
        #[arg(long)]
        legacy: bool,
    },
    /// Write a simple test pattern.
    Test {
        #[arg(long, default_value = "all")]
        device: DeviceSelection,
        /// Use legacy dev-mode takeover instead of MPE-safe snapshot.
        #[arg(long)]
        legacy: bool,
    },
}

pub fn default_zone_mask() -> u8 {
    NamedZone::Pads.bit()
        | NamedZone::Encoders.bit()
        | NamedZone::Slider.bit()
        | NamedZone::UpDown.bit()
        | NamedZone::OtherButtons.bit()
}

impl Commands {
    pub fn list_command() -> Command {
        let cmd = Cli::command();
        cmd.find_subcommand("list").unwrap().clone()
    }

    pub fn midi_command() -> Command {
        let cmd = Cli::command();
        cmd.find_subcommand("midi").unwrap().clone()
    }

    pub fn dev_command() -> Command {
        let cmd = Cli::command();
        cmd.find_subcommand("dev").unwrap().clone()
    }

    pub fn pads_command() -> Command {
        let cmd = Cli::command();
        cmd.find_subcommand("pads").unwrap().clone()
    }

    pub fn pad_command() -> Command {
        let cmd = Cli::command();
        cmd.find_subcommand("pad").unwrap().clone()
    }

    pub fn load_command() -> Command {
        let cmd = Cli::command();
        cmd.find_subcommand("load").unwrap().clone()
    }

    pub fn control_command() -> Command {
        let cmd = Cli::command();
        cmd.find_subcommand("control").unwrap().clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn parses_pad_command() {
        let cli = Cli::parse_from(["xentool", "pad", "12", "amber", "--device", "2"]);
        match cli.command {
            Commands::Pad {
                pad,
                color,
                device,
                legacy,
            } => {
                assert_eq!(pad, 12);
                assert_eq!(color.red, 127);
                assert_eq!(device, Some(DeviceSelection::One(2)));
                assert!(!legacy);
            }
            _ => panic!("wrong command parsed"),
        }
    }

    #[test]
    fn parses_boards_commands() {
        let boards = |args: &[&str]| match Cli::parse_from([&["xentool", "boards"], args].concat()).command {
            Commands::Boards(b) => b,
            _ => panic!("wrong command parsed"),
        };
        let b = boards(&[]);
        assert!(b.command.is_none());
        assert_eq!((b.seconds, b.yes, b.api_port), (60, false, 9098));
        // the options are accepted before and after the subcommand
        let b = boards(&["order", "orange", "red", "3", "--dry-run", "--seconds", "5", "-y"]);
        assert_eq!((b.seconds, b.yes), (5, true));
        match b.command {
            Some(BoardsCommand::Order { seen, dry_run }) => assert_eq!((seen, dry_run), (vec!["orange".to_string(), "red".into(), "3".into()], true)),
            other => panic!("{other:?}"),
        }
        assert!(matches!(boards(&["--api-port", "9000", "pin"]).command, Some(BoardsCommand::Pin { dry_run: false })));
        assert!(matches!(boards(&["unpin", "--all"]).command, Some(BoardsCommand::Unpin { serial: None, all: true, dry_run: false })));
        assert!(Cli::try_parse_from(["xentool", "boards", "order"]).is_err(), "an order needs what is seen");
    }

    #[test]
    fn parses_default_midi_mode() {
        let cli = Cli::parse_from(["xentool", "midi"]);
        match cli.command {
            Commands::Midi(args) => {
                assert_eq!(args.mode, MidiMode::Hybrid);
                assert!(!args.mpe_only);
            }
            _ => panic!("wrong command parsed"),
        }
    }
}
