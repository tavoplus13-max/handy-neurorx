//! Handy NeuroRX hands-free mode.
//!
//! While the setting is on, the microphone stays open and the capture is cut
//! into utterances at each pause. Each utterance is transcribed locally:
//!
//! - microphone "closed": only the spoken command "abrir micrófono" (or one of
//!   its variants) is acted on; everything else is discarded.
//! - microphone "open": each utterance is pasted where the cursor is, until
//!   one ends with "cerrar micrófono", which is removed from the text.
//!
//! The dictation shortcut opens and closes the microphone in this mode.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};

use log::{debug, error, info, warn};
use tauri::{AppHandle, Manager};

use crate::audio_feedback::{play_feedback_sound, SoundType};
use crate::audio_toolkit::audio::UtteranceCallback;
use crate::audio_toolkit::VadPolicy;
use crate::managers::audio::AudioRecordingManager;
use crate::managers::transcription::TranscriptionManager;
use crate::settings::get_settings;

const BINDING_ID: &str = "hands_free";

/// Phrases that open the microphone (accents and case ignored).
const OPEN_COMMANDS: &[&str] = &[
    "abrir microfono",
    "abrir el microfono",
    "abre microfono",
    "abre el microfono",
    "activar microfono",
    "activar el microfono",
    "activa el microfono",
    "activa microfono",
];

/// Phrases that close the microphone (accents and case ignored).
const CLOSE_COMMANDS: &[&str] = &[
    "cerrar microfono",
    "cerrar el microfono",
    "cierra microfono",
    "cierra el microfono",
    "pausar microfono",
    "pausar el microfono",
    "pausa microfono",
    "pausa el microfono",
    "desactivar microfono",
    "desactivar el microfono",
];

/// A closed microphone only reacts to a short utterance: the command alone,
/// not a sentence of conversation that happens to contain it.
const MAX_EXTRA_WORDS_WHEN_CLOSED: usize = 2;

struct State {
    app: AppHandle,
    /// Dropping it ends the worker thread.
    utterances: Option<mpsc::Sender<Vec<f32>>>,
}

static STATE: OnceLock<Mutex<Option<State>>> = OnceLock::new();
static RUNNING: AtomicBool = AtomicBool::new(false);
static MIC_OPEN: AtomicBool = AtomicBool::new(false);

fn state() -> &'static Mutex<Option<State>> {
    STATE.get_or_init(|| Mutex::new(None))
}

/// Whether hands-free mode currently owns the microphone.
pub fn is_running() -> bool {
    RUNNING.load(Ordering::SeqCst)
}

/// Whether the hands-free microphone is open (dictating).
pub fn mic_is_open() -> bool {
    is_running() && MIC_OPEN.load(Ordering::SeqCst)
}

/// On macOS a left click on the menu-bar icon opens/closes the microphone
/// while hands-free mode runs; the menu stays on right click.
fn set_left_click(app: &AppHandle, toggles_mic: bool) {
    #[cfg(not(target_os = "windows"))]
    if let Some(tray) = app.tray_by_id("handy") {
        if let Err(e) = tray.set_show_menu_on_left_click(!toggles_mic) {
            warn!("Hands-free: could not change the menu-bar click: {e}");
        }
    }
    #[cfg(target_os = "windows")]
    let _ = (app, toggles_mic);
}

/// Start or stop hands-free mode to match the setting.
pub fn apply_setting(app: &AppHandle) {
    if get_settings(app).hands_free_mode {
        start(app);
    } else {
        stop(app);
    }
}

pub fn start(app: &AppHandle) {
    let mut guard = state().lock().unwrap();
    if guard.is_some() {
        return;
    }

    let tm = Arc::clone(&app.state::<Arc<TranscriptionManager>>());
    let rm = Arc::clone(&app.state::<Arc<AudioRecordingManager>>());
    if !tm.is_model_loaded() {
        tm.initiate_model_load(true);
    }
    if let Err(e) = rm.preload_vad() {
        warn!("Hands-free: VAD pre-load failed: {e}");
    }

    let (tx, rx) = mpsc::channel::<Vec<f32>>();
    let sender = Mutex::new(tx.clone());
    let callback: UtteranceCallback = Arc::new(move |samples: Vec<f32>| {
        let _ = sender.lock().unwrap().send(samples);
    });
    rm.set_utterance_callback(Some(callback));

    if let Err(e) = rm.try_start_recording(BINDING_ID, VadPolicy::HandsFree) {
        rm.set_utterance_callback(None);
        error!("Hands-free: could not open the microphone: {e:#}");
        return;
    }

    MIC_OPEN.store(false, Ordering::SeqCst);
    RUNNING.store(true, Ordering::SeqCst);
    set_left_click(app, true);
    let worker_app = app.clone();
    std::thread::Builder::new()
        .name("hands-free".into())
        .spawn(move || worker(worker_app, tm, rx))
        .ok();
    *guard = Some(State {
        app: app.clone(),
        utterances: Some(tx),
    });
    info!("Hands-free mode started (say \"abrir micrófono\")");
}

pub fn stop(app: &AppHandle) {
    let mut guard = state().lock().unwrap();
    let Some(mut st) = guard.take() else {
        return;
    };
    let was_open = MIC_OPEN.load(Ordering::SeqCst);
    RUNNING.store(false, Ordering::SeqCst);
    MIC_OPEN.store(false, Ordering::SeqCst);
    set_left_click(app, false);
    if was_open {
        crate::utils::hide_recording_overlay(app);
    }
    crate::tray::refresh_tray_icon(app);
    let rm = app.state::<Arc<AudioRecordingManager>>();
    rm.set_utterance_callback(None);
    let generation = rm.cancel_generation();
    let _ = rm.stop_recording(BINDING_ID, generation);
    st.utterances.take();
    info!("Hands-free mode stopped");
}

/// The dictation shortcut, while hands-free mode runs: open or close the mic.
pub fn toggle_from_shortcut() {
    let guard = state().lock().unwrap();
    if let Some(st) = guard.as_ref() {
        let open = !MIC_OPEN.load(Ordering::SeqCst);
        set_mic_open(&st.app, open);
    }
}

fn set_mic_open(app: &AppHandle, open: bool) {
    if MIC_OPEN.swap(open, Ordering::SeqCst) == open {
        return;
    }
    info!(
        "Hands-free: microphone {}",
        if open { "open" } else { "closed" }
    );
    play_feedback_sound(
        app,
        if open {
            SoundType::Start
        } else {
            SoundType::Stop
        },
    );
    if open {
        crate::utils::show_recording_overlay(app);
    } else {
        crate::utils::hide_recording_overlay(app);
    }
    crate::tray::refresh_tray_icon(app);
}

fn worker(app: AppHandle, tm: Arc<TranscriptionManager>, rx: mpsc::Receiver<Vec<f32>>) {
    while let Ok(mut samples) = rx.recv() {
        if !is_running() {
            break;
        }
        // Very short blips (a cough, a click) are not worth a model run.
        if samples.len() < crate::audio_toolkit::constants::WHISPER_SAMPLE_RATE as usize / 4 {
            continue;
        }
        // Whisper does better with at least a second of audio.
        let min = crate::audio_toolkit::constants::WHISPER_SAMPLE_RATE as usize * 5 / 4;
        if samples.len() < min {
            samples.resize(min, 0.0);
        }
        if !tm.is_model_loaded() {
            tm.initiate_model_load(false);
        }
        let text = match tm.transcribe(samples) {
            Ok(text) => text,
            Err(e) => {
                warn!("Hands-free: transcription failed: {e:#}");
                continue;
            }
        };
        if !is_running() {
            break;
        }
        handle_text(&app, &text);
    }
    debug!("Hands-free worker finished");
}

fn handle_text(app: &AppHandle, text: &str) {
    let open = MIC_OPEN.load(Ordering::SeqCst);
    match decide(open, text) {
        Decision::Ignore => {}
        Decision::Open => set_mic_open(app, true),
        Decision::Close(rest) => {
            paste(app, rest);
            set_mic_open(app, false);
        }
        Decision::Paste(text) => paste(app, text),
    }
}

fn paste(app: &AppHandle, text: String) {
    if text.trim().is_empty() {
        return;
    }
    let text = format!("{} ", text.trim());
    let app = app.clone();
    std::thread::Builder::new()
        .name("hands-free-paste".into())
        .spawn(move || {
            if let Err(e) = crate::utils::paste(text, app) {
                warn!("Hands-free: paste failed: {e}");
            }
        })
        .ok();
}

#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Ignore,
    Open,
    /// Close the microphone after pasting what came before the command.
    Close(String),
    Paste(String),
}

fn decide(mic_open: bool, text: &str) -> Decision {
    let words = words(text);
    if words.is_empty() {
        return Decision::Ignore;
    }
    if !mic_open {
        return match find_command(&words, OPEN_COMMANDS) {
            Some((start, end)) if words.len() - (end - start) <= MAX_EXTRA_WORDS_WHEN_CLOSED => {
                Decision::Open
            }
            _ => Decision::Ignore,
        };
    }
    let original: Vec<&str> = text.split_whitespace().collect();
    // "abrir micrófono" said again while open: drop it from the start.
    let mut first = 0;
    if let Some((0, end)) = find_command(&words, OPEN_COMMANDS) {
        first = end;
    }
    if let Some((start, _)) =
        find_command(&words[first..], CLOSE_COMMANDS).map(|(s, e)| (s + first, e + first))
    {
        return Decision::Close(join_original(&original, first, start));
    }
    Decision::Paste(join_original(&original, first, original.len()))
}

/// Words of `text`, lowercase, without accents or punctuation.
fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.chars()
                .filter_map(|c| match c {
                    'á' | 'Á' => Some('a'),
                    'é' | 'É' => Some('e'),
                    'í' | 'Í' => Some('i'),
                    'ó' | 'Ó' => Some('o'),
                    'ú' | 'Ú' | 'ü' | 'Ü' => Some('u'),
                    c if c.is_alphanumeric() => Some(c.to_lowercase().next().unwrap_or(c)),
                    _ => None,
                })
                .collect::<String>()
        })
        .collect()
}

/// First occurrence of any command, as a word range `(start, end)`.
fn find_command(words: &[String], commands: &[&str]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for command in commands {
        let cmd: Vec<&str> = command.split(' ').collect();
        if cmd.len() > words.len() {
            continue;
        }
        for start in 0..=words.len() - cmd.len() {
            if words[start..start + cmd.len()]
                .iter()
                .zip(&cmd)
                .all(|(w, c)| w == c)
            {
                let found = (start, start + cmd.len());
                if best.is_none_or(|b| found.0 < b.0 || (found.0 == b.0 && found.1 > b.1)) {
                    best = Some(found);
                }
                break;
            }
        }
    }
    best
}

/// The original words `from..to` (word indices match `words()`, which keeps
/// one entry per whitespace-separated token), without dangling punctuation.
fn join_original(original: &[&str], from: usize, to: usize) -> String {
    original[from.min(original.len())..to.min(original.len())]
        .join(" ")
        .trim_matches(|c: char| c == ',' || c == ';' || c == ':' || c.is_whitespace())
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_mic_opens_only_on_short_command() {
        assert_eq!(decide(false, "Abrir micrófono."), Decision::Open);
        assert_eq!(decide(false, "Activa el micrófono"), Decision::Open);
        assert_eq!(decide(false, "Bueno, abrir micrófono"), Decision::Open);
        assert_eq!(
            decide(false, "y entonces le dije que iba a abrir micrófono mañana"),
            Decision::Ignore
        );
        assert_eq!(
            decide(false, "Hallazgos sin alteraciones."),
            Decision::Ignore
        );
    }

    #[test]
    fn open_mic_pastes_and_closes() {
        assert_eq!(
            decide(true, "Sistema ventricular normal."),
            Decision::Paste("Sistema ventricular normal.".into())
        );
        assert_eq!(
            decide(true, "Sin lesiones agudas. Cerrar micrófono."),
            Decision::Close("Sin lesiones agudas.".into())
        );
        assert_eq!(
            decide(true, "Pausar micrófono"),
            Decision::Close(String::new())
        );
        assert_eq!(
            decide(true, "Abrir micrófono. Línea media centrada."),
            Decision::Paste("Línea media centrada.".into())
        );
    }
}
