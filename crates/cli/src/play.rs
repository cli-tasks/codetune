//! Reproducción en vivo opcional (feature `live`, cpal).

use anyhow::Result;
use codetune_theory::{MusicConfig, NoteEvent};

#[cfg(not(feature = "live"))]
pub fn play_notes(_notes: &[NoteEvent], _music: &MusicConfig, _no_progress: bool) -> Result<()> {
    Err(crate::util::ExitError::new(
        3,
        "el modo en vivo requiere compilar con --features live (depende del backend de audio del sistema)",
    )
    .into())
}

#[cfg(feature = "live")]
pub fn play_notes(notes: &[NoteEvent], music: &MusicConfig, no_progress: bool) -> Result<()> {
    use crate::util::{ensure_not_canceled, is_tty};
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::BufferSize;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| anyhow::anyhow!("no hay dispositivo de salida de audio disponible"))?;
    let supported = device
        .default_output_config()
        .map_err(|e| anyhow::anyhow!("no se pudo obtener la configuración de audio: {e}"))?;
    let config = supported.config();
    let sample_rate = config.sample_rate;
    let channels = config.channels as usize;

    let mut music = music.clone();
    music.sample_rate = sample_rate;
    let buffer = Arc::new(codetune_synth::render_all(notes, &music));
    ensure_not_canceled()?;

    struct State {
        pos: usize,
        paused: bool,
        volume: f32,
        stop: bool,
        done: bool,
    }
    let state = Arc::new(Mutex::new(State {
        pos: 0,
        paused: false,
        volume: 0.9,
        stop: false,
        done: false,
    }));

    let cb_state = Arc::clone(&state);
    let cb_buffer = Arc::clone(&buffer);
    let stream = device
        .build_output_stream(
            cpal::StreamConfig {
                channels: config.channels,
                sample_rate: config.sample_rate,
                buffer_size: BufferSize::Default,
            },
            move |data: &mut [f32], _| {
                let mut st = match cb_state.lock() {
                    Ok(s) => s,
                    Err(p) => p.into_inner(),
                };
                let frames = cb_buffer.frames();
                for frame in data.chunks_mut(channels) {
                    let (l, r) = if st.pos < frames && !st.paused {
                        let idx = st.pos * 2;
                        st.pos += 1;
                        (cb_buffer.data[idx], cb_buffer.data[idx + 1])
                    } else {
                        if st.pos >= frames {
                            st.done = true;
                        }
                        (0.0, 0.0)
                    };
                    let l = l * st.volume;
                    let r = r * st.volume;
                    for (ch, sample) in frame.iter_mut().enumerate() {
                        *sample = match ch {
                            0 => l,
                            1 => r,
                            _ => 0.0,
                        };
                    }
                }
            },
            move |err| eprintln!("audio: {err}"),
            None,
        )
        .map_err(|e| anyhow::anyhow!("no se pudo abrir el stream de audio: {e}"))?;
    stream
        .play()
        .map_err(|e| anyhow::anyhow!("no se pudo iniciar la reproducción: {e}"))?;

    if !no_progress && is_tty() {
        println!("reproduciendo… [p] pausa/reanudar  [+/-] volumen  [q] salir");
    }
    let stop_flag = Arc::new(AtomicBool::new(false));
    if is_tty() {
        let input_state = Arc::clone(&state);
        let stop = Arc::clone(&stop_flag);
        std::thread::spawn(move || {
            let mut line = String::new();
            loop {
                line.clear();
                if std::io::stdin().read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                let mut st = match input_state.lock() {
                    Ok(s) => s,
                    Err(p) => p.into_inner(),
                };
                match line.trim() {
                    "p" => st.paused = !st.paused,
                    "+" => st.volume = (st.volume + 0.1).min(1.5),
                    "-" => st.volume = (st.volume - 0.1).max(0.0),
                    "q" | "quit" => {
                        st.stop = true;
                        stop.store(true, Ordering::SeqCst);
                        break;
                    }
                    _ => {}
                }
            }
        });
    }

    loop {
        if crate::util::is_canceled() {
            break;
        }
        {
            let st = match state.lock() {
                Ok(s) => s,
                Err(p) => p.into_inner(),
            };
            if st.done || st.stop {
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    drop(stream);
    Ok(())
}
