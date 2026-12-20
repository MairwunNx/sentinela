use super::action::ShowCalibration;
use crate::shared::infra::notify::{Answer, Button, Part, Text};
use crate::shared::lib::errors::AppError;
use crate::shared::lib::time::now_ms;

/// `/calibrate`: each camera's background, the threshold in force, and the one the latest calibration suggests,
/// with buttons to listen again or to take the suggestions. `/calibrate hallway 25` sets one by hand.
pub async fn command(show_calibration: &ShowCalibration, minutes: u32) -> Result<Answer, AppError> {
    let view = show_calibration.run().await?;
    let mut lines = vec![Text::new("🎧 Sound thresholds", "🎧 Umbrales de sonido", "🎧 Пороги звука")];
    if let Some(until) = view.running_until {
        let left = ((until - now_ms()) / 60_000 + 1).max(1);
        lines.push(Text::new(
            format!("Listening now: {left} min left."),
            format!("Escuchando ahora: quedan {left} min."),
            format!("Сейчас слушаю: осталось {left} мин."),
        ));
    }
    let mut suggests = false;
    for camera in &view.cameras {
        let name = &camera.camera;
        let threshold = camera.threshold_db;
        let source = if camera.saved {
            Text::new("saved", "guardado", "сохранён")
        } else {
            Text::new("the config's", "de la configuración", "из конфига")
        };
        let heard = match camera.last.as_ref().filter(|last| last.finished_at.is_some()) {
            Some(last) => {
                let background = last.background_db.map_or("?".to_owned(), |db| format!("{db:.1}"));
                let peak = last.peak_db.map_or("?".to_owned(), |db| format!("{db:.1}"));
                match last.suggested_db {
                    Some(suggested) => {
                        suggests = true;
                        Text::new(
                            format!("background {background} dBFS, peak {peak}, suggests {suggested:.1} dB"),
                            format!("fondo {background} dBFS, pico {peak}, sugiere {suggested:.1} dB"),
                            format!("фон {background} dBFS, пик {peak}, предлагаю {suggested:.1} дБ"),
                        )
                    }
                    None => Text::new(
                        format!("background {background} dBFS, no suggestion"),
                        format!("fondo {background} dBFS, sin sugerencia"),
                        format!("фон {background} dBFS, без предложения"),
                    ),
                }
            }
            None => Text::new("no calibration yet", "sin calibración todavía", "калибровки ещё не было"),
        };
        lines.push(Text::new(
            format!("{name}: threshold {threshold:.1} dB ({}), {}.", source.en, heard.en),
            format!("{name}: umbral {threshold:.1} dB ({}), {}.", source.es, heard.es),
            format!("{name}: порог {threshold:.1} дБ ({}), {}.", source.ru, heard.ru),
        ));
    }
    if view.cameras.is_empty() {
        lines.push(Text::new(
            "No camera with a substream hears sound.",
            "Ninguna cámara con subflujo oye sonido.",
            "Ни одна камера с подпотоком не слышит звук.",
        ));
    }
    lines.push(Text::new(
        "Set one by hand: /calibrate <camera> <dB>.",
        "Pon uno a mano: /calibrate <cámara> <dB>.",
        "Задать вручную: /calibrate <камера> <дБ>.",
    ));
    let mut row = vec![Button::press(
        Text::new(format!("🎧 Listen {minutes} min"), format!("🎧 Escuchar {minutes} min"), format!("🎧 Слушать {minutes} мин")),
        format!("calibrate-{minutes}"),
    )];
    if suggests {
        row.push(Button::press(
            Text::new("✅ Take the suggestions", "✅ Aplicar lo sugerido", "✅ Принять предложенное"),
            "calibrate-apply",
        ));
    }
    Ok(Answer::part(Part::text(Text::join(&lines, "\n")).with_buttons(vec![row])))
}
